use super::*;

#[tokio::test]
async fn expired_session_silently_reauthenticates_with_saved_credentials() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let session = sign_in(&mut provider, &model).await;
    model.expire();

    let renewed = provider
        .validate_session(&session)
        .await
        .expect("silent renewal");
    assert_eq!(renewed.identity.user_id, "alice");
    assert_ne!(renewed.session_ref, session.session_ref);
    assert_eq!(
        provider
            .restore_session(&account_ref(&renewed))
            .await
            .expect("restore")
            .expect("renewed session")
            .session_ref,
        renewed.session_ref
    );
}

#[tokio::test]
async fn transient_failure_during_silent_renewal_keeps_session_retryable() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let session = sign_in(&mut provider, &model).await;
    model.expire();
    model.set_login_failure(true);

    let error = provider
        .validate_session(&session)
        .await
        .expect_err("transient failure");
    assert_eq!(error.category, AuthErrorCategory::AccountUnavailable);
    assert!(
        provider
            .restore_session(&account_ref(&session))
            .await
            .expect("restore")
            .is_some()
    );

    model.set_login_failure(false);
    let renewed = provider
        .validate_session(&session)
        .await
        .expect("retry renewal");
    assert_eq!(renewed.identity.user_id, "alice");
    assert_ne!(renewed.session_ref, session.session_ref);
}

#[tokio::test]
async fn expired_session_without_saved_credentials_returns_session_expired() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let session = sign_in(&mut provider, &model).await;
    provider.sign_out(&session).await.expect("sign out");
    model.expire();

    let error = provider
        .validate_session(&session)
        .await
        .expect_err("expired");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
}

#[tokio::test]
async fn stored_session_restores_and_validates_across_restart_without_login() {
    let model = FakeGreader::start().await;
    let secrets = persistent_secrets();
    let mut first = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    assert_eq!(model.login_count(), 1);
    drop(first);

    let mut second = provider_with_secrets(Arc::clone(&secrets));
    let restored = second
        .restore_session(&account)
        .await
        .expect("restore")
        .expect("stored session");
    assert_eq!(restored.session_ref, session.session_ref);
    assert_eq!(restored.identity, session.identity);
    assert_eq!(model.login_count(), 1);
    let validated = second
        .validate_session(&restored)
        .await
        .expect("validate restored");
    assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));
    assert_eq!(model.login_count(), 1);
}

#[tokio::test]
async fn silent_renewal_persists_replacement_session_across_restart() {
    let model = FakeGreader::start().await;
    let secrets = persistent_secrets();
    let mut first = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    model.expire();

    let renewed = first
        .validate_session(&session)
        .await
        .expect("silent renewal");
    assert_ne!(renewed.session_ref, session.session_ref);
    assert_eq!(model.login_count(), 2);
    drop(first);

    let mut second = provider_with_secrets(Arc::clone(&secrets));
    let restored = second
        .restore_session(&account)
        .await
        .expect("restore")
        .expect("renewed stored session");
    assert_eq!(restored.session_ref, renewed.session_ref);
    let validated = second
        .validate_session(&restored)
        .await
        .expect("validate renewed");
    assert_eq!(validated.identity.user_id, "alice");
    assert_eq!(model.login_count(), 2);
}

#[tokio::test]
async fn stored_session_material_never_contains_the_api_password() {
    let model = FakeGreader::start().await;
    let secrets = persistent_secrets();
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut provider, &model).await;
    let account = account_ref(&session);

    let session_bytes = secrets
        .read(&account, SESSION_SECRET_KEY)
        .expect("read session secret")
        .expect("stored session secret");
    let session_text = String::from_utf8(session_bytes).expect("session json");
    assert!(!session_text.contains("api_password"));
    assert!(!session_text.contains("secret"));
    assert!(session_text.contains("auth_token"));
}

#[tokio::test]
async fn sign_out_and_forget_remove_credentials_and_session_secrets() {
    let model = FakeGreader::start().await;
    let secrets = persistent_secrets();
    let mut first = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("session")
            .is_some()
    );

    first.sign_out(&session).await.expect("sign out");
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("credentials"),
        None
    );
    assert_eq!(
        secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
        None
    );
    let mut second = provider_with_secrets(Arc::clone(&secrets));
    assert!(
        second
            .restore_session(&account)
            .await
            .expect("restore after sign out")
            .is_none()
    );

    let session = sign_in(&mut second, &model).await;
    second
        .forget_account(&account_ref(&session))
        .await
        .expect("forget");
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("credentials"),
        None
    );
    assert_eq!(
        secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
        None
    );
    let mut third = provider_with_secrets(Arc::clone(&secrets));
    assert!(
        third
            .restore_session(&account)
            .await
            .expect("restore after forget")
            .is_none()
    );
}

#[tokio::test]
async fn corrupt_stored_session_falls_back_to_missing_session() {
    let model = FakeGreader::start().await;
    let secrets = persistent_secrets();
    let mut first = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    secrets
        .write(&account, SESSION_SECRET_KEY, b"not valid json")
        .expect("write corrupt session");

    let mut second = provider_with_secrets(Arc::clone(&secrets));
    assert!(
        second
            .restore_session(&account)
            .await
            .expect("restore corrupt")
            .is_none()
    );
    assert_eq!(
        secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
        None
    );
}
