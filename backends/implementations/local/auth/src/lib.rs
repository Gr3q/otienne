use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use async_trait::async_trait;
use calmcolumn_reader_core::{
    AccountRef, AttemptId, AuthError, AuthErrorCategory, AuthOption, AuthOptionKind, AuthProvider,
    AuthStep, BackendConnection, BackendConnectionDraft, ConnectionId, CredentialField,
    CredentialValues, OptionId, RedirectResult, RemoteSignOut, Session, SessionRef, SignOutOutcome,
    UserIdentity,
};
use uuid::Uuid;

mod store;

use store::{SessionStore, StoredSession};

const BACKEND_KIND: &str = "local";
const BACKEND_PROFILE: &str = "local";
const CONNECTION_ID: &str = "local";
const USERNAME_FIELD: &str = "username";
const USERNAME_OPTION_ID: &str = "local-username";

enum AttemptState {
    Credentials {
        connection_id: ConnectionId,
        fields: Vec<CredentialField>,
    },
}

pub struct LocalAuthProvider {
    store: SessionStore,
    connections: HashSet<ConnectionId>,
    attempts: HashMap<AttemptId, AttemptState>,
}

impl LocalAuthProvider {
    #[must_use]
    pub fn new(database_path: PathBuf) -> Self {
        Self {
            store: SessionStore::new(database_path),
            connections: HashSet::new(),
            attempts: HashMap::new(),
        }
    }
}

#[async_trait]
impl AuthProvider for LocalAuthProvider {
    fn backend_kind(&self) -> &'static str {
        BACKEND_KIND
    }

    async fn describe_connection(
        &mut self,
        draft: BackendConnectionDraft,
    ) -> Result<BackendConnection, AuthError> {
        if draft.profile != BACKEND_PROFILE {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        if draft
            .server_address
            .as_deref()
            .is_some_and(|address| !address.trim().is_empty())
        {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let id = ConnectionId(CONNECTION_ID.to_string());
        self.connections.insert(id.clone());
        Ok(BackendConnection {
            id,
            display_address: String::new(),
            auth_options: vec![username_option()],
        })
    }

    async fn begin_auth(
        &mut self,
        connection_id: &ConnectionId,
        option_id: &OptionId,
    ) -> Result<AuthStep, AuthError> {
        if !self.connections.contains(connection_id) || option_id.0 != USERNAME_OPTION_ID {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        }
        let fields = username_fields();
        let attempt_id = AttemptId(format!("local-attempt-{}", Uuid::now_v7()));
        self.attempts.insert(
            attempt_id.clone(),
            AttemptState::Credentials {
                connection_id: connection_id.clone(),
                fields: fields.clone(),
            },
        );
        Ok(AuthStep::CredentialsRequired { attempt_id, fields })
    }

    async fn submit_credentials(
        &mut self,
        attempt_id: &AttemptId,
        values: &CredentialValues,
    ) -> Result<AuthStep, AuthError> {
        let Some(AttemptState::Credentials {
            connection_id,
            fields,
        }) = self.attempts.remove(attempt_id)
        else {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        };
        let expected: Vec<&str> = fields.iter().map(|field| field.id.as_str()).collect();
        if values.len() != expected.len()
            || expected.iter().any(|field| !values.contains_key(*field))
        {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        let username = values
            .get(USERNAME_FIELD)
            .map(|value| value.trim())
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))?;
        if username.is_empty() || username.chars().any(char::is_control) {
            return Err(AuthError::new(AuthErrorCategory::InvalidCredentials));
        }
        let session_ref = format!("local-session-{}", Uuid::now_v7());
        let stored = self.store.start_session(username, &session_ref)?;
        Ok(AuthStep::Completed {
            session: Session {
                session_ref: SessionRef(stored.session_ref),
                connection_id,
                identity: identity_from_user(&stored.user_id, &stored.username),
            },
        })
    }

    async fn submit_redirect_result(
        &mut self,
        _attempt_id: &AttemptId,
        _result: RedirectResult,
    ) -> Result<AuthStep, AuthError> {
        Err(AuthError::new(AuthErrorCategory::Unsupported))
    }

    async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        self.attempts.remove(attempt_id);
        Ok(AuthStep::Cancelled {
            attempt_id: attempt_id.clone(),
        })
    }

    async fn restore_session(
        &mut self,
        account: &AccountRef,
    ) -> Result<Option<Session>, AuthError> {
        if account.connection_id.0 != CONNECTION_ID {
            return Ok(None);
        }
        let Some(stored) = self.store.find_session(&account.user_id)? else {
            return Ok(None);
        };
        Ok(Some(session_from_stored(&account.connection_id, &stored)))
    }

    async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        if session.connection_id.0 != CONNECTION_ID {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        }
        let Some(stored) = self.store.find_session(&session.identity.user_id)? else {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        };
        if stored.session_ref != session.session_ref.0 {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        }
        Ok(session_from_stored(&session.connection_id, &stored))
    }

    async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
        self.store.delete_session(&session.identity.user_id)?;
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    async fn forget_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        self.store.delete_session(&account.user_id)?;
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    async fn remove_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        self.store.remove_user(&account.user_id)?;
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    fn supports_persistent_access(&self) -> bool {
        true
    }

    fn has_persistent_access(&self) -> bool {
        true
    }

    async fn clear_pending_secret_cleanup(
        &mut self,
        account: &AccountRef,
    ) -> Result<(), AuthError> {
        self.store.delete_session(&account.user_id)
    }
}

fn session_from_stored(connection_id: &ConnectionId, stored: &StoredSession) -> Session {
    Session {
        session_ref: SessionRef(stored.session_ref.clone()),
        connection_id: connection_id.clone(),
        identity: identity_from_user(&stored.user_id, &stored.username),
    }
}

fn identity_from_user(user_id: &str, username: &str) -> UserIdentity {
    UserIdentity {
        user_id: user_id.to_string(),
        display_name: Some(username.to_string()),
        username: Some(username.to_string()),
        avatar: None,
    }
}

fn username_fields() -> Vec<CredentialField> {
    vec![CredentialField {
        id: USERNAME_FIELD.to_string(),
        label: "Username".to_string(),
        help: None,
        secret: false,
    }]
}

fn username_option() -> AuthOption {
    AuthOption {
        id: OptionId(USERNAME_OPTION_ID.to_string()),
        kind: AuthOptionKind::Credentials,
        label: "Use a username".to_string(),
        help: Some(
            "Enter a username. New usernames create a local user on this device.".to_string(),
        ),
        credential_fields: username_fields(),
    }
}

#[cfg(test)]
mod tests;
