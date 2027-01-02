use super::*;

#[tokio::test]
async fn credentials_are_owned_by_the_injected_secret_store() {
    let model = FakeGreader::start().await;
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let session = sign_in(&mut provider, &model).await;
    let account = account_ref(&session);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("secret read")
            .is_some()
    );

    provider.sign_out(&session).await.expect("sign out");

    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("secret read")
            .is_none()
    );
}

#[tokio::test]
async fn credentials_sign_in_restore_validate_and_sign_out() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    assert_eq!(provider.backend_kind(), BACKEND_KIND);
    assert_eq!(connection.auth_options.len(), 1);
    assert_eq!(connection.auth_options[0].kind, AuthOptionKind::Credentials);
    assert_eq!(
        connection.auth_options[0].help.as_deref(),
        Some("Use your reader's username and API password.")
    );
    assert!(
        connection.auth_options[0].credential_fields[1]
            .help
            .as_deref()
            .is_some_and(|help| help.contains("API password"))
    );
    let session = sign_in(&mut provider, &model).await;
    assert_eq!(session.identity.user_id, "alice");
    let account = account_ref(&session);

    let restored = provider
        .restore_session(&account)
        .await
        .expect("restore")
        .expect("stored session");
    assert_eq!(restored.session_ref, session.session_ref);
    let validated = provider
        .validate_session(&restored)
        .await
        .expect("validate");
    assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));

    let outcome = provider.sign_out(&validated).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        provider
            .restore_session(&account)
            .await
            .expect("restore")
            .is_none()
    );
    let error = provider
        .validate_session(&validated)
        .await
        .expect_err("expired");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
}

#[tokio::test]
async fn invalid_credentials_are_rejected_without_session_and_retry_works() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::CredentialsRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected credentials required");
    };
    let error = provider
        .submit_credentials(&attempt_id, &credential_values("alice", "wrong"))
        .await
        .expect_err("invalid");
    assert_eq!(error.category, AuthErrorCategory::InvalidCredentials);
    let account = AccountRef {
        connection_id: connection.id.clone(),
        user_id: "alice".to_string(),
    };
    assert!(
        provider
            .restore_session(&account)
            .await
            .expect("restore")
            .is_none()
    );

    let AuthStep::CredentialsRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin retry")
    else {
        panic!("expected credentials required");
    };
    assert!(matches!(
        provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .await,
        Ok(AuthStep::Completed { .. })
    ));
}

#[tokio::test]
async fn cancel_is_idempotent_and_ends_attempt() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::CredentialsRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected credentials required");
    };
    assert_eq!(
        provider.cancel_auth(&attempt_id).await.expect("cancel"),
        AuthStep::Cancelled {
            attempt_id: attempt_id.clone()
        }
    );
    let error = provider
        .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
        .await
        .expect_err("cancelled attempt");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
}

#[tokio::test]
async fn forget_account_clears_stored_session_and_credentials() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let session = sign_in(&mut provider, &model).await;
    let account = account_ref(&session);

    let outcome = provider.forget_account(&account).await.expect("forget");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        provider
            .restore_session(&account)
            .await
            .expect("restore")
            .is_none()
    );
}
