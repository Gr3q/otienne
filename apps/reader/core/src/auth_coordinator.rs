use std::collections::HashMap;
use std::sync::Arc;

use crate::{
    AccountRef, AccountSelection, AppStorage, AttemptId, AuthError, AuthErrorCategory,
    AuthProvider, AuthSnapshot, AuthStep, BackendConnectionDraft, Connection, ConnectionDraft,
    ConnectionId, CredentialValues, OptionId, PendingSecretCleanup, RedirectResult, RemoteSignOut,
    SavedAccount, Session, SignOutOutcome, UserPreferences, ValidationStatus, service_definition,
};

#[derive(Debug, Clone)]
struct ConnectionInfo {
    service_id: String,
    backend_kind: String,
    display_address: String,
    auth_options: Vec<crate::AuthOption>,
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

#[derive(Debug, Clone)]
pub struct ActiveBackendContext {
    pub backend_kind: String,
    pub account: AccountRef,
    pub session: Session,
}

impl AuthCoordinator {
    /// Returns the active account, backend kind, and session for reader data calls.
    ///
    /// # Errors
    ///
    /// Returns `unauthorized` when no account is signed in or its backend metadata is missing.
    pub fn active_backend_context(&self) -> Result<ActiveBackendContext, AuthError> {
        let session = self
            .active_session
            .clone()
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Unauthorized))?;
        let account = account_ref(&session);
        let backend_kind = self.account_backend_kind(&account)?;
        Ok(ActiveBackendContext {
            backend_kind,
            account,
            session,
        })
    }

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
            let account_removed = !self
                .accounts
                .iter()
                .any(|saved| saved.account == cleanup.account);
            let cleared = match self.providers.get_mut(&cleanup.backend_kind) {
                Some(provider) if account_removed => {
                    provider.remove_account(&cleanup.account).await.is_ok()
                }
                Some(provider) => provider
                    .clear_pending_secret_cleanup(&cleanup.account)
                    .await
                    .is_ok(),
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
        if self
            .mark_unsupported_stored_access_sign_in_required()
            .is_err()
        {
            return;
        }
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
            Ok(Some(session)) if session_matches_account(&session, &account) => {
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

    fn mark_unsupported_stored_access_sign_in_required(&mut self) -> Result<(), AuthError> {
        let mut accounts = self.accounts.clone();
        let mut changed = false;
        for saved in &mut accounts {
            let unsupported = self
                .providers
                .get(&saved.backend_kind)
                .is_some_and(|provider| !provider.supports_persistent_access());
            if unsupported && saved.has_stored_access {
                saved.has_stored_access = false;
                changed = true;
            }
        }
        if changed {
            self.storage.save_accounts(&accounts)?;
            self.accounts = accounts;
        }
        Ok(())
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
                auth_options: connection.auth_options.clone(),
            },
        );
        Ok(connection)
    }

    /// Returns a previously described connection for pending redirect persistence.
    #[must_use]
    pub fn connection(&self, connection_id: &ConnectionId) -> Option<Connection> {
        let info = self.connections.get(connection_id)?;
        Some(Connection {
            id: connection_id.clone(),
            service_id: info.service_id.clone(),
            backend_kind: info.backend_kind.clone(),
            display_address: info.display_address.clone(),
            auth_options: info.auth_options.clone(),
        })
    }

    /// Restores a persisted redirect attempt after an app restart.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the provider cannot read the stored attempt.
    pub async fn restore_redirect_attempt(
        &mut self,
        attempt_id: &AttemptId,
        connection: &Connection,
    ) -> Result<Option<AuthStep>, AuthError> {
        let backend_kind = connection.backend_kind.clone();
        let Some(provider) = self.providers.get_mut(&backend_kind) else {
            return Ok(None);
        };
        let Some(step) = provider.restore_redirect_attempt(attempt_id).await? else {
            return Ok(None);
        };
        if !matches!(
            &step,
            AuthStep::RedirectRequired { attempt_id: step_attempt_id, .. }
                if step_attempt_id == attempt_id
        ) {
            return Ok(None);
        }
        self.connections.insert(
            connection.id.clone(),
            ConnectionInfo {
                service_id: connection.service_id.clone(),
                backend_kind,
                display_address: connection.display_address.clone(),
                auth_options: connection.auth_options.clone(),
            },
        );
        self.attempts
            .insert(attempt_id.clone(), connection.backend_kind.clone());
        Ok(Some(step))
    }

    /// Discards a persisted redirect attempt, including provider-pending secrets.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the provider cannot clear the pending attempt.
    pub async fn discard_pending_redirect(
        &mut self,
        attempt_id: &AttemptId,
        connection: &Connection,
    ) -> Result<(), AuthError> {
        self.attempts.remove(attempt_id);
        let Some(provider) = self.providers.get_mut(&connection.backend_kind) else {
            return Ok(());
        };
        provider.cancel_auth(attempt_id).await?;
        Ok(())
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
            Ok(Some(session)) if session_matches_account(&session, account) => session,
            Ok(Some(_) | None) => {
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
                if !session_matches_account(&validated, account) {
                    return Err(AuthError::new(AuthErrorCategory::Internal));
                }

                self.update_account(&validated, true)?;
                self.set_active_account(account)?;
                self.active_session = Some(validated.clone());
                Ok(AccountSelection::Active {
                    session: validated,
                    validation: ValidationStatus::Validated,
                })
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
                Ok(AccountSelection::Active {
                    session,
                    validation: ValidationStatus::Deferred,
                })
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

    /// Removes a saved account and its provider-held account state, credentials, and sessions.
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
            .remove_account(account)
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
        let backend_kind = info.backend_kind.clone();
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
        let persists_secrets = self
            .providers
            .get(&backend_kind)
            .is_some_and(|provider| provider.has_persistent_access());
        if persists_secrets {
            self.storage.delete_pending_secret_cleanup(&account)?;
        }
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

fn session_matches_account(session: &Session, account: &AccountRef) -> bool {
    session.connection_id == account.connection_id && session.identity.user_id == account.user_id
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
mod tests;
