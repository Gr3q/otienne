use std::collections::BTreeMap;

use otium_reader_core::{
    AccountRef, AccountSelection, AppStorage, AuthCoordinator, ConnectionDraft, RemoteSignOut,
    SqliteAppStorage, ValidationStatus,
};
use tempfile::tempdir;

use super::*;

fn provider_at(root: &std::path::Path) -> LocalAuthProvider {
    LocalAuthProvider::new(root.join("local").join("auth.db"))
}

fn username_values(username: &str) -> CredentialValues {
    BTreeMap::from([(USERNAME_FIELD.to_string(), username.to_string())])
}

fn account_ref(session: &Session) -> AccountRef {
    AccountRef {
        connection_id: session.connection_id.clone(),
        user_id: session.identity.user_id.clone(),
    }
}

async fn sign_in(provider: &mut LocalAuthProvider, username: &str) -> Session {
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
    let AuthStep::Completed { session } = provider
        .submit_credentials(&attempt_id, &username_values(username))
        .await
        .expect("submit")
    else {
        panic!("expected completed");
    };
    session
}

async fn connect(coordinator: &mut AuthCoordinator, username: &str) -> Session {
    let connection = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "local".to_string(),
            server_address: None,
        })
        .await
        .expect("describe local");
    assert_eq!(connection.display_address, "");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::CredentialsRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin local")
    else {
        panic!("expected credentials required");
    };
    let AuthStep::Completed { session } = coordinator
        .submit_credentials(&attempt_id, &username_values(username))
        .await
        .expect("submit local")
    else {
        panic!("expected completed");
    };
    session
}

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

fn coordinator_at(root: &std::path::Path) -> AuthCoordinator {
    let storage: std::sync::Arc<dyn AppStorage> =
        std::sync::Arc::new(SqliteAppStorage::new(root.to_path_buf()));
    let provider: Box<dyn AuthProvider> = Box::new(provider_at(root));
    AuthCoordinator::new(vec![provider], storage).expect("coordinator")
}

fn storage_at(root: &std::path::Path) -> std::sync::Arc<dyn AppStorage> {
    std::sync::Arc::new(SqliteAppStorage::new(root.to_path_buf()))
}

#[tokio::test]
async fn coordinator_switches_local_users_and_isolates_preferences() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let mut coordinator = coordinator_at(root);

    let alice = connect(&mut coordinator, "alice").await;
    assert_eq!(alice.identity.username.as_deref(), Some("alice"));
    assert_ne!(alice.identity.user_id, "alice");
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("alice preference");

    let bob = connect(&mut coordinator, "bob").await;
    assert_eq!(bob.identity.username.as_deref(), Some("bob"));
    assert_ne!(bob.identity.user_id, alice.identity.user_id);
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("bob preferences")
            .values
            .len(),
        0
    );
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(false))
        .expect("bob preference");
    assert_eq!(coordinator.snapshot().accounts.len(), 2);

    let selection = coordinator
        .select_account(&account_ref(&alice))
        .await
        .expect("select alice");
    let AccountSelection::Active {
        session: selected,
        validation,
    } = selection
    else {
        panic!("expected active alice");
    };
    assert_eq!(selected.identity.username.as_deref(), Some("alice"));
    assert_eq!(selected.identity.user_id, alice.identity.user_id);
    assert_eq!(validation, ValidationStatus::Validated);
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("alice preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn coordinator_sign_out_keeps_local_data_and_restart_restores_active_local_user() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let mut coordinator = coordinator_at(root);

    let alice = connect(&mut coordinator, "alice").await;
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("alice preference");

    let outcome = coordinator.sign_out(&alice).await.expect("sign out alice");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(
        coordinator
            .select_account(&account_ref(&alice))
            .await
            .expect("select signed-out alice"),
        AccountSelection::SignInRequired
    );

    let alice_again = connect(&mut coordinator, "alice").await;
    assert_eq!(account_ref(&alice_again), account_ref(&alice));
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("alice preferences restored")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );

    drop(coordinator);
    let mut restarted = coordinator_at(root);
    restarted.restore_active_account().await;
    let snapshot = restarted.snapshot();
    assert_eq!(
        snapshot
            .active_session
            .as_ref()
            .and_then(|session| session.identity.username.as_deref()),
        Some("alice")
    );
    assert_eq!(
        restarted
            .load_preferences()
            .expect("alice preferences after restart")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn coordinator_removing_local_account_clears_its_data_and_session() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let storage = storage_at(root);
    let mut coordinator = coordinator_at(root);

    let _alice = connect(&mut coordinator, "alice").await;
    let bob = connect(&mut coordinator, "bob").await;
    let bob_account = account_ref(&bob);
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(false))
        .expect("bob preference");
    assert_eq!(coordinator.snapshot().accounts.len(), 2);

    coordinator
        .forget_account(&bob_account)
        .await
        .expect("remove bob");
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(
        snapshot.accounts[0].identity.username.as_deref(),
        Some("alice")
    );
    assert_eq!(
        storage
            .load_preferences(&bob_account)
            .expect("bob data removed")
            .values
            .len(),
        0
    );

    let mut provider = provider_at(root);
    assert!(
        provider
            .restore_session(&bob_account)
            .await
            .expect("restore removed local account")
            .is_none()
    );

    let recreated = connect(&mut coordinator, "bob").await;
    assert_eq!(recreated.identity.username.as_deref(), Some("bob"));
    assert_ne!(recreated.identity.user_id, bob_account.user_id);
}
