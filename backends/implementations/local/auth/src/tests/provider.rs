use super::*;

#[tokio::test]
async fn local_connection_exposes_username_sign_in_without_server_address() {
    let directory = tempdir().expect("temporary directory");
    let mut provider = provider_at(directory.path());
    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: None,
        })
        .await
        .expect("describe");
    assert_eq!(provider.backend_kind(), BACKEND_KIND);
    assert_eq!(connection.id.0, CONNECTION_ID);
    assert_eq!(connection.display_address, "");
    assert_eq!(connection.auth_options.len(), 1);
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Credentials);
    assert_eq!(option.credential_fields.len(), 1);
    assert_eq!(option.credential_fields[0].id, USERNAME_FIELD);
    assert!(!option.credential_fields[0].secret);
    assert!(
        option
            .help
            .as_deref()
            .is_some_and(|help| help.contains("local user"))
    );

    let error = provider
        .describe_connection(BackendConnectionDraft {
            profile: "other".to_string(),
            server_address: None,
        })
        .await
        .expect_err("unsupported profile");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);

    let error = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect_err("server address");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);
}

#[tokio::test]
async fn local_sign_in_restores_offline_and_clears_on_sign_out_and_forget() {
    let directory = tempdir().expect("temporary directory");
    let mut provider = provider_at(directory.path());
    let session = sign_in(&mut provider, "  alice  ").await;
    assert_ne!(session.identity.user_id, "alice");
    assert!(uuid::Uuid::parse_str(&session.identity.user_id).is_ok());
    assert_eq!(session.identity.username.as_deref(), Some("alice"));
    let account = account_ref(&session);
    let user_id = session.identity.user_id.clone();

    let mut restarted = provider_at(directory.path());
    let restored = restarted
        .restore_session(&account)
        .await
        .expect("restore")
        .expect("stored local session");
    assert_eq!(restored.session_ref, session.session_ref);
    assert_eq!(restored.identity, session.identity);
    let validated = restarted
        .validate_session(&restored)
        .await
        .expect("validate offline");
    assert_eq!(validated, restored);

    let outcome = restarted.sign_out(&validated).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore after sign out")
            .is_none()
    );
    let error = restarted
        .validate_session(&validated)
        .await
        .expect_err("signed out session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);

    let session = sign_in(&mut restarted, "alice").await;
    assert_eq!(account_ref(&session), account);
    assert_eq!(session.identity.user_id, user_id);
    let mut after_restart = provider_at(directory.path());
    let outcome = after_restart
        .forget_account(&account)
        .await
        .expect("forget");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        after_restart
            .restore_session(&account)
            .await
            .expect("restore after forget")
            .is_none()
    );
    let recreated = sign_in(&mut after_restart, "alice").await;
    assert_eq!(recreated.identity.user_id, user_id);
}

#[tokio::test]
async fn local_account_removal_deletes_username_mapping() {
    let directory = tempdir().expect("temporary directory");
    let mut provider = provider_at(directory.path());
    let session = sign_in(&mut provider, "alice").await;
    let account = account_ref(&session);
    let user_id = session.identity.user_id.clone();

    let outcome = provider.remove_account(&account).await.expect("remove");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        provider
            .restore_session(&account)
            .await
            .expect("restore after removal")
            .is_none()
    );

    let recreated = sign_in(&mut provider, "alice").await;
    assert_eq!(recreated.identity.username.as_deref(), Some("alice"));
    assert_ne!(recreated.identity.user_id, user_id);
}

#[tokio::test]
async fn local_sign_in_rejects_empty_or_control_usernames_and_retries() {
    let directory = tempdir().expect("temporary directory");
    let mut provider = provider_at(directory.path());
    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: None,
        })
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();

    for invalid in ["   ", "line\nbreak"] {
        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .await
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        let error = provider
            .submit_credentials(&attempt_id, &username_values(invalid))
            .await
            .expect_err("invalid username");
        assert_eq!(error.category, AuthErrorCategory::InvalidCredentials);
    }

    let session = sign_in(&mut provider, "alice").await;
    assert_ne!(session.identity.user_id, "alice");
    assert_eq!(session.identity.username.as_deref(), Some("alice"));
}

#[tokio::test]
async fn stale_local_option_and_attempt_are_rejected() {
    let directory = tempdir().expect("temporary directory");
    let mut provider = provider_at(directory.path());
    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: None,
        })
        .await
        .expect("describe");
    let error = provider
        .begin_auth(&connection.id, &OptionId("other".to_string()))
        .await
        .expect_err("stale option");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);

    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: None,
        })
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
    let cancelled = provider.cancel_auth(&attempt_id).await.expect("cancel");
    assert_eq!(
        cancelled,
        AuthStep::Cancelled {
            attempt_id: attempt_id.clone()
        }
    );
    let error = provider
        .submit_credentials(&attempt_id, &username_values("alice"))
        .await
        .expect_err("cancelled attempt");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
}
