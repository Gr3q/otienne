use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use otium_greader_runtime::{GReaderRuntime, GReaderUser, RuntimeError, SessionMaterial};
use otium_reader_core::{
    AccountRef, AttemptId, AuthError, AuthErrorCategory, AuthOption, AuthOptionKind, AuthProvider,
    AuthStep, BackendConnection, BackendConnectionDraft, ConnectionId, CredentialField,
    CredentialValues, OptionId, RedirectResult, RemoteSignOut, SecretStore, Session, SessionRef,
    SignOutOutcome, StorageError, UserIdentity,
};
use serde::{Deserialize, Serialize};

const BACKEND_KIND: &str = "greader";
const BACKEND_PROFILE: &str = "freshrss";
const USERNAME_FIELD: &str = "username";
const API_PASSWORD_FIELD: &str = "api_password";
const API_OPTION_ID: &str = "greader-api-password";
const CREDENTIALS_SECRET_KEY: &str = "credentials";
const SESSION_SECRET_KEY: &str = "session";

#[derive(Debug, Clone)]
struct ConnectionState {
    api_base: String,
}

#[derive(Debug, Clone)]
struct StoredSession {
    account: AccountRef,
    connection_id: ConnectionId,
    identity: UserIdentity,
    created: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct StoredCredentials {
    api_base: String,
    username: String,
    api_password: String,
}

#[derive(Serialize, Deserialize)]
struct StoredSessionRecord {
    account: AccountRef,
    session_ref: SessionRef,
    identity: UserIdentity,
    created: u64,
    material: StoredSessionMaterial,
}

#[derive(Serialize, Deserialize)]
struct StoredSessionMaterial {
    api_base: String,
    username: String,
    auth_token: String,
    post_token: Option<String>,
}

impl From<SessionMaterial> for StoredSessionMaterial {
    fn from(material: SessionMaterial) -> Self {
        Self {
            api_base: material.api_base,
            username: material.username,
            auth_token: material.auth_token,
            post_token: material.post_token,
        }
    }
}

impl From<StoredSessionMaterial> for SessionMaterial {
    fn from(material: StoredSessionMaterial) -> Self {
        Self {
            api_base: material.api_base,
            username: material.username,
            auth_token: material.auth_token,
            post_token: material.post_token,
        }
    }
}

enum AttemptState {
    Credentials {
        connection_id: ConnectionId,
        fields: Vec<CredentialField>,
    },
}

pub struct GreaderAuthProvider {
    runtime: GReaderRuntime,
    secrets: Arc<dyn SecretStore>,
    connections: HashMap<ConnectionId, ConnectionState>,
    attempts: HashMap<AttemptId, AttemptState>,
    sessions: HashMap<SessionRef, StoredSession>,
    sequence: u64,
    created: u64,
}

impl GreaderAuthProvider {
    #[must_use]
    pub fn new(runtime: GReaderRuntime, secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            runtime,
            secrets,
            connections: HashMap::new(),
            attempts: HashMap::new(),
            sessions: HashMap::new(),
            sequence: 0,
            created: now_nanos(),
        }
    }

    fn save_secret<T: Serialize>(
        &self,
        account: &AccountRef,
        key: &str,
        value: &T,
    ) -> Result<(), AuthError> {
        let bytes =
            serde_json::to_vec(value).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        self.secrets
            .write(account, key, &bytes)
            .map_err(AuthError::from)
    }

    fn load_credentials(
        &self,
        account: &AccountRef,
    ) -> Result<Option<StoredCredentials>, AuthError> {
        let bytes = match self.secrets.read(account, CREDENTIALS_SECRET_KEY) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(None),
            Err(StorageError::InvalidData) => {
                let _ = self.clear_account_secrets(account);
                return Ok(None);
            }
            Err(error) => return Err(map_secret_error(error)),
        };
        if let Ok(credentials) = serde_json::from_slice(&bytes) {
            Ok(Some(credentials))
        } else {
            let _ = self.secrets.delete(account, CREDENTIALS_SECRET_KEY);
            Ok(None)
        }
    }

    fn save_credentials(
        &self,
        account: &AccountRef,
        credentials: &StoredCredentials,
    ) -> Result<(), AuthError> {
        self.save_secret(account, CREDENTIALS_SECRET_KEY, credentials)
    }

    fn save_session_record(
        &self,
        account: &AccountRef,
        record: &StoredSessionRecord,
    ) -> Result<(), AuthError> {
        self.save_secret(account, SESSION_SECRET_KEY, record)
    }

    fn clear_account_secrets(&self, account: &AccountRef) -> Result<(), AuthError> {
        self.secrets.delete_all(account).map_err(AuthError::from)
    }

    async fn export_session_material(
        &self,
        session_ref: &SessionRef,
    ) -> Result<StoredSessionMaterial, AuthError> {
        self.runtime
            .export_session_material(&session_ref.0)
            .await
            .map(StoredSessionMaterial::from)
            .map_err(map_runtime_error)
    }

    fn save_account_access(
        &self,
        account: &AccountRef,
        credentials: &StoredCredentials,
        record: &StoredSessionRecord,
    ) -> Result<(), AuthError> {
        self.save_credentials(account, credentials)?;
        if let Err(error) = self.save_session_record(account, record) {
            let _ = self.clear_account_secrets(account);
            return Err(error);
        }
        Ok(())
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.sequence = self.sequence.wrapping_add(1);
        format!("{prefix}-{}-{}", self.created, self.sequence)
    }
}

#[async_trait]
impl AuthProvider for GreaderAuthProvider {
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
        let raw_address = draft
            .server_address
            .as_deref()
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Unreachable))?;
        let candidates = address_candidates(raw_address)?;
        let mut failure = RuntimeError::Unreachable;

        for candidate in candidates {
            match self.runtime.probe(&candidate.api_base).await {
                Ok(()) => {
                    let id = ConnectionId(format!("{BACKEND_KIND}:{}", candidate.api_base));
                    self.connections.insert(
                        id.clone(),
                        ConnectionState {
                            api_base: candidate.api_base,
                        },
                    );
                    return Ok(BackendConnection {
                        id,
                        display_address: candidate.display_address,
                        auth_options: vec![api_password_option()],
                    });
                }
                Err(RuntimeError::AccountUnavailable) => {
                    return Err(AuthError::new(AuthErrorCategory::AccountUnavailable));
                }
                Err(error) => {
                    if failure == RuntimeError::Unreachable {
                        failure = error;
                    }
                }
            }
        }

        Err(map_runtime_error(failure))
    }

    async fn begin_auth(
        &mut self,
        connection_id: &ConnectionId,
        option_id: &OptionId,
    ) -> Result<AuthStep, AuthError> {
        if !self.connections.contains_key(connection_id) || option_id.0 != API_OPTION_ID {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        }
        let fields = api_password_fields();
        let attempt_id = AttemptId(self.next_id("attempt"));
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
        let Some(connection) = self.connections.get(&connection_id).cloned() else {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        };
        let username = values
            .get(USERNAME_FIELD)
            .map(String::as_str)
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))?;
        let api_password = values
            .get(API_PASSWORD_FIELD)
            .map(String::as_str)
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))?;

        let auth_session = self
            .runtime
            .login(&connection.api_base, username, api_password)
            .await
            .map_err(map_runtime_error)?;
        let session_ref = SessionRef(auth_session.session_ref);
        let identity = identity_from_user(auth_session.user);
        let account = AccountRef {
            connection_id: connection_id.clone(),
            user_id: identity.user_id.clone(),
        };
        let stored = StoredCredentials {
            api_base: connection.api_base,
            username: username.to_string(),
            api_password: api_password.to_string(),
        };
        let created = now_nanos();
        let material = match self.export_session_material(&session_ref).await {
            Ok(material) => material,
            Err(error) => {
                self.runtime.clear_session(&session_ref.0).await;
                return Err(error);
            }
        };
        let record = StoredSessionRecord {
            account: account.clone(),
            session_ref: session_ref.clone(),
            identity: identity.clone(),
            created,
            material,
        };
        if let Err(error) = self.save_account_access(&account, &stored, &record) {
            self.runtime.clear_session(&session_ref.0).await;
            return Err(error);
        }
        self.sessions.insert(
            session_ref.clone(),
            StoredSession {
                account,
                connection_id: connection_id.clone(),
                identity: identity.clone(),
                created,
            },
        );
        Ok(AuthStep::Completed {
            session: Session {
                session_ref,
                connection_id,
                identity,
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
        if let Some((session_ref, stored)) = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == *account)
            .max_by_key(|(_, stored)| stored.created)
        {
            return Ok(Some(Session {
                session_ref: session_ref.clone(),
                connection_id: stored.connection_id.clone(),
                identity: stored.identity.clone(),
            }));
        }

        let Some(bytes) = self
            .secrets
            .read(account, SESSION_SECRET_KEY)
            .map_err(map_secret_error)?
        else {
            return Ok(None);
        };
        let Ok(record) = serde_json::from_slice::<StoredSessionRecord>(&bytes) else {
            let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
            return Ok(None);
        };
        if record.account != *account || record.identity.user_id != account.user_id {
            let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
            return Ok(None);
        }
        let StoredSessionRecord {
            session_ref,
            identity,
            created,
            material,
            ..
        } = record;
        if self
            .runtime
            .import_session(session_ref.0.clone(), SessionMaterial::from(material))
            .is_err()
        {
            let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
            return Ok(None);
        }
        let stored = StoredSession {
            account: account.clone(),
            connection_id: account.connection_id.clone(),
            identity: identity.clone(),
            created,
        };
        self.sessions.insert(session_ref.clone(), stored);
        Ok(Some(Session {
            session_ref,
            connection_id: account.connection_id.clone(),
            identity,
        }))
    }

    async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        let Some(stored) = self.sessions.get(&session.session_ref).cloned() else {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        };
        let account = stored.account.clone();

        match self.runtime.validate_session(&session.session_ref.0).await {
            Ok(user) => {
                let identity = identity_from_user(user);

                if let Some(saved) = self.sessions.get_mut(&session.session_ref) {
                    saved.identity = identity.clone();
                }

                Ok(Session {
                    session_ref: session.session_ref.clone(),
                    connection_id: session.connection_id.clone(),
                    identity,
                })
            }
            Err(RuntimeError::SessionExpired) => {
                let Some(credentials) = self.load_credentials(&account)? else {
                    self.sessions.remove(&session.session_ref);
                    self.runtime.clear_session(&session.session_ref.0).await;
                    self.clear_account_secrets(&account)?;
                    return Err(AuthError::new(AuthErrorCategory::SessionExpired));
                };

                match self
                    .runtime
                    .login(
                        &credentials.api_base,
                        &credentials.username,
                        &credentials.api_password,
                    )
                    .await
                {
                    Ok(auth_session) => {
                        let identity = identity_from_user(auth_session.user);
                        let session_ref = SessionRef(auth_session.session_ref);
                        let created = now_nanos();
                        let material = match self.export_session_material(&session_ref).await {
                            Ok(material) => material,
                            Err(error) => {
                                self.runtime.clear_session(&session_ref.0).await;
                                return Err(error);
                            }
                        };
                        let record = StoredSessionRecord {
                            account: account.clone(),
                            session_ref: session_ref.clone(),
                            identity: identity.clone(),
                            created,
                            material,
                        };
                        if let Err(error) = self.save_session_record(&account, &record) {
                            self.runtime.clear_session(&session_ref.0).await;
                            return Err(error);
                        }
                        self.sessions.remove(&session.session_ref);
                        self.runtime.clear_session(&session.session_ref.0).await;
                        self.sessions.insert(
                            session_ref.clone(),
                            StoredSession {
                                account,
                                connection_id: session.connection_id.clone(),
                                identity: identity.clone(),
                                created,
                            },
                        );
                        Ok(Session {
                            session_ref,
                            connection_id: session.connection_id.clone(),
                            identity,
                        })
                    }
                    Err(RuntimeError::InvalidCredentials | RuntimeError::SessionExpired) => {
                        self.sessions.remove(&session.session_ref);
                        self.runtime.clear_session(&session.session_ref.0).await;
                        self.clear_account_secrets(&account)?;
                        Err(AuthError::new(AuthErrorCategory::SessionExpired))
                    }
                    Err(error) => Err(map_runtime_error(error)),
                }
            }
            Err(error) => Err(map_runtime_error(error)),
        }
    }

    async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
        let account = self.sessions.get(&session.session_ref).map_or_else(
            || AccountRef {
                connection_id: session.connection_id.clone(),
                user_id: session.identity.user_id.clone(),
            },
            |stored| stored.account.clone(),
        );
        let clear_result = self.clear_account_secrets(&account);

        let session_refs: Vec<SessionRef> = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == account)
            .map(|(session_ref, _)| session_ref.clone())
            .collect();
        let cleared_current = session_refs.contains(&session.session_ref);

        for session_ref in session_refs {
            self.sessions.remove(&session_ref);
            self.runtime.clear_session(&session_ref.0).await;
        }

        if !cleared_current {
            self.runtime.clear_session(&session.session_ref.0).await;
        }

        clear_result?;
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    async fn forget_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        let clear_result = self.clear_account_secrets(account);

        let session_refs: Vec<SessionRef> = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == *account)
            .map(|(session_ref, _)| session_ref.clone())
            .collect();

        for session_ref in session_refs {
            self.sessions.remove(&session_ref);
            self.runtime.clear_session(&session_ref.0).await;
        }

        clear_result?;
        Ok(SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        })
    }

    fn supports_persistent_secret_storage(&self) -> bool {
        self.secrets.supports_persistent_storage()
    }

    fn has_persistent_secret_storage(&self) -> bool {
        self.secrets.persists_writes()
    }

    async fn clear_pending_secret_cleanup(
        &mut self,
        account: &AccountRef,
    ) -> Result<(), AuthError> {
        self.secrets
            .delete_persisted_all(account)
            .map_err(AuthError::from)
    }
}

fn map_secret_error(error: StorageError) -> AuthError {
    match error {
        StorageError::InvalidData => AuthError::new(AuthErrorCategory::SessionExpired),
        _ => AuthError::new(AuthErrorCategory::Internal),
    }
}

fn identity_from_user(user: GReaderUser) -> UserIdentity {
    UserIdentity {
        user_id: user.user_id.clone(),
        display_name: Some(user.user_name),
        username: Some(user.user_id),
        avatar: None,
    }
}

fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AddressCandidate {
    display_address: String,
    api_base: String,
}

fn address_candidates(raw: &str) -> Result<Vec<AddressCandidate>, AuthError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }

    if let Some((scheme, _)) = trimmed.split_once("://") {
        if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
            return Err(AuthError::new(AuthErrorCategory::Unreachable));
        }

        return Ok(vec![normalize_address(trimmed)?]);
    }

    Ok(vec![normalize_address(&format!("https://{trimmed}"))?])
}

fn normalize_address(raw: &str) -> Result<AddressCandidate, AuthError> {
    let url =
        reqwest::Url::parse(raw).map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }

    let mut display_address = url.to_string();
    while display_address.ends_with('/') {
        display_address.pop();
    }
    let path = url.path().trim_end_matches('/');
    let path_lower = path.to_ascii_lowercase();
    let is_endpoint = std::path::Path::new(&path_lower)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("php"));
    let api_base = if is_endpoint {
        display_address.clone()
    } else if path_lower.ends_with("/i") {
        let root = &display_address[..display_address.len() - 2];
        format!("{root}/api/greader.php")
    } else {
        format!("{display_address}/api/greader.php")
    };

    Ok(AddressCandidate {
        display_address,
        api_base,
    })
}

fn map_runtime_error(error: RuntimeError) -> AuthError {
    let category = match error {
        RuntimeError::Unreachable => AuthErrorCategory::Unreachable,
        RuntimeError::NetworkFailure => AuthErrorCategory::NetworkFailure,
        RuntimeError::InvalidCredentials => AuthErrorCategory::InvalidCredentials,
        RuntimeError::AccountUnavailable => AuthErrorCategory::AccountUnavailable,
        RuntimeError::Unauthorized => AuthErrorCategory::Unauthorized,
        RuntimeError::SessionExpired => AuthErrorCategory::SessionExpired,
        RuntimeError::Unsupported => AuthErrorCategory::Unsupported,
        RuntimeError::Internal => AuthErrorCategory::Internal,
    };
    AuthError::new(category)
}

fn api_password_fields() -> Vec<CredentialField> {
    vec![
        CredentialField {
            id: USERNAME_FIELD.to_string(),
            label: "Username".to_string(),
            help: None,
            secret: false,
        },
        CredentialField {
            id: API_PASSWORD_FIELD.to_string(),
            label: "API password".to_string(),
            help: Some("Enable API access in your reader and use its API password.".to_string()),
            secret: true,
        },
    ]
}

fn api_password_option() -> AuthOption {
    AuthOption {
        id: OptionId(API_OPTION_ID.to_string()),
        kind: AuthOptionKind::Credentials,
        label: "Sign in with API password".to_string(),
        help: Some("Use your reader's username and API password.".to_string()),
        credential_fields: api_password_fields(),
    }
}

#[cfg(test)]
mod tests;
