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
use serde::de::DeserializeOwned;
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

    fn load_secret<T: DeserializeOwned>(
        &self,
        account: &AccountRef,
        key: &str,
    ) -> Result<Option<T>, AuthError> {
        let Some(bytes) = self.secrets.read(account, key).map_err(map_secret_error)? else {
            return Ok(None);
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))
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
        self.load_secret(account, CREDENTIALS_SECRET_KEY)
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
mod tests {
    use super::*;
    use otium_reader_core::{
        AccountSelection, AppStorage, AuthCoordinator, ConnectionDraft, KeyringSecretStore,
        SecretStore, SessionSecretStore, SqliteAppStorage, StorageError,
        secret_store_or_session_with,
    };
    use std::collections::{BTreeMap, HashSet};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;

    struct FakeState {
        tokens: Mutex<HashSet<String>>,
        sequence: AtomicU64,
        login_attempts: AtomicU64,
        fail_logins: AtomicBool,
        fail_validation: AtomicBool,
    }

    struct FakeGreader {
        base_url: String,
        state: Arc<FakeState>,
    }

    impl FakeGreader {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake GReader");
            let address = listener.local_addr().expect("fake GReader address");
            let state = Arc::new(FakeState {
                tokens: Mutex::new(HashSet::new()),
                sequence: AtomicU64::new(0),
                login_attempts: AtomicU64::new(0),
                fail_logins: AtomicBool::new(false),
                fail_validation: AtomicBool::new(false),
            });
            let worker_state = Arc::clone(&state);
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    handle_connection(stream, &worker_state);
                }
            });
            Self {
                base_url: format!("http://{address}"),
                state,
            }
        }

        fn expire(&self) {
            self.state.tokens.lock().expect("tokens").clear();
        }

        fn set_login_failure(&self, failed: bool) {
            self.state.fail_logins.store(failed, Ordering::SeqCst);
        }

        fn set_validation_failure(&self, failed: bool) {
            self.state.fail_validation.store(failed, Ordering::SeqCst);
        }

        fn login_count(&self) -> u64 {
            self.state.login_attempts.load(Ordering::SeqCst)
        }
    }

    fn issue_token(state: &FakeState) -> String {
        let token = format!("token-{}", state.sequence.fetch_add(1, Ordering::SeqCst));
        state.tokens.lock().expect("tokens").insert(token.clone());
        token
    }

    fn authorization_valid(state: &FakeState, headers: &HashMap<String, String>) -> bool {
        let Some(header) = headers.get("authorization") else {
            return false;
        };
        let Some(token) = header.strip_prefix("GoogleLogin auth=alice/") else {
            return false;
        };
        state
            .tokens
            .lock()
            .is_ok_and(|tokens| tokens.contains(token))
    }

    fn handle_connection(mut stream: std::net::TcpStream, state: &FakeState) {
        let mut buffer = [0_u8; 8192];
        let Ok(read) = stream.read(&mut buffer) else {
            return;
        };
        let request = String::from_utf8_lossy(&buffer[..read]);
        let mut lines = request.lines();
        let request_line = lines.next().unwrap_or_default();
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or_default();
        let raw_path = parts.next().unwrap_or_default();
        let path = raw_path.split('?').next().unwrap_or(raw_path);
        let mut headers = HashMap::new();
        for line in lines {
            if let Some((name, value)) = line.split_once(':') {
                headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
            }
        }
        let body = request
            .split("\r\n\r\n")
            .nth(1)
            .unwrap_or_default()
            .trim()
            .to_string();
        let response = match (method, path) {
            ("GET", "/api/greader.php") => ("200 OK", "text/plain", "OK".to_string()),
            ("POST", "/api/greader.php/accounts/ClientLogin") => {
                if state.fail_logins.load(Ordering::SeqCst) {
                    (
                        "503 Service Unavailable",
                        "text/plain",
                        "Unavailable".to_string(),
                    )
                } else {
                    let values = parse_form(&body);
                    if values.get("Email").map(String::as_str) == Some("alice")
                        && values.get("Passwd").map(String::as_str) == Some("secret")
                    {
                        state.login_attempts.fetch_add(1, Ordering::SeqCst);
                        let token = issue_token(state);
                        (
                            "200 OK",
                            "text/plain",
                            format!("SID=alice/{token}\nLSID=null\nAuth=alice/{token}\n"),
                        )
                    } else {
                        (
                            "401 Unauthorized",
                            "text/plain",
                            "Unauthorized!".to_string(),
                        )
                    }
                }
            }
            ("GET", "/api/greader.php/reader/api/0/token") => {
                if authorization_valid(state, &headers) {
                    ("200 OK", "text/plain", "post-token\n".to_string())
                } else {
                    (
                        "401 Unauthorized",
                        "text/plain",
                        "Unauthorized!".to_string(),
                    )
                }
            }
            ("GET", "/api/greader.php/reader/api/0/user-info") => {
                if state.fail_validation.load(Ordering::SeqCst) {
                    (
                        "503 Service Unavailable",
                        "text/plain",
                        "Unavailable".to_string(),
                    )
                } else if authorization_valid(state, &headers) {
                    (
                        "200 OK",
                        "application/json",
                        "{\"userId\":\"alice\",\"userName\":\"Alice\",\"userEmail\":\"alice@example.net\"}"
                            .to_string(),
                    )
                } else {
                    (
                        "401 Unauthorized",
                        "text/plain",
                        "Unauthorized!".to_string(),
                    )
                }
            }
            _ => (
                "401 Unauthorized",
                "text/plain",
                "Unauthorized!".to_string(),
            ),
        };
        let reply = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.0,
            response.1,
            response.2.len(),
            response.2
        );
        let _ = stream.write_all(reply.as_bytes());
    }

    fn parse_form(body: &str) -> HashMap<String, String> {
        body.split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    fn draft(model: &FakeGreader) -> BackendConnectionDraft {
        BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some(model.base_url.clone()),
        }
    }

    fn provider_with_secrets(secrets: Arc<dyn SecretStore>) -> GreaderAuthProvider {
        GreaderAuthProvider::new(GReaderRuntime::new().expect("runtime"), secrets)
    }

    fn provider() -> GreaderAuthProvider {
        provider_with_secrets(Arc::new(SessionSecretStore::new()))
    }

    fn boxed_provider(secrets: Arc<dyn SecretStore>) -> Box<dyn AuthProvider> {
        Box::new(provider_with_secrets(secrets))
    }

    fn persistent_secrets() -> Arc<dyn SecretStore> {
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let store: Arc<keyring_core::CredentialStore> = raw;
        Arc::new(KeyringSecretStore::open(store).expect("open keyring secrets"))
    }

    fn credential_values(username: &str, password: &str) -> CredentialValues {
        BTreeMap::from([
            (USERNAME_FIELD.to_string(), username.to_string()),
            (API_PASSWORD_FIELD.to_string(), password.to_string()),
        ])
    }

    fn account_ref(session: &Session) -> AccountRef {
        AccountRef {
            connection_id: session.connection_id.clone(),
            user_id: session.identity.user_id.clone(),
        }
    }

    async fn sign_in(provider: &mut GreaderAuthProvider, model: &FakeGreader) -> Session {
        let connection = provider
            .describe_connection(draft(model))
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
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .await
            .expect("submit")
        else {
            panic!("expected completed");
        };
        session
    }

    #[tokio::test]
    async fn credentials_are_owned_by_the_injected_secret_store() {
        let model = FakeGreader::start();
        let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
        let mut provider = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut provider, &model).await;
        let account = account_ref(&session);
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("secret read")
                .is_some()
        );

        provider.sign_out(&session).await.expect("sign out");

        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("secret read")
                .is_none()
        );
    }

    #[tokio::test]
    async fn credentials_sign_in_restore_validate_and_sign_out() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let connection = provider
            .describe_connection(draft(&model))
            .await
            .expect("describe");
        assert_eq!(provider.backend_kind(), BACKEND_KIND);
        assert_eq!(connection.auth_options.len(), 1);
        assert_eq!(connection.auth_options[0].kind, AuthOptionKind::Credentials);
        assert!(
            connection.auth_options[0].credential_fields[1]
                .help
                .as_deref()
                .is_some_and(|help| help.contains("API password"))
        );
        let session = sign_in(&mut provider, &model).await;
        assert_eq!(session.identity.user_id, "alice");
        let account = account_ref(&session);

        let restored = provider
            .restore_session(&account)
            .await
            .expect("restore")
            .expect("stored session");
        assert_eq!(restored.session_ref, session.session_ref);
        let validated = provider
            .validate_session(&restored)
            .await
            .expect("validate");
        assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));

        let outcome = provider.sign_out(&validated).await.expect("sign out");
        assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
        assert!(
            provider
                .restore_session(&account)
                .await
                .expect("restore")
                .is_none()
        );
        let error = provider
            .validate_session(&validated)
            .await
            .expect_err("expired");
        assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    }

    #[tokio::test]
    async fn invalid_credentials_are_rejected_without_session_and_retry_works() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let connection = provider
            .describe_connection(draft(&model))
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
        let error = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "wrong"))
            .await
            .expect_err("invalid");
        assert_eq!(error.category, AuthErrorCategory::InvalidCredentials);
        let account = AccountRef {
            connection_id: connection.id.clone(),
            user_id: "alice".to_string(),
        };
        assert!(
            provider
                .restore_session(&account)
                .await
                .expect("restore")
                .is_none()
        );

        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .await
            .expect("begin retry")
        else {
            panic!("expected credentials required");
        };
        assert!(matches!(
            provider
                .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
                .await,
            Ok(AuthStep::Completed { .. })
        ));
    }

    #[tokio::test]
    async fn expired_session_silently_reauthenticates_with_saved_credentials() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let session = sign_in(&mut provider, &model).await;
        model.expire();

        let renewed = provider
            .validate_session(&session)
            .await
            .expect("silent renewal");
        assert_eq!(renewed.identity.user_id, "alice");
        assert_ne!(renewed.session_ref, session.session_ref);
        assert_eq!(
            provider
                .restore_session(&account_ref(&renewed))
                .await
                .expect("restore")
                .expect("renewed session")
                .session_ref,
            renewed.session_ref
        );
    }

    #[tokio::test]
    async fn transient_failure_during_silent_renewal_keeps_session_retryable() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let session = sign_in(&mut provider, &model).await;
        model.expire();
        model.set_login_failure(true);

        let error = provider
            .validate_session(&session)
            .await
            .expect_err("transient failure");
        assert_eq!(error.category, AuthErrorCategory::AccountUnavailable);
        assert!(
            provider
                .restore_session(&account_ref(&session))
                .await
                .expect("restore")
                .is_some()
        );

        model.set_login_failure(false);
        let renewed = provider
            .validate_session(&session)
            .await
            .expect("retry renewal");
        assert_eq!(renewed.identity.user_id, "alice");
        assert_ne!(renewed.session_ref, session.session_ref);
    }

    #[tokio::test]
    async fn expired_session_without_saved_credentials_returns_session_expired() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let session = sign_in(&mut provider, &model).await;
        provider.sign_out(&session).await.expect("sign out");
        model.expire();

        let error = provider
            .validate_session(&session)
            .await
            .expect_err("expired");
        assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    }

    #[tokio::test]
    async fn forget_account_clears_stored_session_and_credentials() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let session = sign_in(&mut provider, &model).await;
        let account = account_ref(&session);

        let outcome = provider.forget_account(&account).await.expect("forget");
        assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
        assert!(
            provider
                .restore_session(&account)
                .await
                .expect("restore")
                .is_none()
        );
    }

    #[tokio::test]
    async fn cancel_is_idempotent_and_ends_attempt() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let connection = provider
            .describe_connection(draft(&model))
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
        assert_eq!(
            provider.cancel_auth(&attempt_id).await.expect("cancel"),
            AuthStep::Cancelled {
                attempt_id: attempt_id.clone()
            }
        );
        let error = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .await
            .expect_err("cancelled attempt");
        assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
    }

    #[tokio::test]
    async fn unsupported_backend_profile_is_rejected() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let error = provider
            .describe_connection(BackendConnectionDraft {
                profile: "other".to_string(),
                server_address: Some(model.base_url.clone()),
            })
            .await
            .expect_err("unsupported profile");
        assert_eq!(error.category, AuthErrorCategory::Unsupported);
    }

    #[tokio::test]
    async fn stale_option_is_reported() {
        let model = FakeGreader::start();
        let mut provider = provider();
        let connection = provider
            .describe_connection(draft(&model))
            .await
            .expect("describe");
        let stale = OptionId("missing".to_string());
        let error = provider
            .begin_auth(&connection.id, &stale)
            .await
            .expect_err("stale");
        assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
    }

    fn candidate(display_address: &str, api_base: &str) -> AddressCandidate {
        AddressCandidate {
            display_address: display_address.to_string(),
            api_base: api_base.to_string(),
        }
    }

    #[test]
    fn server_addresses_map_to_the_greader_api_endpoint() {
        assert_eq!(
            address_candidates("https://reader.example/").expect("root"),
            vec![candidate(
                "https://reader.example",
                "https://reader.example/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("https://reader.example/i/").expect("FreshRSS web address"),
            vec![candidate(
                "https://reader.example/i",
                "https://reader.example/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("https://example.org/freshrss/i").expect("FreshRSS subdirectory"),
            vec![candidate(
                "https://example.org/freshrss/i",
                "https://example.org/freshrss/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("https://reader.example/api/greader.php")
                .expect("explicit endpoint"),
            vec![candidate(
                "https://reader.example/api/greader.php",
                "https://reader.example/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("http://reader.example/i").expect("explicit HTTP"),
            vec![candidate(
                "http://reader.example/i",
                "http://reader.example/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("reader.example/freshrss/i").expect("scheme optional"),
            vec![candidate(
                "https://reader.example/freshrss/i",
                "https://reader.example/freshrss/api/greader.php"
            )]
        );
        assert_eq!(
            address_candidates("reader.example/reader?x=1")
                .expect_err("query rejected")
                .category,
            AuthErrorCategory::Unreachable
        );
        assert_eq!(
            address_candidates("ftp://reader.example")
                .expect_err("unsupported scheme")
                .category,
            AuthErrorCategory::Unreachable
        );
    }

    #[tokio::test]
    async fn schemeless_address_requires_explicit_http() {
        let model = FakeGreader::start();
        let address = model
            .base_url
            .strip_prefix("http://")
            .expect("HTTP fake base");
        let mut provider = provider();
        let error = provider
            .describe_connection(BackendConnectionDraft {
                profile: BACKEND_PROFILE.to_string(),
                server_address: Some(address.to_string()),
            })
            .await
            .expect_err("scheme-less address uses HTTPS");
        assert_eq!(error.category, AuthErrorCategory::Unreachable);

        let connection = provider
            .describe_connection(BackendConnectionDraft {
                profile: BACKEND_PROFILE.to_string(),
                server_address: Some(model.base_url.clone()),
            })
            .await
            .expect("explicit HTTP");
        assert_eq!(connection.display_address, model.base_url);
        assert_eq!(
            connection.id.0,
            format!("{BACKEND_KIND}:{}/api/greader.php", model.base_url)
        );

        let option_id = connection.auth_options[0].id.clone();
        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .await
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        assert!(matches!(
            provider
                .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
                .await,
            Ok(AuthStep::Completed { .. })
        ));
    }

    #[tokio::test]
    async fn stored_session_restores_and_validates_across_restart_without_login() {
        let model = FakeGreader::start();
        let secrets = persistent_secrets();
        let mut first = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        assert_eq!(model.login_count(), 1);
        drop(first);

        let mut second = provider_with_secrets(Arc::clone(&secrets));
        let restored = second
            .restore_session(&account)
            .await
            .expect("restore")
            .expect("stored session");
        assert_eq!(restored.session_ref, session.session_ref);
        assert_eq!(restored.identity, session.identity);
        assert_eq!(model.login_count(), 1);
        let validated = second
            .validate_session(&restored)
            .await
            .expect("validate restored");
        assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));
        assert_eq!(model.login_count(), 1);
    }

    #[tokio::test]
    async fn silent_renewal_persists_replacement_session_across_restart() {
        let model = FakeGreader::start();
        let secrets = persistent_secrets();
        let mut first = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        model.expire();

        let renewed = first
            .validate_session(&session)
            .await
            .expect("silent renewal");
        assert_ne!(renewed.session_ref, session.session_ref);
        assert_eq!(model.login_count(), 2);
        drop(first);

        let mut second = provider_with_secrets(Arc::clone(&secrets));
        let restored = second
            .restore_session(&account)
            .await
            .expect("restore")
            .expect("renewed stored session");
        assert_eq!(restored.session_ref, renewed.session_ref);
        let validated = second
            .validate_session(&restored)
            .await
            .expect("validate renewed");
        assert_eq!(validated.identity.user_id, "alice");
        assert_eq!(model.login_count(), 2);
    }

    #[tokio::test]
    async fn stored_session_material_never_contains_the_api_password() {
        let model = FakeGreader::start();
        let secrets = persistent_secrets();
        let mut provider = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut provider, &model).await;
        let account = account_ref(&session);

        let session_bytes = secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("read session secret")
            .expect("stored session secret");
        let session_text = String::from_utf8(session_bytes).expect("session json");
        assert!(!session_text.contains("api_password"));
        assert!(!session_text.contains("secret"));
        assert!(session_text.contains("auth_token"));
    }

    #[tokio::test]
    async fn sign_out_and_forget_remove_credentials_and_session_secrets() {
        let model = FakeGreader::start();
        let secrets = persistent_secrets();
        let mut first = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("credentials")
                .is_some()
        );
        assert!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("session")
                .is_some()
        );

        first.sign_out(&session).await.expect("sign out");
        assert_eq!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("credentials"),
            None
        );
        assert_eq!(
            secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
            None
        );
        let mut second = provider_with_secrets(Arc::clone(&secrets));
        assert!(
            second
                .restore_session(&account)
                .await
                .expect("restore after sign out")
                .is_none()
        );

        let session = sign_in(&mut second, &model).await;
        second
            .forget_account(&account_ref(&session))
            .await
            .expect("forget");
        assert_eq!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("credentials"),
            None
        );
        assert_eq!(
            secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
            None
        );
        let mut third = provider_with_secrets(Arc::clone(&secrets));
        assert!(
            third
                .restore_session(&account)
                .await
                .expect("restore after forget")
                .is_none()
        );
    }

    #[tokio::test]
    async fn corrupt_stored_session_falls_back_to_missing_session() {
        let model = FakeGreader::start();
        let secrets = persistent_secrets();
        let mut first = provider_with_secrets(Arc::clone(&secrets));
        let session = sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        secrets
            .write(&account, SESSION_SECRET_KEY, b"not valid json")
            .expect("write corrupt session");

        let mut second = provider_with_secrets(Arc::clone(&secrets));
        assert!(
            second
                .restore_session(&account)
                .await
                .expect("restore corrupt")
                .is_none()
        );
        assert_eq!(
            secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
            None
        );
    }

    #[tokio::test]
    async fn fallback_launch_sign_out_and_forget_clear_earlier_os_store_secrets() {
        let model = FakeGreader::start();
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let store: Arc<keyring_core::CredentialStore> = raw;
        let persistent =
            Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
                as Arc<dyn SecretStore>;
        let mut first = provider_with_secrets(Arc::clone(&persistent));
        let session = sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        assert!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("persistent credentials")
                .is_some()
        );
        assert!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("persistent session")
                .is_some()
        );

        let available = Arc::new(AtomicBool::new(false));
        let gate = Arc::clone(&available);
        let cleanup_store = store;
        let fallback = secret_store_or_session_with(move || {
            if gate.load(Ordering::SeqCst) {
                Some(cleanup_store.clone())
            } else {
                None
            }
        });
        let mut second = provider_with_secrets(Arc::clone(&fallback));
        available.store(true, Ordering::SeqCst);

        let fallback_session = sign_in(&mut second, &model).await;
        assert!(
            fallback
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("fallback credentials")
                .is_some()
        );
        second
            .sign_out(&fallback_session)
            .await
            .expect("sign out fallback session");
        assert_eq!(
            fallback
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect_err("fallback credentials cleared"),
            StorageError::Unavailable
        );
        assert_eq!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("cleared persistent credentials"),
            None
        );
        assert_eq!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("cleared persistent session"),
            None
        );

        let _session = sign_in(&mut first, &model).await;
        assert!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("new persistent credentials")
                .is_some()
        );
        second
            .forget_account(&account)
            .await
            .expect("forget account from fallback launch");
        assert_eq!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("cleared credentials"),
            None
        );
        assert_eq!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("cleared session"),
            None
        );
    }

    fn temporary_directory() -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        std::env::temp_dir().join(format!("otium-auth-test-{}-{nanos}", std::process::id()))
    }

    fn keyring_account_identifier(account: &AccountRef) -> String {
        format!(
            "{}:{}|{}",
            account.connection_id.0.len(),
            account.connection_id.0,
            account.user_id
        )
    }

    fn corrupt_account_secret(store: &Arc<keyring_core::CredentialStore>, account: &AccountRef) {
        let entry = keyring_core::Entry::new_in_store(
            store,
            "dev.otium.reader",
            &keyring_account_identifier(account),
        )
        .expect("account secret entry");
        entry
            .set_secret(b"corrupt secret value")
            .expect("corrupt account secret");
    }

    async fn coordinator_sign_in(
        coordinator: &mut AuthCoordinator,
        model: &FakeGreader,
    ) -> Session {
        let connection = coordinator
            .describe_connection(ConnectionDraft {
                service_id: "freshrss-greader".to_string(),
                server_address: Some(model.base_url.clone()),
            })
            .await
            .expect("describe");
        let option_id = connection.auth_options[0].id.clone();
        let AuthStep::CredentialsRequired { attempt_id, .. } = coordinator
            .begin_auth(&connection.id, &option_id)
            .await
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        let AuthStep::Completed { session } = coordinator
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .await
            .expect("submit")
        else {
            panic!("expected completed");
        };
        session
    }

    #[tokio::test]
    async fn coordinator_restores_active_account_with_persistent_store_across_restart() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let secrets = persistent_secrets();
        let mut first = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&secrets))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        drop(first);

        let mut second = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&secrets))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("second coordinator");
        assert!(second.snapshot().active_session.is_none());
        second.restore_active_account().await;
        assert_eq!(second.snapshot().active_session, Some(session.clone()));
        let validated = second
            .validate_session(&session)
            .await
            .expect("validate restored session");
        assert_eq!(validated.identity.user_id, "alice");
        assert_eq!(model.login_count(), 1);

        second.sign_out(&session).await.expect("sign out");
        drop(second);
        let mut third = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&secrets))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("third coordinator");
        third.restore_active_account().await;
        assert!(third.snapshot().active_session.is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn selecting_account_activates_stored_session_when_validation_server_unavailable() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let secrets = persistent_secrets();
        let storage = Arc::new(SqliteAppStorage::new(root.clone()));
        let mut first =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        assert_eq!(model.login_count(), 1);
        drop(first);

        model.set_validation_failure(true);
        let mut second =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("second coordinator");
        assert!(second.snapshot().active_session.is_none());
        assert_eq!(
            second
                .select_account(&account)
                .await
                .expect("select offline"),
            AccountSelection::Active {
                session: session.clone()
            }
        );
        assert_eq!(second.snapshot().active_session, Some(session.clone()));
        assert_eq!(
            storage
                .load_active_account()
                .expect("persisted active account"),
            Some(account.clone())
        );
        assert!(
            second
                .snapshot()
                .accounts
                .iter()
                .all(|saved| saved.has_stored_access)
        );
        assert_eq!(model.login_count(), 1);
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("stored credentials")
                .is_some()
        );
        assert!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("stored session")
                .is_some()
        );

        model.set_validation_failure(false);
        let validated = second
            .validate_session(&session)
            .await
            .expect("online validation");
        assert_eq!(validated.identity.user_id, "alice");
        assert_eq!(model.login_count(), 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn unavailable_os_store_on_launch_and_selection_preserves_stored_access() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let secrets = persistent_secrets();
        let storage = Arc::new(SqliteAppStorage::new(root.clone()));
        let mut first =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        drop(first);

        let fallback = secret_store_or_session_with(|| None);
        let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
            .expect("fallback coordinator");
        second.restore_active_account().await;
        let snapshot = second.snapshot();
        assert!(snapshot.active_session.is_none());
        assert_eq!(snapshot.accounts.len(), 1);
        assert!(snapshot.accounts[0].has_stored_access);
        assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
        assert_eq!(
            storage.load_active_account().expect("active account"),
            Some(account.clone())
        );
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("stored credentials")
                .is_some()
        );
        assert!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("stored session")
                .is_some()
        );

        let error = second
            .select_account(&account)
            .await
            .expect_err("transient store error");
        assert_eq!(error.category, AuthErrorCategory::Internal);
        assert!(second.snapshot().active_session.is_none());
        assert!(second.snapshot().accounts[0].has_stored_access);
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("preserved credentials")
                .is_some()
        );
        assert!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("preserved session")
                .is_some()
        );
        assert_eq!(model.login_count(), 1);
        drop(second);

        let mut third = AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage)
            .expect("persistent coordinator");
        third.restore_active_account().await;
        assert_eq!(third.snapshot().active_session, Some(session));
        assert_eq!(model.login_count(), 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn session_only_fallback_sign_in_and_use_still_works() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let storage = Arc::new(SqliteAppStorage::new(root.clone()));
        let fallback = secret_store_or_session_with(|| None);
        let mut coordinator = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
            .expect("fallback coordinator");
        let session = coordinator_sign_in(&mut coordinator, &model).await;
        assert_eq!(coordinator.snapshot().active_session, Some(session.clone()));
        assert!(coordinator.snapshot().accounts[0].has_stored_access);
        let validated = coordinator
            .validate_session(&session)
            .await
            .expect("validate session-only session");
        assert_eq!(validated.identity.user_id, "alice");
        coordinator
            .set_preference("show_read.feed", &serde_json::json!(true))
            .expect("set preference");
        assert_eq!(
            coordinator
                .load_preferences()
                .expect("load preferences")
                .values
                .get("show_read.feed"),
            Some(&serde_json::json!(true))
        );
        assert_eq!(model.login_count(), 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn corrupt_stored_secret_requires_sign_in_on_launch_and_selection() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let store: Arc<keyring_core::CredentialStore> = raw;
        let secrets =
            Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
                as Arc<dyn SecretStore>;
        let storage = Arc::new(SqliteAppStorage::new(root.clone()));
        let mut first =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        drop(first);
        corrupt_account_secret(&store, &account);

        let mut second =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("launch coordinator");
        second.restore_active_account().await;
        let snapshot = second.snapshot();
        assert!(snapshot.active_session.is_none());
        assert!(!snapshot.accounts[0].has_stored_access);
        assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
        assert_eq!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("cleared corrupt secret"),
            None
        );
        assert_eq!(
            storage
                .load_pending_secret_cleanups()
                .expect("pending cleanups")
                .len(),
            0
        );
        drop(second);

        let mut third =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("sign-in coordinator");
        let _session = coordinator_sign_in(&mut third, &model).await;
        assert_eq!(model.login_count(), 2);
        corrupt_account_secret(&store, &account);
        drop(third);

        let mut fourth =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("selection coordinator");
        assert_eq!(
            fourth
                .select_account(&account)
                .await
                .expect("select corrupt account"),
            AccountSelection::SignInRequired
        );
        assert!(fourth.snapshot().active_session.is_none());
        assert!(!fourth.snapshot().accounts[0].has_stored_access);
        assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
        assert_eq!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("cleared corrupt session"),
            None
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn removing_account_while_os_store_unavailable_retries_cleanup_later() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let secrets = persistent_secrets();
        let storage = Arc::new(SqliteAppStorage::new(root.clone()));
        let mut first =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        drop(first);

        let fallback = secret_store_or_session_with(|| None);
        let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
            .expect("fallback coordinator");
        second
            .forget_account(&account)
            .await
            .expect("remove account offline");
        assert_eq!(second.snapshot().accounts.len(), 0);
        assert!(second.snapshot().active_session.is_none());
        assert_eq!(storage.load_accounts().expect("stored accounts").len(), 0);
        assert_eq!(storage.load_active_account().expect("active"), None);
        let pending = storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups");
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].account, account);
        assert_eq!(pending[0].backend_kind, "greader");
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("leftover credentials")
                .is_some()
        );
        assert!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("leftover session")
                .is_some()
        );
        drop(second);

        let fallback = secret_store_or_session_with(|| None);
        let mut third = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
            .expect("fallback retry coordinator");
        third.restore_active_account().await;
        assert_eq!(
            storage
                .load_pending_secret_cleanups()
                .expect("pending cleanups")
                .len(),
            1
        );
        assert!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("still leftover credentials")
                .is_some()
        );
        drop(third);

        let mut fourth =
            AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
                .expect("persistent cleanup coordinator");
        fourth.restore_active_account().await;
        assert_eq!(
            storage
                .load_pending_secret_cleanups()
                .expect("cleared pending cleanups")
                .len(),
            0
        );
        assert_eq!(
            secrets
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("cleared credentials"),
            None
        );
        assert_eq!(
            secrets
                .read(&account, SESSION_SECRET_KEY)
                .expect("cleared session"),
            None
        );
        assert_eq!(fourth.snapshot().accounts.len(), 0);
        assert!(fourth.snapshot().active_session.is_none());
        fourth.retry_pending_secret_cleanups().await;
        assert_eq!(
            storage
                .load_pending_secret_cleanups()
                .expect("idempotent cleanup")
                .len(),
            0
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn selecting_sign_in_needed_account_does_not_restore_stale_os_store_session() {
        let model = FakeGreader::start();
        let root = temporary_directory();
        let raw = keyring_core::mock::Store::new().expect("mock keyring store");
        let store: Arc<keyring_core::CredentialStore> = raw;
        let persistent = Arc::new(KeyringSecretStore::open(store).expect("open platform store"))
            as Arc<dyn SecretStore>;

        let mut first = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&persistent))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("first coordinator");
        let session = coordinator_sign_in(&mut first, &model).await;
        let account = account_ref(&session);
        assert_eq!(model.login_count(), 1);
        assert!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("persistent credentials")
                .is_some()
        );
        assert!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("persistent session")
                .is_some()
        );
        drop(first);

        let fallback = secret_store_or_session_with(|| None);
        let mut second = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&fallback))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("fallback coordinator");
        second.restore_active_account().await;
        let fallback_session = coordinator_sign_in(&mut second, &model).await;
        assert_eq!(model.login_count(), 2);
        second
            .sign_out(&fallback_session)
            .await
            .expect("sign out fallback session");
        assert!(
            second
                .snapshot()
                .accounts
                .iter()
                .all(|saved| !saved.has_stored_access)
        );
        assert!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("leftover credentials")
                .is_some()
        );
        assert!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("leftover session")
                .is_some()
        );
        drop(second);

        let mut third = AuthCoordinator::new(
            vec![boxed_provider(Arc::clone(&persistent))],
            Arc::new(SqliteAppStorage::new(root.clone())) as Arc<dyn AppStorage>,
        )
        .expect("third coordinator");
        assert!(
            third
                .snapshot()
                .accounts
                .iter()
                .all(|saved| !saved.has_stored_access)
        );
        assert_eq!(
            third
                .select_account(&account)
                .await
                .expect("select sign-in-needed account"),
            AccountSelection::SignInRequired
        );
        assert!(third.snapshot().active_session.is_none());
        assert_eq!(model.login_count(), 2);
        assert_eq!(
            persistent
                .read(&account, CREDENTIALS_SECRET_KEY)
                .expect("cleared credentials"),
            None
        );
        assert_eq!(
            persistent
                .read(&account, SESSION_SECRET_KEY)
                .expect("cleared session"),
            None
        );
        let _ = std::fs::remove_dir_all(root);
    }
}
