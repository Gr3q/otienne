use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use super::*;
use crate::storage::MemoryAppStorage;
use crate::{
    AuthOption, AuthOptionKind, BackendConnection, CredentialField, RedirectHandoff, RemoteSignOut,
    SessionRef, SignOutOutcome, UserIdentity,
};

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

#[tokio::test]
async fn unknown_service_representation_is_rejected_before_the_backend_is_called() {
    let mut coordinator = coordinator();
    let error = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "unknown-service".to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect_err("unsupported service");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);
    assert_eq!(coordinator.snapshot().accounts.len(), 0);
}

#[tokio::test]
async fn sign_in_saves_account_and_sign_out_keeps_it_credential_less() {
    let mut coordinator = coordinator();
    let session = sign_in(&mut coordinator, "maya").await;
    assert_eq!(coordinator.snapshot().accounts.len(), 1);
    assert_eq!(coordinator.snapshot().active_session, Some(session.clone()));

    let outcome = coordinator.sign_out(&session).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert_eq!(snapshot.accounts[0].identity.user_id, "maya");
    assert_eq!(snapshot.accounts[0].service_id, "freshrss-greader");
    assert_eq!(snapshot.accounts[0].backend_kind, "greader");
}

#[tokio::test]
async fn selecting_signed_out_account_requires_sign_in_and_stored_access_restores_after_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    coordinator.sign_out(&session).await.expect("sign out");

    assert_eq!(
        coordinator.select_account(&account).await.expect("select"),
        AccountSelection::SignInRequired
    );

    let restored = sign_in(&mut coordinator, "maya").await;
    drop(coordinator);
    let mut reopened = coordinator_with_shared_state(storage, state);
    assert_eq!(
        reopened.select_account(&account).await.expect("select"),
        AccountSelection::Active {
            session: restored,
            validation: ValidationStatus::Validated,
        }
    );
}

#[tokio::test]
async fn selecting_account_without_stored_access_clears_leftover_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    coordinator.sign_out(&session).await.expect("sign out");
    {
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials("maya"));
        fake.sessions.insert(session.session_ref.0.clone(), session);
    }

    assert_eq!(
        coordinator.select_account(&account).await.expect("select"),
        AccountSelection::SignInRequired
    );
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn active_account_without_stored_access_does_not_restore_leftover_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let account = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let mut saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    saved.has_stored_access = false;
    storage.save_accounts(&[saved]).expect("save accounts");
    storage
        .save_active_account(Some(&account))
        .expect("save active account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let leftover = test_session(CONNECTION_ID, "maya");
    {
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials("maya"));
        fake.sessions
            .insert(leftover.session_ref.0.clone(), leftover);
    }

    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    coordinator.restore_active_account().await;
    assert!(coordinator.snapshot().active_session.is_none());
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn accounts_and_stored_access_metadata_persist_across_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let mut first = coordinator_with(Arc::clone(&storage));
    let session = sign_in(&mut first, "maya").await;
    assert_eq!(storage.load_accounts().expect("stored accounts").len(), 1);

    let reopened = coordinator_with(Arc::clone(&storage));
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].account, account_ref(&session));
    assert!(snapshot.active_session.is_none());
    assert!(snapshot.accounts[0].has_stored_access);
}

#[tokio::test]
async fn preferences_require_an_active_session() {
    let mut coordinator = coordinator();
    let error = coordinator
        .load_preferences()
        .expect_err("signed out preferences");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);
    let error = coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect_err("signed out preference write");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);

    let session = sign_in(&mut coordinator, "maya").await;
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("active preference");
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("active preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(session.identity.user_id, "maya");
}

#[tokio::test]
async fn forgetting_account_removes_local_state_and_queues_cleanup_when_provider_fails() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&maya);
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("preference");
    state.lock().expect("fake state").failures.forget_account = true;

    let outcome = coordinator
        .forget_account(&account)
        .await
        .expect("local removal completes");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 0);
    assert!(snapshot.active_session.is_none());
    assert_eq!(
        storage
            .load_preferences(&account)
            .expect("removed preferences")
            .values
            .len(),
        0
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup"),
        vec![PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        }]
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(!fake.sessions.contains_key(&maya.session_ref.0));
    }

    state.lock().expect("fake state").failures.forget_account = false;
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanup")
            .len(),
        0
    );
    assert_eq!(reopened.snapshot().accounts.len(), 0);
    {
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
    reopened.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("idempotent cleanup")
            .len(),
        0
    );
    let fake = state.lock().expect("fake state");
    assert_eq!(fake.remove_account_calls, 2);
    assert_eq!(fake.clear_pending_cleanup_calls, 0);
}

#[tokio::test]
async fn forgetting_account_removes_it_and_does_not_touch_other_accounts() {
    let mut coordinator = coordinator();
    let maya = sign_in(&mut coordinator, "maya").await;
    let sam = sign_in(&mut coordinator, "sam").await;
    assert_eq!(coordinator.snapshot().accounts.len(), 2);
    coordinator
        .storage
        .set_preference(
            &account_ref(&maya),
            "show_read.feed",
            &serde_json::json!(true),
        )
        .expect("maya preference");
    coordinator
        .storage
        .set_preference(
            &account_ref(&sam),
            "show_read.feed",
            &serde_json::json!(true),
        )
        .expect("sam preference");

    coordinator
        .forget_account(&account_ref(&maya))
        .await
        .expect("forget");

    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].identity.user_id, "sam");
    assert_eq!(snapshot.active_session, Some(sam));
    assert!(
        coordinator
            .storage
            .load_preferences(&account_ref(&maya))
            .expect("maya preferences")
            .values
            .is_empty()
    );
    assert_eq!(
        coordinator
            .storage
            .load_preferences(&snapshot.accounts[0].account)
            .expect("sam preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn none_option_activates_the_session_when_auth_begins() {
    let state = Arc::new(Mutex::new(FakeState {
        begin_completed_user: Some("local".to_string()),
        ..FakeState::default()
    }));
    let provider = fake_provider_with_state("greader", CONNECTION_ID, state);
    let mut coordinator = AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
        .expect("coordinator");
    let connection = coordinator
        .describe_connection(draft())
        .await
        .expect("describe");
    let step = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin");
    assert!(matches!(step, AuthStep::Completed { .. }));
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].identity.user_id, "local");
    assert!(snapshot.active_session.is_some());
}

#[tokio::test]
async fn cancel_is_idempotent_after_the_attempt_is_gone() {
    let mut coordinator = coordinator();
    let connection = coordinator
        .describe_connection(draft())
        .await
        .expect("describe");
    let AuthStep::CredentialsRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin")
    else {
        panic!("expected credentials");
    };
    assert!(matches!(
        coordinator.cancel_auth(&attempt_id).await,
        Ok(AuthStep::Cancelled { .. })
    ));
    assert!(matches!(
        coordinator.cancel_auth(&attempt_id).await,
        Ok(AuthStep::Cancelled { .. })
    ));
}

#[tokio::test]
async fn routes_accounts_and_sessions_to_the_provider_for_their_backend_kind() {
    let storage: Arc<dyn AppStorage> = Arc::new(MemoryAppStorage::new());
    let mut greader_saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    greader_saved.has_stored_access = true;
    let mut local_saved = test_saved_account(
        "local:device",
        "local-user",
        "local",
        "local",
        "This device",
    );
    local_saved.has_stored_access = true;
    let greader_account = greader_saved.account.clone();
    let local_account = local_saved.account.clone();
    storage
        .save_accounts(&[greader_saved, local_saved])
        .expect("save accounts");

    let (greader_provider, greader_state) = fake_provider("greader", CONNECTION_ID);
    let (local_provider, local_state) = fake_provider("local", "local:device");
    let greader_session = test_session(CONNECTION_ID, "maya");
    let local_session = test_session("local:device", "local-user");
    {
        let mut state = greader_state.lock().expect("greader state");
        state
            .credentials
            .insert(greader_account.clone(), credentials("maya"));
        state
            .sessions
            .insert(greader_session.session_ref.0.clone(), greader_session);
        let mut state = local_state.lock().expect("local state");
        state
            .credentials
            .insert(local_account.clone(), BTreeMap::new());
        state
            .sessions
            .insert(local_session.session_ref.0.clone(), local_session.clone());
    }

    let mut coordinator =
        AuthCoordinator::new(vec![greader_provider, local_provider], storage).expect("coordinator");
    assert_eq!(
        coordinator
            .select_account(&local_account)
            .await
            .expect("select local"),
        AccountSelection::Active {
            session: local_session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    coordinator
        .sign_out(&local_session)
        .await
        .expect("sign out local");
    assert!(
        greader_state
            .lock()
            .expect("greader state")
            .credentials
            .contains_key(&greader_account)
    );
    assert!(
        !local_state
            .lock()
            .expect("local state")
            .credentials
            .contains_key(&local_account)
    );
}

fn coordinator_with_shared_state(
    storage: Arc<MemoryAppStorage>,
    state: Arc<Mutex<FakeState>>,
) -> AuthCoordinator {
    let provider = fake_provider_with_state("greader", CONNECTION_ID, state);
    AuthCoordinator::new(vec![provider], storage).expect("coordinator")
}

#[tokio::test]
async fn restores_persisted_active_account_locally_across_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    assert_eq!(
        storage.load_active_account().expect("saved active account"),
        Some(account.clone())
    );

    {
        let mut fake = state.lock().expect("fake state");
        fake.validate_error = Some(AuthErrorCategory::AccountUnavailable);
    }
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert!(reopened.snapshot().active_session.is_none());
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.active_session, Some(session.clone()));
    assert!(
        snapshot
            .accounts
            .iter()
            .any(|saved| saved.account == account && saved.has_stored_access)
    );

    let error = reopened
        .validate_session(&session)
        .await
        .expect_err("network failure");
    assert_eq!(error.category, AuthErrorCategory::AccountUnavailable);
    assert_eq!(reopened.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn inactive_saved_account_keeps_stored_access_after_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut first, "maya").await;
    let sam = sign_in(&mut first, "sam").await;
    assert_eq!(first.snapshot().accounts.len(), 2);
    assert!(
        first
            .snapshot()
            .accounts
            .iter()
            .all(|saved| saved.has_stored_access)
    );

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert!(
        reopened
            .snapshot()
            .accounts
            .iter()
            .all(|saved| saved.has_stored_access)
    );
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.active_session, Some(sam.clone()));
    let maya_saved = snapshot
        .accounts
        .iter()
        .find(|saved| saved.account == account_ref(&maya))
        .expect("inactive account");
    assert!(maya_saved.has_stored_access);
}

#[tokio::test]
async fn switching_accounts_persists_active_selection() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut coordinator, "maya").await;
    let sam = sign_in(&mut coordinator, "sam").await;
    assert_eq!(
        storage.load_active_account().expect("sam active"),
        Some(account_ref(&sam))
    );

    assert_eq!(
        coordinator
            .select_account(&account_ref(&maya))
            .await
            .expect("select maya"),
        AccountSelection::Active {
            session: maya.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    assert_eq!(
        storage.load_active_account().expect("maya active"),
        Some(account_ref(&maya))
    );
}

#[tokio::test]
async fn selecting_account_offline_activates_locally_and_persists_selection() {
    for category in [
        AuthErrorCategory::Unreachable,
        AuthErrorCategory::NetworkFailure,
        AuthErrorCategory::AccountUnavailable,
        AuthErrorCategory::Internal,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let maya = sign_in(&mut first, "maya").await;
        let sam = sign_in(&mut first, "sam").await;
        drop(first);
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        state.lock().expect("fake state").validate_error = Some(category);

        assert_eq!(
            coordinator
                .select_account(&account_ref(&maya))
                .await
                .expect("select maya offline"),
            AccountSelection::Active {
                session: maya.clone(),
                validation: ValidationStatus::Deferred,
            }
        );
        assert_eq!(coordinator.snapshot().active_session, Some(maya.clone()));
        assert_eq!(
            storage.load_active_account().expect("maya active"),
            Some(account_ref(&maya))
        );
        assert!(
            coordinator
                .snapshot()
                .accounts
                .iter()
                .all(|saved| saved.has_stored_access)
        );
        {
            let fake = state.lock().expect("fake state");
            assert!(fake.credentials.contains_key(&account_ref(&maya)));
            assert!(fake.credentials.contains_key(&account_ref(&sam)));
            assert!(fake.sessions.contains_key(&maya.session_ref.0));
            assert!(fake.sessions.contains_key(&sam.session_ref.0));
        }

        assert_eq!(
            coordinator
                .select_account(&account_ref(&sam))
                .await
                .expect("select sam offline"),
            AccountSelection::Active {
                session: sam.clone(),
                validation: ValidationStatus::Deferred,
            }
        );
        assert_eq!(coordinator.snapshot().active_session, Some(sam.clone()));
        assert_eq!(
            storage.load_active_account().expect("sam active"),
            Some(account_ref(&sam))
        );

        state.lock().expect("fake state").validate_error = None;
        assert_eq!(
            coordinator
                .validate_session(&sam)
                .await
                .expect("online validation"),
            sam
        );
    }
}

#[tokio::test]
async fn selecting_account_rejects_mismatched_offline_restored_session() {
    let storage = Arc::new(MemoryAppStorage::new());
    let account = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let mut saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    saved.has_stored_access = true;
    storage.save_accounts(&[saved]).expect("save account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut mismatched = test_session(CONNECTION_ID, "maya");
    mismatched.identity.user_id = "sam".to_string();
    state
        .lock()
        .expect("fake state")
        .sessions
        .insert(mismatched.session_ref.0.clone(), mismatched);
    state.lock().expect("fake state").validate_error = Some(AuthErrorCategory::Unreachable);

    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert_eq!(
        coordinator
            .select_account(&account)
            .await
            .expect("select mismatched account"),
        AccountSelection::SignInRequired
    );
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(storage.load_active_account().expect("active account"), None);
    assert!(!coordinator.snapshot().accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
}

#[tokio::test]
async fn validating_session_with_auth_rejection_clears_active_and_stored_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    state.lock().expect("fake state").validate_error = Some(AuthErrorCategory::SessionExpired);

    let error = coordinator
        .validate_session(&session)
        .await
        .expect_err("rejected session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(storage.load_active_account().expect("cleared active"), None);
    assert!(!snapshot.accounts[0].has_stored_access);
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert!(!fake.sessions.contains_key(&session.session_ref.0));
}

#[tokio::test]
async fn selecting_account_with_rejected_validation_requires_sign_in_and_clears_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        state.lock().expect("fake state").validate_error = Some(category);

        assert_eq!(
            coordinator
                .select_account(&account)
                .await
                .expect("select rejected"),
            AccountSelection::SignInRequired
        );
        let snapshot = coordinator.snapshot();
        assert!(snapshot.active_session.is_none());
        assert_eq!(storage.load_active_account().expect("cleared active"), None);
        let saved = snapshot
            .accounts
            .iter()
            .find(|saved| saved.account == account)
            .expect("saved account");
        assert!(!saved.has_stored_access);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert!(!fake.sessions.contains_key(&session.session_ref.0));
    }
}

#[tokio::test]
async fn sign_out_and_remove_clear_persisted_active_account() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;

    coordinator.sign_out(&session).await.expect("sign out");
    assert_eq!(storage.load_active_account().expect("cleared"), None);
    assert!(coordinator.snapshot().active_session.is_none());

    let session = sign_in(&mut coordinator, "maya").await;
    coordinator
        .forget_account(&account_ref(&session))
        .await
        .expect("forget");
    assert_eq!(storage.load_active_account().expect("cleared"), None);
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(coordinator.snapshot().accounts.len(), 0);
}

#[tokio::test]
async fn missing_stored_session_requires_sign_in_and_clears_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    drop(first);
    state.lock().expect("fake state").sessions.clear();

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn temporary_secret_store_error_on_launch_preserves_stored_access_and_secrets() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    drop(first);
    state.lock().expect("fake state").restore_error = Some(AuthErrorCategory::Internal);

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(snapshot.accounts[0].has_stored_access);
    assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(fake.sessions.contains_key(&session.session_ref.0));
    }

    state.lock().expect("fake state").restore_error = None;
    reopened.restore_active_account().await;
    assert_eq!(reopened.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn secret_store_error_during_selection_preserves_stored_access_and_secrets() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    drop(first);
    state.lock().expect("fake state").restore_error = Some(AuthErrorCategory::Internal);

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let error = reopened
        .select_account(&account)
        .await
        .expect_err("secret store error");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert!(snapshot.accounts[0].has_stored_access);
    assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(fake.sessions.contains_key(&session.session_ref.0));
    }

    state.lock().expect("fake state").restore_error = None;
    assert_eq!(
        reopened
            .select_account(&account)
            .await
            .expect("select retry"),
        AccountSelection::Active {
            session: session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
}

#[tokio::test]
async fn corrupt_stored_access_on_launch_requires_sign_in_and_clears_provider_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        state.lock().expect("fake state").restore_error = Some(category);

        let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        reopened.restore_active_account().await;
        let snapshot = reopened.snapshot();
        assert!(snapshot.active_session.is_none());
        assert!(!snapshot.accounts[0].has_stored_access);
        assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
}

#[tokio::test]
async fn corrupt_stored_access_during_selection_requires_sign_in_and_clears_provider_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        state.lock().expect("fake state").restore_error = Some(category);

        let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        assert_eq!(
            reopened
                .select_account(&account)
                .await
                .expect("select corrupt"),
            AccountSelection::SignInRequired
        );
        assert!(reopened.snapshot().active_session.is_none());
        assert!(
            !reopened
                .snapshot()
                .accounts
                .iter()
                .find(|saved| saved.account == account)
                .expect("saved account")
                .has_stored_access
        );
        assert_eq!(storage.load_active_account().expect("active"), None);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
}

#[tokio::test]
async fn sign_out_queues_cleanup_retry_when_provider_cleanup_fails() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    state.lock().expect("fake state").failures.sign_out = true;

    let outcome = coordinator
        .sign_out(&session)
        .await
        .expect("local sign-out completes");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup"),
        vec![PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        }]
    );
    assert!(
        state
            .lock()
            .expect("fake state")
            .credentials
            .contains_key(&account)
    );

    state.lock().expect("fake state").failures.sign_out = false;
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanup")
            .len(),
        0
    );
    assert!(
        !state
            .lock()
            .expect("fake state")
            .credentials
            .contains_key(&account)
    );
    assert_eq!(reopened.snapshot().accounts.len(), 1);
    assert!(!reopened.snapshot().accounts[0].has_stored_access);
}

#[tokio::test]
async fn stale_persisted_active_account_is_ignored() {
    let storage = Arc::new(MemoryAppStorage::new());
    storage
        .save_active_account(Some(&AccountRef {
            connection_id: ConnectionId(CONNECTION_ID.to_string()),
            user_id: "missing".to_string(),
        }))
        .expect("stale active account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    coordinator.restore_active_account().await;
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(storage.load_active_account().expect("cleared"), None);
}

#[tokio::test]
async fn retry_pending_secret_cleanups_resolves_recovered_store_without_losing_entries() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let maya = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let sam = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "sam".to_string(),
    };
    storage
        .save_accounts(&[
            test_saved_account(
                CONNECTION_ID,
                "maya",
                "freshrss-greader",
                "greader",
                "https://reader.example",
            ),
            test_saved_account(
                CONNECTION_ID,
                "sam",
                "freshrss-greader",
                "greader",
                "https://reader.example",
            ),
        ])
        .expect("saved accounts");
    for account in [&maya, &sam] {
        storage
            .save_pending_secret_cleanup(&PendingSecretCleanup {
                account: account.clone(),
                backend_kind: "greader".to_string(),
            })
            .expect("pending cleanup");
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials(&account.user_id));
        let session = test_session(CONNECTION_ID, &account.user_id);
        fake.sessions.insert(session.session_ref.0.clone(), session);
    }
    state.lock().expect("fake state").failures.forget_account = true;
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));

    coordinator.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        2
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&maya));
        assert!(fake.credentials.contains_key(&sam));
        assert!(fake.sessions.contains_key("session-maya"));
        assert!(fake.sessions.contains_key("session-sam"));
    }

    state.lock().expect("fake state").failures.forget_account = false;
    coordinator.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanups")
            .len(),
        0
    );
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&maya));
    assert!(!fake.credentials.contains_key(&sam));
    assert!(fake.sessions.contains_key("session-maya"));
    assert!(fake.sessions.contains_key("session-sam"));
}

#[tokio::test]
async fn sign_in_preserves_pending_cleanup_without_persistent_storage() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");
    state.lock().expect("fake state").persistent_secret_storage = false;

    let _ = sign_in(&mut coordinator, "maya").await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup preserved")
            .len(),
        1
    );

    state.lock().expect("fake state").persistent_secret_storage = true;
    let _ = sign_in(&mut coordinator, "maya").await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
}

#[tokio::test]
async fn mismatched_redirect_callback_keeps_attempt_available_for_next_callback() {
    let state = Arc::new(Mutex::new(FakeState {
        redirect: true,
        ..FakeState::default()
    }));
    let provider = fake_provider_with_state("freshrss", "freshrss:https://reader.example", state);
    let mut coordinator = AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
        .expect("coordinator");
    let connection = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "freshrss-extension".to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect("describe");
    let AuthStep::RedirectRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        ..
    } = coordinator
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: "dev.otium.reader://auth/callback?code=code&state=wrong".to_string(),
            },
        )
        .await
        .expect("ignored callback")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);
    let AuthStep::Completed { session } = coordinator
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: "dev.otium.reader://auth/callback?code=code&state=expected".to_string(),
            },
        )
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "maya");
}
