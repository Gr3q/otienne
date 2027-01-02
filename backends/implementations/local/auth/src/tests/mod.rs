use super::*;
use calmcolumn_reader_core::{
    AccountRef, AccountSelection, AppStorage, AuthCoordinator, ConnectionDraft, RemoteSignOut,
    SqliteAppStorage, ValidationStatus,
};
use std::collections::BTreeMap;
use tempfile::tempdir;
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
fn coordinator_at(root: &std::path::Path) -> AuthCoordinator {
    let storage: std::sync::Arc<dyn AppStorage> =
        std::sync::Arc::new(SqliteAppStorage::new(root.to_path_buf()));
    let provider: Box<dyn AuthProvider> = Box::new(provider_at(root));
    AuthCoordinator::new(vec![provider], storage).expect("coordinator")
}
fn storage_at(root: &std::path::Path) -> std::sync::Arc<dyn AppStorage> {
    std::sync::Arc::new(SqliteAppStorage::new(root.to_path_buf()))
}

mod coordinator;
mod provider;
