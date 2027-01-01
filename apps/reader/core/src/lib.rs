mod auth_coordinator;
pub mod backend;
pub mod storage;
mod text;

use std::collections::BTreeMap;
use std::fmt;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub use auth_coordinator::{ActiveBackendContext, AuthCoordinator};
pub use backend::{
    ArticlePage, ArticleState, ArticleSummary, BackendCoordinator, BackendError,
    BackendErrorCategory, BackendScope, FeedBackend, FeedQuery, FeedSnapshot, FeedView,
    ReadingState, RefreshFailure, RefreshOutcome, Source, SourceFetchState, list_feed_page,
};
pub use storage::{
    AppStorage, KeyringSecretStore, PendingSecretCleanup, PlatformStoreAvailability, SecretStore,
    SessionSecretStore, SqliteAppStorage, StorageError, UserPreferences, secret_store_or_session,
    secret_store_or_session_with, secret_store_or_session_with_modifiers,
    secret_store_with_platform,
};
pub use text::{EXCERPT_CHARS, html_to_plain_text, plain_excerpt, plain_text};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConnectionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OptionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AttemptId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionRef(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionDraft {
    pub service_id: String,
    pub server_address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendConnectionDraft {
    pub profile: String,
    pub server_address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendConnection {
    pub id: ConnectionId,
    pub display_address: String,
    pub auth_options: Vec<AuthOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub id: ConnectionId,
    pub service_id: String,
    pub backend_kind: String,
    pub display_address: String,
    pub auth_options: Vec<AuthOption>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceDefinition {
    pub id: &'static str,
    pub backend_kind: &'static str,
    pub backend_profile: &'static str,
}

const SERVICES: [ServiceDefinition; 3] = [
    ServiceDefinition {
        id: "freshrss-greader",
        backend_kind: "greader",
        backend_profile: "freshrss",
    },
    ServiceDefinition {
        id: "freshrss-extension",
        backend_kind: "freshrss",
        backend_profile: "freshrss",
    },
    ServiceDefinition {
        id: "local",
        backend_kind: "local",
        backend_profile: "local",
    },
];

#[must_use]
pub fn service_definition(service_id: &str) -> Option<ServiceDefinition> {
    SERVICES
        .into_iter()
        .find(|service| service.id == service_id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthOptionKind {
    Redirect,
    Credentials,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthOption {
    pub id: OptionId,
    pub kind: AuthOptionKind,
    pub label: String,
    pub help: Option<String>,
    pub credential_fields: Vec<CredentialField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialField {
    pub id: String,
    pub label: String,
    pub help: Option<String>,
    pub secret: bool,
}

pub type CredentialValues = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedirectHandoff {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "result",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RedirectResult {
    Callback { url: String },
    Cancelled,
    Failed { category: AuthErrorCategory },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "step",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AuthStep {
    CredentialsRequired {
        attempt_id: AttemptId,
        fields: Vec<CredentialField>,
    },
    ChallengeRequired {
        attempt_id: AttemptId,
        fields: Vec<CredentialField>,
        help: Option<String>,
    },
    RedirectRequired {
        attempt_id: AttemptId,
        handoff: RedirectHandoff,
    },
    Completed {
        session: Session,
    },
    Cancelled {
        attempt_id: AttemptId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserIdentity {
    #[serde(alias = "user_id")]
    pub user_id: String,
    #[serde(alias = "display_name")]
    pub display_name: Option<String>,
    pub username: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountRef {
    #[serde(alias = "connection_id")]
    pub connection_id: ConnectionId,
    #[serde(alias = "user_id")]
    pub user_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    #[serde(alias = "session_ref")]
    pub session_ref: SessionRef,
    #[serde(alias = "connection_id")]
    pub connection_id: ConnectionId,
    pub identity: UserIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedAccount {
    pub account: AccountRef,
    pub service_id: String,
    pub backend_kind: String,
    pub display_address: String,
    pub identity: UserIdentity,
    pub has_stored_access: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSnapshot {
    pub accounts: Vec<SavedAccount>,
    pub active_session: Option<Session>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ValidationStatus {
    Validated,
    Deferred,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "result",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AccountSelection {
    Active {
        session: Session,
        validation: ValidationStatus,
    },
    SignInRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthErrorCategory {
    Unreachable,
    NetworkFailure,
    InvalidCredentials,
    Cancelled,
    Denied,
    AccountUnavailable,
    Unauthorized,
    MfaTimeout,
    AuthOptionsChanged,
    Unsupported,
    MissingServiceExtension,
    MissingAuthExtension,
    SessionExpired,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthError {
    pub category: AuthErrorCategory,
}

impl AuthError {
    #[must_use]
    pub fn new(category: AuthErrorCategory) -> Self {
        Self { category }
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}", self.category)
    }
}

impl std::error::Error for AuthError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RemoteSignOut {
    Ended,
    NotSupported,
    Failed { category: AuthErrorCategory },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignOutOutcome {
    pub remote: RemoteSignOut,
}

#[cfg(test)]
mod tests;

#[async_trait]
pub trait AuthProvider: Send {
    /// The actual backend implementation served by this provider.
    fn backend_kind(&self) -> &'static str;

    /// Describes a backend target and its available sign-in options.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the target is invalid, unreachable, or unsupported.
    async fn describe_connection(
        &mut self,
        draft: BackendConnectionDraft,
    ) -> Result<BackendConnection, AuthError>;

    /// Starts the selected sign-in option.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the option is no longer available or unavailable.
    async fn begin_auth(
        &mut self,
        connection_id: &ConnectionId,
        option_id: &OptionId,
    ) -> Result<AuthStep, AuthError>;

    /// Submits values for the current credential or challenge fields.
    ///
    /// # Errors
    ///
    /// Returns a structured category when credentials are rejected or the attempt is invalid.
    async fn submit_credentials(
        &mut self,
        attempt_id: &AttemptId,
        values: &CredentialValues,
    ) -> Result<AuthStep, AuthError>;

    /// Delivers the platform outcome of a redirect handoff.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the handoff fails or the attempt is invalid.
    async fn submit_redirect_result(
        &mut self,
        attempt_id: &AttemptId,
        result: RedirectResult,
    ) -> Result<AuthStep, AuthError>;

    /// Cancels a pending attempt and clears its temporary secrets.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the attempt is unknown or already finished.
    async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError>;

    /// Restores a pending redirect attempt that was persisted before an app restart.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the stored attempt cannot be read.
    async fn restore_redirect_attempt(
        &mut self,
        _attempt_id: &AttemptId,
    ) -> Result<Option<AuthStep>, AuthError> {
        Ok(None)
    }

    /// Restores a locally stored session for a saved account without network access.
    ///
    /// # Errors
    ///
    /// Returns a structured category when local session state cannot be read.
    async fn restore_session(&mut self, account: &AccountRef)
    -> Result<Option<Session>, AuthError>;

    /// Validates a session and silently refreshes its material where possible.
    ///
    /// # Errors
    ///
    /// Returns `SessionExpired` when the backend rejects the session and saved access cannot renew it, or another category on failure.
    async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError>;

    /// Clears local credentials and session material for an account and ends the remote session where supported.
    ///
    /// # Errors
    ///
    /// Returns a structured category when local provider storage cannot be cleared.
    async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError>;

    /// Clears provider-held credentials and session material for an account, including when inactive.
    ///
    /// # Errors
    ///
    /// Returns a structured category when local provider storage cannot be cleared.
    async fn forget_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError>;

    /// Removes provider-held account state for a saved account being removed from the device.
    ///
    /// # Errors
    ///
    /// Returns a structured category when provider storage cannot be cleared.
    async fn remove_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        self.forget_account(account).await
    }

    /// Returns whether the provider can persist access across restarts, including provider-owned non-secret sessions, even if its storage is temporarily unavailable.
    fn supports_persistent_access(&self) -> bool {
        false
    }

    /// Returns whether saved access is currently written to persistent storage.
    fn has_persistent_access(&self) -> bool {
        false
    }

    /// Clears stale persistent provider secrets without disturbing current-session secrets.
    ///
    /// # Errors
    ///
    /// Returns a structured category when the persistent secret store cannot be cleared.
    async fn clear_pending_secret_cleanup(&mut self, account: &AccountRef)
    -> Result<(), AuthError>;
}
