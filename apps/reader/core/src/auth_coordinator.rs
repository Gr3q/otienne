use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    AccountRef, AccountSelection, AppStorage, AttemptId, AuthError, AuthErrorCategory,
    AuthProvider, AuthSnapshot, AuthStep, BackendConnectionDraft, Connection, ConnectionDraft,
    ConnectionId, CredentialValues, OptionId, PendingSecretCleanup, RedirectResult, RemoteSignOut,
    SavedAccount, Session, SignOutOutcome, UserPreferences, service_definition,
};

#[derive(Debug, Clone)]
struct ConnectionInfo {
    service_id: String,
    backend_kind: String,
    display_address: String,
}

pub struct AuthCoordinator {
    providers: HashMap<String, Box<dyn AuthProvider>>,
    storage: Arc<dyn AppStorage>,
    connections: HashMap<ConnectionId, ConnectionInfo>,
    attempts: HashMap<AttemptId, String>,
    accounts: Vec<SavedAccount>,
    active_account: Option<AccountRef>,
    active_session: Option<Session>,
}

impl AuthCoordinator {
    /// Creates a coordinator backed by provider instances and app-owned non-secret storage.
    ///
    /// # Errors
    ///
    /// Returns a structured category when provider registration or stored accounts are invalid.
    pub fn new(
        providers: impl IntoIterator<Item = Box<dyn AuthProvider>>,
        storage: Arc<dyn AppStorage>,
    ) -> Result<Self, AuthError> {
        let mut provider_map = HashMap::new();
        for provider in providers {
            let backend_kind = provider.backend_kind().to_string();
            if provider_map.insert(backend_kind, provider).is_some() {
                return Err(AuthError::new(AuthErrorCategory::Internal));
            }
        }
        if provider_map.is_empty() {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        let accounts = storage.load_accounts()?;
        let active_account = storage.load_active_account()?;
        Ok(Self {
            providers: provider_map,
            storage,
            connections: HashMap::new(),
            attempts: HashMap::new(),
            accounts,
            active_account,
            active_session: None,
        })
    }

    /// Retries provider secret cleanup for accounts whose cleanup was deferred.
    pub async fn retry_pending_secret_cleanups(&mut self) {
        let Ok(cleanups) = self.storage.load_pending_secret_cleanups() else {
            return;
        };
        for cleanup in cleanups {
            let cleared = match self.providers.get_mut(&cleanup.backend_kind) {
                Some(provider) => provider.forget_account(&cleanup.account).await.is_ok(),
                None => false,
            };
            if cleared {
                let _ = self.storage.delete_pending_secret_cleanup(&cleanup.account);
            }
        }
    }

    /// Restores the persisted active account's local session without network access.
    ///
    /// Missing or corrupt provider session material leaves the coordinator in the
    /// saved-accounts flow. Temporary secret-store errors preserve stored access and
    /// secrets so a later launch or selection can restore them.
    pub async fn restore_active_account(&mut self) {
        self.retry_pending_secret_cleanups().await;
        let Some(account) = self.active_account.clone() else {
            return;
        };
        let has_stored_access = self
            .accounts
            .iter()
            .find(|saved| saved.account == account)
            .map(|saved| saved.has_stored_access);
        let Some(has_stored_access) = has_stored_access else {
            let _ = self.storage.save_active_account(None);
            self.active_account = None;
            return;
        };
        let Ok(backend_kind) = self.account_backend_kind(&account) else {
            return;
        };
        if !has_stored_access {
            if self
                .active_session
                .as_ref()
                .is_some_and(|active| account_ref(active) == account)
            {
                self.active_session = None;
            }
            self.clear_provider_access(&backend_kind, &account).await;
            return;
        }
        let restored = match self.provider_mut(&backend_kind) {
            Ok(provider) => provider.restore_session(&account).await,
            Err(error) => Err(error),
        };
        match restored {
            Ok(Some(session))
                if session.connection_id == account.connection_id
                    && session.identity.user_id == account.user_id =>
            {
                let _ = self.update_account(&session, true);
                self.active_session = Some(session);
            }
            Ok(Some(_) | None) => {
                self.clear_unusable_stored_access(&backend_kind, &account)
                    .await;
            }
            Err(error) if is_stored_access_corrupt(error.category) => {
                self.clear_unusable_stored_access(&backend_kind, &account)
                    .await;
            }
            Err(_) => {}
        }
    }

    async fn clear_unusable_stored_access(&mut self, backend_kind: &str, account: &AccountRef) {
        let _ = self.mark_sign_in_required(account);
        if self
            .active_session
            .as_ref()
            .is_some_and(|active| account_ref(active) == *account)
        {
            self.active_session = None;
        }
        self.clear_provider_access(backend_kind, account).await;
    }

    async fn clear_provider_access(&mut self, backend_kind: &str, account: &AccountRef) {
        let cleared = match self.providers.get_mut(backend_kind) {
            Some(provider) => provider.forget_account(account).await.is_ok(),
            None => false,
        };
        if cleared {
            let _ = self.storage.delete_pending_secret_cleanup(account);
        } else {
            let _ = self.record_pending_cleanup(backend_kind, account);
        }
    }

    fn record_pending_cleanup(
        &mut self,
        backend_kind: &str,
        account: &AccountRef,
    ) -> Result<(), AuthError> {
        self.storage
            .save_pending_secret_cleanup(&PendingSecretCleanup {
                account: account.clone(),
                backend_kind: backend_kind.to_string(),
            })
            .map_err(AuthError::from)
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
        let backend_kind = service.backend_kind.to_string();
        let backend = self
            .provider_mut(&backend_kind)?
            .describe_connection(BackendConnectionDraft {
                profile: service.backend_profile.to_string(),
                server_address: draft.server_address,
            })
            .await?;
        let connection = Connection {
            id: backend.id,
            service_id: service.id.to_string(),
            backend_kind,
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
        let backend_kind = self
            .connections
            .get(connection_id)
            .map(|info| info.backend_kind.clone())
            .ok_or_else(|| AuthError::new(AuthErrorCategory::AuthOptionsChanged))?;
        let step = self
            .provider_mut(&backend_kind)?
            .begin_auth(connection_id, option_id)
            .await?;
        self.record_step(step, &backend_kind)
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
        let backend_kind = self.take_attempt_backend(attempt_id)?;
        let step = self
            .provider_mut(&backend_kind)?
            .submit_credentials(attempt_id, values)
            .await?;
        self.record_step(step, &backend_kind)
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
        let backend_kind = self.take_attempt_backend(attempt_id)?;
        let step = self
            .provider_mut(&backend_kind)?
            .submit_redirect_result(attempt_id, result)
            .await?;
        self.record_step(step, &backend_kind)
    }

    /// Cancels a pending auth attempt.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the attempt is unknown or already finished.
    pub async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        let Some(backend_kind) = self.attempts.remove(attempt_id) else {
            return Ok(AuthStep::Cancelled {
                attempt_id: attempt_id.clone(),
            });
        };
        let step = self
            .provider_mut(&backend_kind)?
            .cancel_auth(attempt_id)
            .await?;
        self.record_step(step, &backend_kind)
    }

    /// Restores a saved account, validating and silently renewing it where possible.
    ///
    /// Inconclusive validation failures keep the locally restored session active so the
    /// account can open offline; only genuine auth rejection requires sign-in.
    ///
    /// # Errors
    ///
    /// Returns a structured category when local session state cannot be read or validated state is invalid.
    pub async fn select_account(
        &mut self,
        account: &AccountRef,
    ) -> Result<AccountSelection, AuthError> {
        let backend_kind = self.account_backend_kind(account)?;
        let has_stored_access = self
            .accounts
            .iter()
            .find(|saved| saved.account == *account)
            .is_some_and(|saved| saved.has_stored_access);
        if !has_stored_access {
            self.clear_provider_access(&backend_kind, account).await;
            self.mark_sign_in_required(account)?;
            self.clear_active_if_account(account)?;
            return Ok(AccountSelection::SignInRequired);
        }
        let restored = self
            .provider_mut(&backend_kind)?
            .restore_session(account)
            .await;
        let session = match restored {
            Ok(Some(session)) => session,
            Ok(None) => {
                self.clear_provider_access(&backend_kind, account).await;
                self.mark_sign_in_required(account)?;
                self.clear_active_if_account(account)?;
                return Ok(AccountSelection::SignInRequired);
            }
            Err(error) if is_stored_access_corrupt(error.category) => {
                self.clear_provider_access(&backend_kind, account).await;
                self.mark_sign_in_required(account)?;
                self.clear_active_if_account(account)?;
                return Ok(AccountSelection::SignInRequired);
            }
            Err(error) => return Err(error),
        };
        let validation = self
            .provider_mut(&backend_kind)?
            .validate_session(&session)
            .await;

        match validation {
            Ok(validated) => {
                if validated.connection_id != account.connection_id
                    || validated.identity.user_id != account.user_id
                {
                    return Err(AuthError::new(AuthErrorCategory::Internal));
                }

                self.update_account(&validated, true)?;
                self.set_active_account(account)?;
                self.active_session = Some(validated.clone());
                Ok(AccountSelection::Active { session: validated })
            }
            Err(error) if is_auth_rejection(error.category) => {
                self.clear_provider_access(&backend_kind, account).await;
                self.mark_sign_in_required(account)?;
                self.clear_active_if_account(account)?;
                Ok(AccountSelection::SignInRequired)
            }
            Err(_) => {
                self.update_account(&session, true)?;
                self.set_active_account(account)?;
                self.active_session = Some(session.clone());
                Ok(AccountSelection::Active { session })
            }
        }
    }

    /// Validates the active session and silently renews it where the provider can.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the session is rejected or validation cannot complete.
    pub async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        let account = account_ref(session);
        let backend_kind = self.account_backend_kind(&account)?;
        match self
            .provider_mut(&backend_kind)?
            .validate_session(session)
            .await
        {
            Ok(validated) => {
                self.update_account(&validated, true)?;
                self.set_active_account(&account)?;
                self.active_session = Some(validated.clone());
                Ok(validated)
            }
            Err(error) => {
                if is_auth_rejection(error.category) {
                    self.clear_provider_access(&backend_kind, &account).await;
                    self.mark_sign_in_required(&account)?;
                    self.clear_active_if_account(&account)?;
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
        let account = account_ref(session);
        let backend_kind = self.account_backend_kind(&account)?;
        let result = self.provider_mut(&backend_kind)?.sign_out(session).await;
        let outcome = match result {
            Ok(outcome) => {
                let _ = self.storage.delete_pending_secret_cleanup(&account);
                outcome
            }
            Err(error) => {
                self.record_pending_cleanup(&backend_kind, &account)?;
                SignOutOutcome {
                    remote: RemoteSignOut::Failed {
                        category: error.category,
                    },
                }
            }
        };
        self.mark_sign_in_required(&account)?;
        self.clear_active_if_account(&account)?;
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
        let backend_kind = self.account_backend_kind(account)?;
        self.record_pending_cleanup(&backend_kind, account)?;
        let result = self
            .provider_mut(&backend_kind)?
            .forget_account(account)
            .await;
        let (outcome, cleared) = match result {
            Ok(outcome) => (outcome, true),
            Err(error) => (
                SignOutOutcome {
                    remote: RemoteSignOut::Failed {
                        category: error.category,
                    },
                },
                false,
            ),
        };
        self.storage.delete_user_data(account)?;
        let mut accounts = self.accounts.clone();
        accounts.retain(|saved| saved.account != *account);
        self.storage.save_accounts(&accounts)?;
        self.accounts = accounts;
        self.clear_active_if_account(account)?;
        if cleared {
            let _ = self.storage.delete_pending_secret_cleanup(account);
        }
        Ok(outcome)
    }

    fn provider_mut(
        &mut self,
        backend_kind: &str,
    ) -> Result<&mut Box<dyn AuthProvider>, AuthError> {
        self.providers
            .get_mut(backend_kind)
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Unsupported))
    }

    fn account_backend_kind(&self, account: &AccountRef) -> Result<String, AuthError> {
        self.accounts
            .iter()
            .find(|saved| saved.account == *account)
            .map(|saved| saved.backend_kind.clone())
            .or_else(|| {
                self.connections
                    .get(&account.connection_id)
                    .map(|info| info.backend_kind.clone())
            })
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))
    }

    fn take_attempt_backend(&mut self, attempt_id: &AttemptId) -> Result<String, AuthError> {
        self.attempts
            .remove(attempt_id)
            .ok_or_else(|| AuthError::new(AuthErrorCategory::AuthOptionsChanged))
    }

    fn record_step(&mut self, step: AuthStep, backend_kind: &str) -> Result<AuthStep, AuthError> {
        match &step {
            AuthStep::CredentialsRequired { attempt_id, .. }
            | AuthStep::ChallengeRequired { attempt_id, .. }
            | AuthStep::RedirectRequired { attempt_id, .. } => {
                self.attempts
                    .insert(attempt_id.clone(), backend_kind.to_string());
            }
            AuthStep::Completed { session } => {
                self.activate_session(session.clone())?;
            }
            AuthStep::Cancelled { attempt_id } => {
                self.attempts.remove(attempt_id);
            }
        }
        Ok(step)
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
                account: account.clone(),
                service_id: info.service_id,
                backend_kind: info.backend_kind,
                display_address: info.display_address,
                identity: session.identity.clone(),
                has_stored_access: true,
            });
        }

        self.storage.save_accounts(&accounts)?;
        self.storage.save_active_account(Some(&account))?;
        self.storage.delete_pending_secret_cleanup(&account)?;
        self.accounts = accounts;
        self.active_account = Some(account);
        self.active_session = Some(session);
        Ok(())
    }

    fn set_active_account(&mut self, account: &AccountRef) -> Result<(), AuthError> {
        self.storage.save_active_account(Some(account))?;
        self.active_account = Some(account.clone());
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

    fn clear_active_if_account(&mut self, account: &AccountRef) -> Result<(), AuthError> {
        if self
            .active_session
            .as_ref()
            .is_some_and(|active| account_ref(active) == *account)
        {
            self.active_session = None;
        }
        if self.active_account.as_ref() == Some(account) {
            self.storage.save_active_account(None)?;
            self.active_account = None;
        }
        Ok(())
    }
}

fn account_ref(session: &Session) -> AccountRef {
    AccountRef {
        connection_id: session.connection_id.clone(),
        user_id: session.identity.user_id.clone(),
    }
}

fn is_auth_rejection(category: AuthErrorCategory) -> bool {
    matches!(
        category,
        AuthErrorCategory::SessionExpired | AuthErrorCategory::InvalidCredentials
    )
}

fn is_stored_access_corrupt(category: AuthErrorCategory) -> bool {
    is_auth_rejection(category)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};
    use std::sync::{Arc, Mutex};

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

    #[derive(Default)]
    struct FakeState {
        attempts: u8,
        failures: FakeFailures,
        sessions: HashMap<String, Session>,
        credentials: HashMap<AccountRef, CredentialValues>,
        begin_completed_user: Option<String>,
        restore_error: Option<AuthErrorCategory>,
        validate_error: Option<AuthErrorCategory>,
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
            Ok(BackendConnection {
                id: self.connection_id.clone(),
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
            let mut state = self.state.lock().expect("fake state");
            if let Some(user_id) = state.begin_completed_user.clone() {
                let session = self.make_session(&user_id);
                state
                    .sessions
                    .insert(session.session_ref.0.clone(), session.clone());
                return Ok(AuthStep::Completed { session });
            }
            state.attempts = state.attempts.wrapping_add(1);
            Ok(AuthStep::CredentialsRequired {
                attempt_id: AttemptId(format!("attempt-{}", state.attempts)),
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

        async fn forget_account(
            &mut self,
            account: &AccountRef,
        ) -> Result<SignOutOutcome, AuthError> {
            let mut state = self.state.lock().expect("fake state");
            if state.failures.forget_account {
                return Err(AuthError::new(AuthErrorCategory::Internal));
            }
            state
                .sessions
                .retain(|_, stored| account_ref(stored) != *account);
            state.credentials.remove(account);
            Ok(SignOutOutcome {
                remote: RemoteSignOut::NotSupported,
            })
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
    async fn selecting_signed_out_account_requires_sign_in_and_stored_access_restores_after_restart()
     {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
            AccountSelection::Active { session: restored }
        );
    }

    #[tokio::test]
    async fn selecting_account_without_stored_access_clears_leftover_provider_access() {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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

        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
            assert!(fake.sessions.contains_key(&maya.session_ref.0));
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
        let mut coordinator =
            AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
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

        let mut coordinator = AuthCoordinator::new(vec![greader_provider, local_provider], storage)
            .expect("coordinator");
        assert_eq!(
            coordinator
                .select_account(&local_account)
                .await
                .expect("select local"),
            AccountSelection::Active {
                session: local_session.clone()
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
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
                session: maya.clone()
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
                    session: maya.clone()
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
                    session: sam.clone()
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
    async fn validating_session_with_auth_rejection_clears_active_and_stored_access() {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
                session: session.clone()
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

            let mut reopened =
                coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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

            let mut reopened =
                coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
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
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        coordinator.restore_active_account().await;
        assert!(coordinator.snapshot().active_session.is_none());
        assert_eq!(storage.load_active_account().expect("cleared"), None);
    }
}
