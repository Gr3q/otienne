use super::*;
use crate::storage::MemoryAppStorage;
use crate::{
    AuthOption, AuthOptionKind, BackendConnection, CredentialField, RedirectHandoff, RemoteSignOut,
    SessionRef, SignOutOutcome, UserIdentity,
};
use async_trait::async_trait;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
const CONNECTION_ID: &str = "greader:https://reader.example";
const OPTION_ID: &str = "greader-api-password";
const USERNAME_FIELD: &str = "username";
const PASSWORD_FIELD: &str = "api_password";
struct FakeState {
    attempts: u8,
    failures: FakeFailures,
    sessions: HashMap<String, Session>,
    credentials: HashMap<AccountRef, CredentialValues>,
    begin_completed_user: Option<String>,
    restore_error: Option<AuthErrorCategory>,
    validate_error: Option<AuthErrorCategory>,
    persistent_secret_storage: bool,
    supports_persistent_access: bool,
    remove_account_calls: u32,
    clear_pending_cleanup_calls: u32,
    redirect: bool,
    redirect_attempt: Option<AttemptId>,
}
impl Default for FakeState {
    fn default() -> Self {
        Self {
            attempts: 0,
            failures: FakeFailures::default(),
            sessions: HashMap::new(),
            credentials: HashMap::new(),
            begin_completed_user: None,
            restore_error: None,
            validate_error: None,
            persistent_secret_storage: true,
            supports_persistent_access: true,
            remove_account_calls: 0,
            clear_pending_cleanup_calls: 0,
            redirect: false,
            redirect_attempt: None,
        }
    }
}
#[derive(Default)]
struct FakeFailures {
    forget_account: bool,
    sign_out: bool,
}
struct FakeProvider {
    backend_kind: &'static str,
    connection_id: ConnectionId,
    state: Arc<Mutex<FakeState>>,
}
impl FakeProvider {
    fn make_session(&self, user_id: &str) -> Session {
        Session {
            session_ref: SessionRef(format!("session-{user_id}")),
            connection_id: self.connection_id.clone(),
            identity: UserIdentity {
                user_id: user_id.to_string(),
                display_name: Some("Maya Reader".to_string()),
                username: Some(user_id.to_string()),
                avatar: None,
            },
        }
    }
}
#[async_trait]
impl AuthProvider for FakeProvider {
    fn backend_kind(&self) -> &'static str {
        self.backend_kind
    }

    async fn describe_connection(
        &mut self,
        _draft: BackendConnectionDraft,
    ) -> Result<BackendConnection, AuthError> {
        let redirect = self.state.lock().expect("fake state").redirect;
        Ok(BackendConnection {
            id: self.connection_id.clone(),
            display_address: "https://reader.example".to_string(),
            auth_options: vec![AuthOption {
                id: OptionId(OPTION_ID.to_string()),
                kind: if redirect {
                    AuthOptionKind::Redirect
                } else {
                    AuthOptionKind::Credentials
                },
                label: "Sign in".to_string(),
                help: None,
                credential_fields: if redirect {
                    Vec::new()
                } else {
                    vec![
                        CredentialField {
                            id: USERNAME_FIELD.to_string(),
                            label: "Username".to_string(),
                            help: None,
                            secret: false,
                        },
                        CredentialField {
                            id: PASSWORD_FIELD.to_string(),
                            label: "API password".to_string(),
                            help: None,
                            secret: true,
                        },
                    ]
                },
            }],
        })
    }

    async fn begin_auth(
        &mut self,
        _connection_id: &ConnectionId,
        _option_id: &OptionId,
    ) -> Result<AuthStep, AuthError> {
        let mut state = self.state.lock().expect("fake state");
        if let Some(user_id) = state.begin_completed_user.clone() {
            let session = self.make_session(&user_id);
            state
                .sessions
                .insert(session.session_ref.0.clone(), session.clone());
            return Ok(AuthStep::Completed { session });
        }
        state.attempts = state.attempts.wrapping_add(1);
        let attempt_id = AttemptId(format!("attempt-{}", state.attempts));
        if state.redirect {
            state.redirect_attempt = Some(attempt_id.clone());
            return Ok(AuthStep::RedirectRequired {
                attempt_id,
                handoff: RedirectHandoff {
                    url: "https://reader.example/auth?state=expected".to_string(),
                },
            });
        }
        Ok(AuthStep::CredentialsRequired {
            attempt_id,
            fields: vec![CredentialField {
                id: USERNAME_FIELD.to_string(),
                label: "Username".to_string(),
                help: None,
                secret: false,
            }],
        })
    }

    async fn submit_credentials(
        &mut self,
        _attempt_id: &AttemptId,
        values: &CredentialValues,
    ) -> Result<AuthStep, AuthError> {
        let Some(username) = values.get(USERNAME_FIELD) else {
            return Err(AuthError::new(AuthErrorCategory::InvalidCredentials));
        };
        let account = AccountRef {
            connection_id: self.connection_id.clone(),
            user_id: username.clone(),
        };
        let session = self.make_session(username);
        let mut state = self.state.lock().expect("fake state");
        state
            .sessions
            .insert(session.session_ref.0.clone(), session.clone());
        state.credentials.insert(account, values.clone());
        Ok(AuthStep::Completed { session })
    }

    async fn submit_redirect_result(
        &mut self,
        attempt_id: &AttemptId,
        result: RedirectResult,
    ) -> Result<AuthStep, AuthError> {
        let mut state = self.state.lock().expect("fake state");
        if state.redirect_attempt.as_ref() != Some(attempt_id) {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        }
        let RedirectResult::Callback { url } = result else {
            return Ok(AuthStep::Cancelled {
                attempt_id: attempt_id.clone(),
            });
        };
        if url.ends_with("state=wrong") {
            return Ok(AuthStep::RedirectRequired {
                attempt_id: attempt_id.clone(),
                handoff: RedirectHandoff {
                    url: "https://reader.example/auth?state=expected".to_string(),
                },
            });
        }
        state.redirect_attempt = None;
        let session = self.make_session("maya");
        state
            .sessions
            .insert(session.session_ref.0.clone(), session.clone());
        Ok(AuthStep::Completed { session })
    }

    async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        let mut state = self.state.lock().expect("fake state");
        if state.redirect_attempt.as_ref() == Some(attempt_id) {
            state.redirect_attempt = None;
        }
        Ok(AuthStep::Cancelled {
            attempt_id: attempt_id.clone(),
        })
    }

    async fn restore_session(
        &mut self,
        account: &AccountRef,
    ) -> Result<Option<Session>, AuthError> {
        let state = self.state.lock().expect("fake state");
        if let Some(category) = state.restore_error {
            return Err(AuthError::new(category));
        }
        Ok(state
            .sessions
            .get(&format!("session-{}", account.user_id))
            .filter(|session| session.connection_id == account.connection_id)
            .cloned())
    }

    async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        let state = self.state.lock().expect("fake state");
        if let Some(category) = state.validate_error {
            return Err(AuthError::new(category));
        }
        if state.credentials.contains_key(&account_ref(session)) {
            Ok(session.clone())
        } else {
            Err(AuthError::new(AuthErrorCategory::SessionExpired))
        }
    }

    async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
        let account = account_ref(session);
        let mut state = self.state.lock().expect("fake state");
        if state.failures.sign_out {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        state
            .sessions
            .retain(|_, stored| account_ref(stored) != account);
        state.credentials.remove(&account);
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    async fn forget_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        let mut state = self.state.lock().expect("fake state");
        let failed = state.failures.forget_account;
        state
            .sessions
            .retain(|_, stored| account_ref(stored) != *account);
        if failed {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        state.credentials.remove(account);
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    async fn remove_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        {
            let mut state = self.state.lock().expect("fake state");
            state.remove_account_calls = state.remove_account_calls.saturating_add(1);
        }
        self.forget_account(account).await
    }

    fn supports_persistent_access(&self) -> bool {
        self.state
            .lock()
            .expect("fake state")
            .supports_persistent_access
    }

    fn has_persistent_access(&self) -> bool {
        self.state
            .lock()
            .expect("fake state")
            .persistent_secret_storage
    }

    async fn clear_pending_secret_cleanup(
        &mut self,
        account: &AccountRef,
    ) -> Result<(), AuthError> {
        let mut state = self.state.lock().expect("fake state");
        state.clear_pending_cleanup_calls = state.clear_pending_cleanup_calls.saturating_add(1);
        if state.failures.forget_account {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        state.credentials.remove(account);
        Ok(())
    }
}
fn fake_provider_with_state(
    backend_kind: &'static str,
    connection_id: &str,
    state: Arc<Mutex<FakeState>>,
) -> Box<dyn AuthProvider> {
    Box::new(FakeProvider {
        backend_kind,
        connection_id: ConnectionId(connection_id.to_string()),
        state,
    })
}
fn fake_provider(
    backend_kind: &'static str,
    connection_id: &str,
) -> (Box<dyn AuthProvider>, Arc<Mutex<FakeState>>) {
    let state = Arc::new(Mutex::new(FakeState::default()));
    let provider = fake_provider_with_state(backend_kind, connection_id, Arc::clone(&state));
    (provider, state)
}
fn coordinator_with(storage: Arc<MemoryAppStorage>) -> AuthCoordinator {
    let (provider, _state) = fake_provider("greader", CONNECTION_ID);
    AuthCoordinator::new(vec![provider], storage).expect("coordinator")
}
fn coordinator() -> AuthCoordinator {
    coordinator_with(Arc::new(MemoryAppStorage::new()))
}
fn test_identity(user_id: &str, display_name: &str, username: Option<&str>) -> UserIdentity {
    UserIdentity {
        user_id: user_id.to_string(),
        display_name: Some(display_name.to_string()),
        username: username.map(str::to_string),
        avatar: None,
    }
}
fn test_saved_account(
    connection_id: &str,
    user_id: &str,
    service_id: &str,
    backend_kind: &str,
    display_address: &str,
) -> SavedAccount {
    let connection_id = ConnectionId(connection_id.to_string());
    SavedAccount {
        account: AccountRef {
            connection_id,
            user_id: user_id.to_string(),
        },
        service_id: service_id.to_string(),
        backend_kind: backend_kind.to_string(),
        display_address: display_address.to_string(),
        identity: test_identity(user_id, display_name_for(user_id), Some(user_id)),
        has_stored_access: false,
    }
}
fn display_name_for(user_id: &str) -> &str {
    if user_id == "local-user" {
        "Local Reader"
    } else {
        "Maya Reader"
    }
}
fn test_session(connection_id: &str, user_id: &str) -> Session {
    Session {
        session_ref: SessionRef(format!("session-{user_id}")),
        connection_id: ConnectionId(connection_id.to_string()),
        identity: test_identity(
            user_id,
            display_name_for(user_id),
            (user_id != "local-user").then_some(user_id),
        ),
    }
}
fn draft() -> ConnectionDraft {
    ConnectionDraft {
        service_id: "freshrss-greader".to_string(),
        server_address: Some("https://reader.example".to_string()),
    }
}
fn credentials(username: &str) -> CredentialValues {
    BTreeMap::from([
        (USERNAME_FIELD.to_string(), username.to_string()),
        (PASSWORD_FIELD.to_string(), "secret".to_string()),
    ])
}
async fn sign_in(coordinator: &mut AuthCoordinator, username: &str) -> Session {
    let connection = coordinator
        .describe_connection(draft())
        .await
        .expect("describe");
    let step = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin");
    let AuthStep::CredentialsRequired { attempt_id, .. } = step else {
        panic!("expected credentials");
    };
    let AuthStep::Completed { session } = coordinator
        .submit_credentials(&attempt_id, &credentials(username))
        .await
        .expect("submit")
    else {
        panic!("expected completion");
    };
    session
}
fn coordinator_with_shared_state(
    storage: Arc<MemoryAppStorage>,
    state: Arc<Mutex<FakeState>>,
) -> AuthCoordinator {
    let provider = fake_provider_with_state("greader", CONNECTION_ID, state);
    AuthCoordinator::new(vec![provider], storage).expect("coordinator")
}

mod accounts;
mod cleanup;
mod connection;
mod redirect;
