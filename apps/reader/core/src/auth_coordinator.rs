use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    AccountRef, AccountSelection, AppStorage, AttemptId, AuthError, AuthErrorCategory,
    AuthProvider, AuthSnapshot, AuthStep, BackendConnectionDraft, Connection, ConnectionDraft,
    ConnectionId, CredentialValues, OptionId, RedirectResult, SavedAccount, Session,
    SignOutOutcome, UserPreferences, service_definition,
};

#[derive(Debug, Clone)]
struct ConnectionInfo {
    service_id: String,
    backend_kind: String,
    display_address: String,
}

pub struct AuthCoordinator<P> {
    provider: P,
    storage: Arc<dyn AppStorage>,
    connections: HashMap<ConnectionId, ConnectionInfo>,
    accounts: Vec<SavedAccount>,
    active_session: Option<Session>,
}

impl<P: AuthProvider> AuthCoordinator<P> {
    /// Creates a coordinator backed by the app-owned non-secret storage.
    ///
    /// # Errors
    ///
    /// Returns a structured category when stored accounts cannot be loaded.
    pub fn new(provider: P, storage: Arc<dyn AppStorage>) -> Result<Self, AuthError> {
        let accounts = storage.load_accounts()?;
        Ok(Self {
            provider,
            storage,
            connections: HashMap::new(),
            accounts,
            active_session: None,
        })
    }

    #[must_use]
    pub fn snapshot(&self) -> AuthSnapshot {
        AuthSnapshot {
            accounts: self.accounts.clone(),
            active_session: self.active_session.clone(),
        }
    }

    /// Loads preferences for the active signed-in account.
    ///
    /// # Errors
    ///
    /// Returns an error when no account is signed in or local preferences cannot be read.
    pub fn load_preferences(&self) -> Result<UserPreferences, AuthError> {
        let account = self.active_account()?;
        Ok(self.storage.load_preferences(&account)?)
    }

    /// Stores one preference for the active signed-in account.
    ///
    /// # Errors
    ///
    /// Returns an error when no account is signed in or the preference cannot be written.
    pub fn set_preference(&self, key: &str, value: &serde_json::Value) -> Result<(), AuthError> {
        let account = self.active_account()?;
        self.storage.set_preference(&account, key, value)?;
        Ok(())
    }

    /// Describes a connection draft and remembers its non-secret metadata for saved accounts.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the target is invalid, unreachable, or unsupported.
    pub async fn describe_connection(
        &mut self,
        draft: ConnectionDraft,
    ) -> Result<Connection, AuthError> {
        let service = service_definition(&draft.service_id)
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Unsupported))?;
        if service.backend_kind != self.provider.backend_kind() {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let backend = self
            .provider
            .describe_connection(BackendConnectionDraft {
                profile: service.backend_profile.to_string(),
                server_address: draft.server_address,
            })
            .await?;
        let connection = Connection {
            id: backend.id,
            service_id: service.id.to_string(),
            backend_kind: service.backend_kind.to_string(),
            display_address: backend.display_address,
            auth_options: backend.auth_options,
        };
        self.connections.insert(
            connection.id.clone(),
            ConnectionInfo {
                service_id: connection.service_id.clone(),
                backend_kind: connection.backend_kind.clone(),
                display_address: connection.display_address.clone(),
            },
        );
        Ok(connection)
    }

    /// Starts a sign-in option on a described connection.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the option changed or is unavailable.
    pub async fn begin_auth(
        &mut self,
        connection_id: &ConnectionId,
        option_id: &OptionId,
    ) -> Result<AuthStep, AuthError> {
        self.provider.begin_auth(connection_id, option_id).await
    }

    /// Submits credentials and records the signed-in account as saved when authentication completes.
    ///
    /// # Errors
    ///
    /// Returns a structured category when credentials are rejected or the attempt is invalid.
    pub async fn submit_credentials(
        &mut self,
        attempt_id: &AttemptId,
        values: &CredentialValues,
    ) -> Result<AuthStep, AuthError> {
        let step = self.provider.submit_credentials(attempt_id, values).await?;

        if let AuthStep::Completed { session } = &step {
            self.activate_session(session.clone())?;
        }

        Ok(step)
    }

    /// Delivers a redirect outcome and records the signed-in account when authentication completes.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the handoff fails or the attempt is invalid.
    pub async fn submit_redirect_result(
        &mut self,
        attempt_id: &AttemptId,
        result: RedirectResult,
    ) -> Result<AuthStep, AuthError> {
        let step = self
            .provider
            .submit_redirect_result(attempt_id, result)
            .await?;

        if let AuthStep::Completed { session } = &step {
            self.activate_session(session.clone())?;
        }

        Ok(step)
    }

    /// Cancels a pending auth attempt.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the attempt is unknown or already finished.
    pub async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        self.provider.cancel_auth(attempt_id).await
    }

    /// Restores and validates a saved account, silently renewing it where the provider can.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the target is unreachable or validation fails unexpectedly.
    pub async fn select_account(
        &mut self,
        account: &AccountRef,
    ) -> Result<AccountSelection, AuthError> {
        let Some(session) = self.provider.restore_session(account).await? else {
            self.mark_sign_in_required(account)?;
            return Ok(AccountSelection::SignInRequired);
        };

        match self.provider.validate_session(&session).await {
            Ok(validated) => {
                if validated.connection_id != account.connection_id
                    || validated.identity.user_id != account.user_id
                {
                    return Err(AuthError::new(AuthErrorCategory::Internal));
                }

                self.update_account(&validated, true)?;
                self.active_session = Some(validated.clone());
                Ok(AccountSelection::Active { session: validated })
            }
            Err(error)
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired | AuthErrorCategory::InvalidCredentials
                ) =>
            {
                self.mark_sign_in_required(account)?;
                self.clear_active_if_account(account);
                Ok(AccountSelection::SignInRequired)
            }
            Err(error) => Err(error),
        }
    }

    /// Validates the active session and silently renews it where the provider can.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the session is rejected or validation cannot complete.
    pub async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        match self.provider.validate_session(session).await {
            Ok(validated) => {
                self.update_account(&validated, true)?;
                self.active_session = Some(validated.clone());
                Ok(validated)
            }
            Err(error) => {
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired | AuthErrorCategory::InvalidCredentials
                ) {
                    let account = account_ref(session);
                    self.mark_sign_in_required(&account)?;
                    self.clear_active_if_account(&account);
                }

                Err(error)
            }
        }
    }

    /// Signs out a session, clearing its stored access while keeping the saved account and local data.
    ///
    /// # Errors
    ///
    /// Returns a structured category when provider or account storage cannot be updated.
    pub async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
        let outcome = self.provider.sign_out(session).await?;
        let account = account_ref(session);
        self.mark_sign_in_required(&account)?;
        self.clear_active_if_account(&account);
        Ok(outcome)
    }

    /// Removes a saved account and its provider-held credentials and sessions.
    ///
    /// # Errors
    ///
    /// Returns a structured category when provider or local storage cannot be cleared.
    pub async fn forget_account(
        &mut self,
        account: &AccountRef,
    ) -> Result<SignOutOutcome, AuthError> {
        let outcome = self.provider.forget_account(account).await?;
        self.storage.delete_user_data(account)?;
        let mut accounts = self.accounts.clone();
        accounts.retain(|saved| saved.account != *account);
        self.storage.save_accounts(&accounts)?;
        self.accounts = accounts;
        self.clear_active_if_account(account);
        Ok(outcome)
    }

    fn active_account(&self) -> Result<AccountRef, AuthError> {
        self.active_session.as_ref().map_or_else(
            || Err(AuthError::new(AuthErrorCategory::Unauthorized)),
            |session| Ok(account_ref(session)),
        )
    }

    fn activate_session(&mut self, session: Session) -> Result<(), AuthError> {
        let Some(info) = self.connections.get(&session.connection_id).cloned() else {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        };
        let account = account_ref(&session);
        let mut accounts = self.accounts.clone();

        if let Some(saved) = accounts.iter_mut().find(|saved| saved.account == account) {
            saved.service_id = info.service_id;
            saved.backend_kind = info.backend_kind;
            saved.display_address = info.display_address;
            saved.identity = session.identity.clone();
            saved.has_stored_access = true;
        } else {
            accounts.push(SavedAccount {
                account,
                service_id: info.service_id,
                backend_kind: info.backend_kind,
                display_address: info.display_address,
                identity: session.identity.clone(),
                has_stored_access: true,
            });
        }

        self.storage.save_accounts(&accounts)?;
        self.accounts = accounts;
        self.active_session = Some(session);
        Ok(())
    }

    fn update_account(
        &mut self,
        session: &Session,
        has_stored_access: bool,
    ) -> Result<(), AuthError> {
        let account = account_ref(session);
        let mut accounts = self.accounts.clone();

        if let Some(saved) = accounts.iter_mut().find(|saved| saved.account == account) {
            saved.identity = session.identity.clone();
            saved.has_stored_access = has_stored_access;
            self.storage.save_accounts(&accounts)?;
            self.accounts = accounts;
        }

        Ok(())
    }

    fn mark_sign_in_required(&mut self, account: &AccountRef) -> Result<(), AuthError> {
        let mut accounts = self.accounts.clone();
        let Some(saved) = accounts.iter_mut().find(|saved| saved.account == *account) else {
            return Ok(());
        };
        if !saved.has_stored_access {
            return Ok(());
        }
        saved.has_stored_access = false;
        self.storage.save_accounts(&accounts)?;
        self.accounts = accounts;
        Ok(())
    }

    fn clear_active_if_account(&mut self, account: &AccountRef) {
        if self
            .active_session
            .as_ref()
            .is_some_and(|active| account_ref(active) == *account)
        {
            self.active_session = None;
        }
    }
}

fn account_ref(session: &Session) -> AccountRef {
    AccountRef {
        connection_id: session.connection_id.clone(),
        user_id: session.identity.user_id.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use async_trait::async_trait;

    use super::*;
    use crate::storage::MemoryAppStorage;
    use crate::{
        AuthOption, AuthOptionKind, BackendConnection, CredentialField, RemoteSignOut, SessionRef,
        SignOutOutcome, UserIdentity,
    };

    const CONNECTION_ID: &str = "greader:https://reader.example";
    const OPTION_ID: &str = "greader-api-password";
    const USERNAME_FIELD: &str = "username";
    const PASSWORD_FIELD: &str = "api_password";

    struct FakeProvider {
        attempts: u8,
        failures: FakeFailures,
        sessions: HashMap<String, Session>,
        credentials: HashMap<AccountRef, CredentialValues>,
    }

    #[derive(Default)]
    struct FakeFailures {
        forget_account: bool,
    }

    impl FakeProvider {
        fn new() -> Self {
            Self {
                attempts: 0,
                failures: FakeFailures::default(),
                sessions: HashMap::new(),
                credentials: HashMap::new(),
            }
        }

        fn session(user_id: &str) -> Session {
            Session {
                session_ref: SessionRef(format!("session-{user_id}")),
                connection_id: ConnectionId(CONNECTION_ID.to_string()),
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
            "greader"
        }

        async fn describe_connection(
            &mut self,
            _draft: BackendConnectionDraft,
        ) -> Result<BackendConnection, AuthError> {
            Ok(BackendConnection {
                id: ConnectionId(CONNECTION_ID.to_string()),
                display_address: "https://reader.example".to_string(),
                auth_options: vec![AuthOption {
                    id: OptionId(OPTION_ID.to_string()),
                    kind: AuthOptionKind::Credentials,
                    label: "Sign in".to_string(),
                    help: None,
                    credential_fields: vec![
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
                    ],
                }],
            })
        }

        async fn begin_auth(
            &mut self,
            _connection_id: &ConnectionId,
            _option_id: &OptionId,
        ) -> Result<AuthStep, AuthError> {
            self.attempts = self.attempts.wrapping_add(1);
            Ok(AuthStep::CredentialsRequired {
                attempt_id: AttemptId(format!("attempt-{}", self.attempts)),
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
                connection_id: ConnectionId(CONNECTION_ID.to_string()),
                user_id: username.clone(),
            };
            let session = Self::session(username);
            self.sessions
                .insert(session.session_ref.0.clone(), session.clone());
            self.credentials.insert(account, values.clone());
            Ok(AuthStep::Completed { session })
        }

        async fn submit_redirect_result(
            &mut self,
            _attempt_id: &AttemptId,
            _result: RedirectResult,
        ) -> Result<AuthStep, AuthError> {
            Err(AuthError::new(AuthErrorCategory::Unsupported))
        }

        async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
            Ok(AuthStep::Cancelled {
                attempt_id: attempt_id.clone(),
            })
        }

        async fn restore_session(
            &mut self,
            account: &AccountRef,
        ) -> Result<Option<Session>, AuthError> {
            Ok(self
                .sessions
                .get(&format!("session-{}", account.user_id))
                .cloned())
        }

        async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
            if self.credentials.contains_key(&account_ref(session)) {
                Ok(session.clone())
            } else {
                Err(AuthError::new(AuthErrorCategory::SessionExpired))
            }
        }

        async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
            let account = account_ref(session);
            self.sessions
                .retain(|_, stored| account_ref(stored) != account);
            self.credentials.remove(&account);
            Ok(SignOutOutcome {
                remote: RemoteSignOut::NotSupported,
            })
        }

        async fn forget_account(
            &mut self,
            account: &AccountRef,
        ) -> Result<SignOutOutcome, AuthError> {
            if self.failures.forget_account {
                return Err(AuthError::new(AuthErrorCategory::Internal));
            }
            self.sessions
                .retain(|_, stored| account_ref(stored) != *account);
            self.credentials.remove(account);
            Ok(SignOutOutcome {
                remote: RemoteSignOut::NotSupported,
            })
        }
    }

    fn coordinator_with(storage: Arc<MemoryAppStorage>) -> AuthCoordinator<FakeProvider> {
        AuthCoordinator::new(FakeProvider::new(), storage).expect("coordinator")
    }

    fn coordinator() -> AuthCoordinator<FakeProvider> {
        coordinator_with(Arc::new(MemoryAppStorage::new()))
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

    async fn sign_in(coordinator: &mut AuthCoordinator<FakeProvider>, username: &str) -> Session {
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
    async fn selecting_signed_out_account_requires_sign_in_and_restore_reactivates() {
        let mut coordinator = coordinator();
        let session = sign_in(&mut coordinator, "maya").await;
        let account = account_ref(&session);
        coordinator.sign_out(&session).await.expect("sign out");

        assert_eq!(
            coordinator.select_account(&account).await.expect("select"),
            AccountSelection::SignInRequired
        );

        let restored = sign_in(&mut coordinator, "maya").await;
        coordinator.sign_out(&restored).await.expect("sign out");
        coordinator
            .provider
            .credentials
            .insert(account.clone(), credentials("maya"));
        coordinator
            .provider
            .sessions
            .insert(restored.session_ref.0.clone(), restored.clone());

        assert_eq!(
            coordinator.select_account(&account).await.expect("select"),
            AccountSelection::Active { session: restored }
        );
    }

    #[tokio::test]
    async fn accounts_persist_without_provider_secrets_across_restart() {
        let storage = Arc::new(MemoryAppStorage::new());
        let mut first = coordinator_with(Arc::clone(&storage));
        let session = sign_in(&mut first, "maya").await;
        assert_eq!(storage.load_accounts().expect("stored accounts").len(), 1);

        let reopened = coordinator_with(Arc::clone(&storage));
        let snapshot = reopened.snapshot();
        assert_eq!(snapshot.accounts.len(), 1);
        assert_eq!(snapshot.accounts[0].account, account_ref(&session));
        assert!(snapshot.active_session.is_none());
        assert!(!snapshot.accounts[0].has_stored_access);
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
    async fn forgetting_account_keeps_local_state_when_credentials_cannot_be_cleared() {
        let mut coordinator = coordinator();
        let maya = sign_in(&mut coordinator, "maya").await;
        let account = account_ref(&maya);
        coordinator
            .set_preference("show_read.feed", &serde_json::json!(true))
            .expect("preference");
        coordinator.provider.failures.forget_account = true;

        let error = coordinator
            .forget_account(&account)
            .await
            .expect_err("credential clearing failed");

        assert_eq!(error.category, AuthErrorCategory::Internal);
        assert_eq!(coordinator.snapshot().accounts.len(), 1);
        assert_eq!(coordinator.snapshot().active_session, Some(maya));
        assert_eq!(
            coordinator
                .load_preferences()
                .expect("kept preferences")
                .values
                .get("show_read.feed"),
            Some(&serde_json::json!(true))
        );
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
}
