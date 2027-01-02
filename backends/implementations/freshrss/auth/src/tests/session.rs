use super::*;

#[tokio::test]
async fn offline_validation_preserves_access_and_expiry_clears_it() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    model.set_validation_unavailable(true);
    let error = provider
        .validate_session(&session)
        .await
        .expect_err("offline validation");
    assert_eq!(error.category, AuthErrorCategory::NetworkFailure);
    let mut restarted = provider_with_secrets(Arc::clone(&secrets));
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore offline")
            .is_some()
    );

    model.set_validation_unavailable(false);
    model.expire_tokens();
    let error = restarted
        .validate_session(&session)
        .await
        .expect_err("expired session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore after expiry")
            .is_none()
    );
}

#[tokio::test]
async fn temporary_outage_during_validation_preserves_restored_session() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    model.set_maintenance(true);
    let error = provider
        .validate_session(&session)
        .await
        .expect_err("temporary outage");
    assert_eq!(error.category, AuthErrorCategory::NetworkFailure);
    assert_eq!(model.refresh_calls(), 0);
    let mut restarted = provider_with_secrets(secrets);
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore after outage")
            .is_some()
    );

    model.set_maintenance(false);
    restarted
        .validate_session(&session)
        .await
        .expect("validation after outage");
}

#[tokio::test]
async fn expiry_with_unavailable_secret_store_queues_cleanup() {
    let model = FakeFreshRss::start("none", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let storage = Arc::new(FakeAppStorage::default());
    let storage_trait: Arc<dyn AppStorage> = storage.clone();
    let mut provider = provider_with_storage(secrets, storage_trait);
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    model.expire_tokens();
    store.set_fail_deletes(true);
    let error = provider
        .validate_session(&session)
        .await
        .expect_err("expired session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    assert_eq!(
        storage.cleanups(),
        vec![PendingSecretCleanup {
            account,
            backend_kind: BACKEND_KIND.to_string(),
        }]
    );
}

#[tokio::test]
async fn sign_out_clears_local_access_when_revocation_is_unavailable() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    model.set_maintenance(true);
    let outcome = provider.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::NetworkFailure,
        }
    );
    let mut restarted = provider_with_secrets(secrets);
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore after sign out")
            .is_none()
    );
}

#[tokio::test]
async fn forget_account_revokes_remote_session_and_clears_local_access() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let outcome = provider
        .forget_account(&account_ref(&session))
        .await
        .expect("forget");
    assert_eq!(outcome.remote, RemoteSignOut::Ended);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(
        provider
            .restore_session(&account_ref(&session))
            .await
            .expect("restore after forget")
            .is_none()
    );
}

#[tokio::test]
async fn failed_session_save_revokes_issued_token() {
    let model = FakeFreshRss::start("none", false).await;
    let mut provider = provider_with_secrets(Arc::new(FailingWriteStore));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let error = provider
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect_err("save failure");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(model.state.valid_tokens.lock().expect("tokens").is_empty());
}

#[tokio::test]
async fn access_expiry_refreshes_tokens_silently() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    model.expire_access_tokens();
    let validated = provider
        .validate_session(&session)
        .await
        .expect("refresh access token");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 1);
}

#[tokio::test]
async fn refresh_save_failure_preserves_session_and_retries_persistence() {
    let model = FakeFreshRss::start("none", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let storage: Arc<dyn AppStorage> = Arc::new(FakeAppStorage::default());
    let mut provider = provider_with_storage(Arc::clone(&secrets), Arc::clone(&storage));
    let session = sign_in_none(&mut provider, &model).await;
    let initial = model.token_pair();

    model.expire_access_tokens();
    store.set_fail_writes(true);
    let validated = provider
        .validate_session(&session)
        .await
        .expect("refresh without persistence");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 1);
    assert_eq!(model.sign_out_calls(), 0);
    let refreshed = model.token_pair();
    assert_ne!(refreshed.0, initial.0);
    assert!(!model.has_access_token(&initial.0));
    assert!(!model.has_refresh_token(&initial.1));
    assert!(model.has_refresh_token(&refreshed.1));

    store.set_fail_writes(false);
    let validated = provider
        .validate_session(&session)
        .await
        .expect("persistence retry");
    assert_eq!(validated.identity.user_id, "admin");

    let mut restarted = provider_with_storage(Arc::clone(&secrets), Arc::clone(&storage));
    let restored = restarted
        .restore_session(&account_ref(&session))
        .await
        .expect("restore")
        .expect("stored session");
    model.expire_access_tokens();
    let validated = restarted
        .validate_session(&restored)
        .await
        .expect("refresh from persisted rotated token");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 2);
}

#[tokio::test]
async fn repeated_sign_in_revokes_previous_tokens() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let first = sign_in_none(&mut provider, &model).await;
    let first_pair = model.token_pair();
    let second = sign_in_none(&mut provider, &model).await;
    assert_eq!(first.identity.user_id, second.identity.user_id);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(!model.has_access_token(&first_pair.0));
    assert!(!model.has_refresh_token(&first_pair.1));
    let second_pair = model.token_pair();
    assert!(model.has_access_token(&second_pair.0));
    assert!(model.has_refresh_token(&second_pair.1));
}

#[tokio::test]
async fn session_access_follows_sign_in_refresh_and_sign_out() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let access = provider.session_access();
    let first = sign_in_none(&mut provider, &model).await;
    let initial = access
        .connection(&first.session_ref)
        .expect("initial session access");
    assert_eq!(initial.base_url, model.base_url);
    assert!(model.has_access_token(&initial.token));

    let second = sign_in_none(&mut provider, &model).await;
    assert_eq!(access.connection(&first.session_ref), None);

    model.expire_access_tokens();
    provider
        .validate_session(&second)
        .await
        .expect("refresh access token");
    let refreshed = access
        .connection(&second.session_ref)
        .expect("refreshed session access");
    assert_ne!(refreshed.token, initial.token);
    assert!(model.has_access_token(&refreshed.token));

    provider.sign_out(&second).await.expect("sign out");
    assert_eq!(access.connection(&second.session_ref), None);
}

#[test]
fn session_access_debug_redacts_bearer_token() {
    let access = FreshRssConnectionAccess {
        base_url: "https://reader.example".to_string(),
        token: "live-bearer-token".to_string(),
    };
    let debug = format!("{access:?}");
    assert!(debug.contains("https://reader.example"));
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("live-bearer-token"));
}

#[tokio::test]
async fn session_access_publishes_restored_session_and_clears_on_expiry() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    let mut restarted = provider_with_secrets(secrets);
    let access = restarted.session_access();
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore session")
            .is_some()
    );
    let connection = access
        .connection(&session.session_ref)
        .expect("restored session access");
    assert_eq!(connection.base_url, model.base_url);
    assert!(model.has_access_token(&connection.token));

    model.expire_tokens();
    let error = restarted
        .validate_session(&session)
        .await
        .expect_err("expired session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    assert_eq!(access.connection(&session.session_ref), None);
}
