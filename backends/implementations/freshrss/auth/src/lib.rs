use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use calmcolumn_reader_core::{
    AccountRef, AppStorage, AttemptId, AuthError, AuthErrorCategory, AuthOption, AuthOptionKind,
    AuthProvider, AuthStep, BackendConnection, BackendConnectionDraft, ConnectionId,
    CredentialValues, OptionId, PendingSecretCleanup, RedirectHandoff, RedirectResult,
    RemoteSignOut, SecretStore, Session, SessionRef, SignOutOutcome, StorageError, UserIdentity,
};
use reqwest::{Client, Method, StatusCode, Url};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const BACKEND_KIND: &str = "freshrss";
const BACKEND_PROFILE: &str = "freshrss";
const CLIENT_ID: &str = "calmcolumn";
const CLIENT_AUTH_EXTENSION: &str = "ClientAuth";
const CALMCOLUMN_EXTENSION: &str = "CalmColumn";
const REDIRECT_URI: &str = "dev.calmcolumn.reader://auth/callback";
const GRANT_AUTHORIZATION_CODE: &str = "authorization_code";
const GRANT_REFRESH_TOKEN: &str = "refresh_token";
const GRANT_OIDC: &str = "urn:freshrss:client-auth:oidc";
const GRANT_NONE: &str = "urn:freshrss:client-auth:none";
const OIDC_OPTION_ID: &str = "freshrss-oidc";
const WEB_OPTION_ID: &str = "freshrss-web";
const NONE_OPTION_ID: &str = "freshrss-none";
const SESSION_SECRET_KEY: &str = "session";
const PENDING_ACCOUNT_CONNECTION: &str = "freshrss-pending-auth";
const PENDING_ACCOUNT_USER: &str = "redirect";
const PENDING_REDIRECT_KEY: &str = "pending-redirect";
const PENDING_REDIRECT_TTL_NANOS: u64 = 10 * 60 * 1_000_000_000;

#[derive(Clone, Serialize, Deserialize)]
enum Mode {
    Oidc {
        authorization_endpoint: String,
        client_id: String,
        scopes: Vec<String>,
    },
    WebRedirect,
    None,
}

#[derive(Clone)]
struct ConnectionState {
    base_url: String,
    mode: Mode,
}

#[derive(Clone, Serialize, Deserialize)]
enum AttemptState {
    OidcRedirect {
        connection_id: ConnectionId,
        state: String,
        verifier: String,
        nonce: String,
        handoff_url: String,
    },
    WebRedirect {
        connection_id: ConnectionId,
        state: String,
        verifier: String,
        handoff_url: String,
    },
}

#[derive(Clone)]
struct PendingAttempt {
    state: AttemptState,
    created: u64,
}

impl PendingAttempt {
    fn is_expired(&self, now: u64) -> bool {
        now.saturating_sub(self.created) > PENDING_REDIRECT_TTL_NANOS
    }

    fn handoff_url(&self) -> &str {
        match &self.state {
            AttemptState::OidcRedirect { handoff_url, .. }
            | AttemptState::WebRedirect { handoff_url, .. } => handoff_url,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PendingRedirectRecord {
    attempt_id: AttemptId,
    connection_id: ConnectionId,
    base_url: String,
    mode: Mode,
    attempt: AttemptState,
    handoff_url: String,
    created: u64,
}

#[derive(Clone)]
struct StoredSession {
    account: AccountRef,
    connection_id: ConnectionId,
    identity: UserIdentity,
    created: u64,
    base_url: String,
    token: String,
    refresh_token: String,
    needs_save: bool,
}

#[derive(serde::Serialize, Deserialize)]
struct StoredSessionRecord {
    account: AccountRef,
    session_ref: SessionRef,
    connection_id: ConnectionId,
    identity: UserIdentity,
    created: u64,
    base_url: String,
    token: String,
    #[serde(default)]
    refresh_token: String,
}

#[derive(Deserialize)]
struct CalmColumnMetadataResponse {
    protocol: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct MetadataResponse {
    protocol: u32,
    auth_type: String,
    oidc: Option<PublicOidc>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct PublicOidc {
    authorization_endpoint: String,
    client_id: String,
    scopes: Vec<String>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: Option<String>,
    refresh_token: String,
}

struct TokenPair {
    access_token: String,
    refresh_token: String,
}

#[derive(Deserialize)]
struct UserInfo {
    sub: String,
    preferred_username: Option<String>,
    name: Option<String>,
    picture: Option<String>,
}

impl UserInfo {
    fn into_identity(self) -> UserIdentity {
        UserIdentity {
            user_id: self.sub,
            display_name: self.name,
            username: self.preferred_username,
            avatar: self.picture,
        }
    }
}

#[derive(Deserialize)]
struct ExtensionError {
    error: Option<String>,
}

struct CallbackParams {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct FreshRssConnectionAccess {
    pub base_url: String,
    pub token: String,
}

impl fmt::Debug for FreshRssConnectionAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FreshRssConnectionAccess")
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .finish()
    }
}

#[derive(Clone, Default)]
pub struct FreshRssSessionAccess {
    connections: Arc<Mutex<HashMap<SessionRef, FreshRssConnectionAccess>>>,
}

impl FreshRssSessionAccess {
    #[must_use]
    pub fn connection(&self, session_ref: &SessionRef) -> Option<FreshRssConnectionAccess> {
        self.connections
            .lock()
            .ok()
            .and_then(|connections| connections.get(session_ref).cloned())
    }

    fn set(&self, session_ref: &SessionRef, base_url: &str, token: &str) {
        if let Ok(mut connections) = self.connections.lock() {
            connections.insert(
                session_ref.clone(),
                FreshRssConnectionAccess {
                    base_url: base_url.to_string(),
                    token: token.to_string(),
                },
            );
        }
    }

    fn remove(&self, session_ref: &SessionRef) {
        if let Ok(mut connections) = self.connections.lock() {
            connections.remove(session_ref);
        }
    }
}

pub struct FreshRssAuthProvider {
    client: Client,
    secrets: Arc<dyn SecretStore>,
    storage: Arc<dyn AppStorage>,
    session_access: FreshRssSessionAccess,
    connections: HashMap<ConnectionId, ConnectionState>,
    attempts: HashMap<AttemptId, PendingAttempt>,
    sessions: HashMap<SessionRef, StoredSession>,
    sequence: u64,
    created: u64,
}

impl FreshRssAuthProvider {
    /// Creates a `FreshRSS` auth provider backed by the injected secret store.
    ///
    /// # Errors
    ///
    /// Returns `Internal` when the HTTP client cannot be created.
    pub fn new(
        secrets: Arc<dyn SecretStore>,
        storage: Arc<dyn AppStorage>,
    ) -> Result<Self, AuthError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(format!("CalmColumn/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        Ok(Self {
            client,
            secrets,
            storage,
            session_access: FreshRssSessionAccess::default(),
            connections: HashMap::new(),
            attempts: HashMap::new(),
            sessions: HashMap::new(),
            sequence: 0,
            created: now_nanos(),
        })
    }

    #[must_use]
    pub fn session_access(&self) -> FreshRssSessionAccess {
        self.session_access.clone()
    }

    fn publish_session_access(&self, session_ref: &SessionRef) {
        if let Some(stored) = self.sessions.get(session_ref) {
            self.session_access
                .set(session_ref, &stored.base_url, &stored.token);
        } else {
            self.session_access.remove(session_ref);
        }
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.sequence = self.sequence.wrapping_add(1);
        format!("{prefix}-{}-{}", self.created, self.sequence)
    }

    fn save_session_record(
        &self,
        account: &AccountRef,
        record: &StoredSessionRecord,
    ) -> Result<(), AuthError> {
        let bytes =
            serde_json::to_vec(record).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        self.secrets
            .write(account, SESSION_SECRET_KEY, &bytes)
            .map_err(map_secret_error)
    }

    fn save_stored_session(
        &self,
        stored: &StoredSession,
        session_ref: &SessionRef,
        token: &str,
        refresh_token: &str,
    ) -> bool {
        let record = StoredSessionRecord {
            account: stored.account.clone(),
            session_ref: session_ref.clone(),
            connection_id: stored.connection_id.clone(),
            identity: stored.identity.clone(),
            created: stored.created,
            base_url: stored.base_url.clone(),
            token: token.to_string(),
            refresh_token: refresh_token.to_string(),
        };
        self.save_session_record(&stored.account, &record).is_ok()
    }

    fn load_session_record(
        &self,
        account: &AccountRef,
    ) -> Result<Option<StoredSessionRecord>, AuthError> {
        let bytes = match self.secrets.read(account, SESSION_SECRET_KEY) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(None),
            Err(StorageError::InvalidData) => {
                let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
                return Ok(None);
            }
            Err(error) => return Err(map_secret_error(error)),
        };
        if let Ok(record) = serde_json::from_slice::<StoredSessionRecord>(&bytes) {
            Ok(Some(record))
        } else {
            let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
            Ok(None)
        }
    }

    fn clear_account_secrets(&self, account: &AccountRef) -> Result<(), AuthError> {
        self.secrets.delete_all(account).map_err(map_secret_error)
    }

    fn replace_pending_attempt(
        &mut self,
        attempt_id: AttemptId,
        attempt: AttemptState,
        created: u64,
    ) {
        self.attempts.clear();
        self.attempts.insert(
            attempt_id,
            PendingAttempt {
                state: attempt,
                created,
            },
        );
    }

    fn save_pending_redirect(&self, record: &PendingRedirectRecord) -> Result<(), AuthError> {
        let bytes =
            serde_json::to_vec(record).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        let account = pending_account();
        self.secrets
            .write(&account, PENDING_REDIRECT_KEY, &bytes)
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        if self.secrets.persists_writes() {
            let _ = self.storage.delete_pending_secret_cleanup(&account);
        }
        Ok(())
    }

    fn load_pending_redirect(&self) -> Result<Option<PendingRedirectRecord>, AuthError> {
        let account = pending_account();
        let bytes = match self.secrets.read(&account, PENDING_REDIRECT_KEY) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(None),
            Err(StorageError::InvalidData) => {
                let _ = self.secrets.delete(&account, PENDING_REDIRECT_KEY);
                return Ok(None);
            }
            Err(_) => return Err(AuthError::new(AuthErrorCategory::Internal)),
        };
        if let Ok(record) = serde_json::from_slice(&bytes) {
            Ok(Some(record))
        } else {
            let _ = self.secrets.delete(&account, PENDING_REDIRECT_KEY);
            Ok(None)
        }
    }

    fn keep_pending_redirect(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        let Some(attempt) = self.attempts.get(attempt_id) else {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        };
        let expired = attempt.is_expired(now_nanos());
        let handoff_url = attempt.handoff_url().to_string();
        if expired {
            self.attempts.remove(attempt_id);
            self.clear_pending_redirect(attempt_id);
            return Err(AuthError::new(AuthErrorCategory::MfaTimeout));
        }
        Ok(AuthStep::RedirectRequired {
            attempt_id: attempt_id.clone(),
            handoff: RedirectHandoff { url: handoff_url },
        })
    }

    fn clear_pending_redirect(&self, attempt_id: &AttemptId) {
        let account = pending_account();
        let should_clear = match self.load_pending_redirect() {
            Ok(Some(record)) => record.attempt_id == *attempt_id,
            Ok(None) => return,
            Err(_) => true,
        };
        if !should_clear {
            return;
        }
        if self.secrets.delete_all(&account).is_ok() {
            let _ = self.storage.delete_pending_secret_cleanup(&account);
        } else {
            let _ = self
                .storage
                .save_pending_secret_cleanup(&PendingSecretCleanup {
                    account,
                    backend_kind: BACKEND_KIND.to_string(),
                });
        }
    }

    async fn extension_request(
        &self,
        method: Method,
        base_url: &str,
        endpoint: (&str, &str),
        token: Option<&str>,
        form: Option<&[(&str, &str)]>,
        probe: bool,
    ) -> Result<(StatusCode, Vec<u8>), AuthError> {
        let (extension, action) = endpoint;
        let url = if extension == CLIENT_AUTH_EXTENSION {
            Url::parse(&format!("{base_url}/api/misc.php/{extension}/{action}"))
                .map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?
        } else {
            let mut url = Url::parse(&format!("{base_url}/api/misc.php"))
                .map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?;
            url.query_pairs_mut()
                .append_pair("ext", extension)
                .append_pair("action", action);
            url
        };
        let mut request = self.client.request(method, url);
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        if let Some(form) = form {
            request = request.form(form);
        }
        let response = request.send().await.map_err(|error| {
            let category = if error.is_connect() || error.is_timeout() {
                if probe {
                    AuthErrorCategory::Unreachable
                } else {
                    AuthErrorCategory::NetworkFailure
                }
            } else {
                AuthErrorCategory::NetworkFailure
            };
            AuthError::new(category)
        })?;
        let status = response.status();
        let bytes = response
            .bytes()
            .await
            .map_err(|_| AuthError::new(AuthErrorCategory::NetworkFailure))?
            .to_vec();
        if status.is_success() {
            return Ok((status, bytes));
        }
        let category = serde_json::from_slice::<ExtensionError>(&bytes)
            .ok()
            .and_then(|error| error.error)
            .map_or_else(
                || classify_unstructured_failure(status, extension, probe, &bytes),
                |code| category_from_extension_error(&code),
            );
        Err(AuthError::new(category))
    }

    async fn extension_json<T: DeserializeOwned>(
        &self,
        method: Method,
        base_url: &str,
        endpoint: (&str, &str),
        token: Option<&str>,
        form: Option<&[(&str, &str)]>,
        probe: bool,
    ) -> Result<T, AuthError> {
        let (_, bytes) = self
            .extension_request(method, base_url, endpoint, token, form, probe)
            .await?;
        serde_json::from_slice(&bytes).map_err(|_| AuthError::new(AuthErrorCategory::Internal))
    }

    async fn request_token(
        &self,
        base_url: &str,
        form: &[(&str, &str)],
    ) -> Result<TokenPair, AuthError> {
        let response: TokenResponse = self
            .extension_json(
                Method::POST,
                base_url,
                (CLIENT_AUTH_EXTENSION, "token"),
                None,
                Some(form),
                false,
            )
            .await?;
        if response.access_token.is_empty() || response.refresh_token.is_empty() {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        if response
            .token_type
            .as_deref()
            .is_some_and(|token_type| !token_type.eq_ignore_ascii_case("bearer"))
        {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        Ok(TokenPair {
            access_token: response.access_token,
            refresh_token: response.refresh_token,
        })
    }

    async fn fetch_userinfo(&self, base_url: &str, token: &str) -> Result<UserInfo, AuthError> {
        self.extension_json(
            Method::GET,
            base_url,
            (CLIENT_AUTH_EXTENSION, "userinfo"),
            Some(token),
            None,
            false,
        )
        .await
    }

    async fn complete_sign_in(
        &mut self,
        connection_id: ConnectionId,
        base_url: String,
        token: TokenPair,
    ) -> Result<AuthStep, AuthError> {
        if token.access_token.is_empty() {
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        let user = match self.fetch_userinfo(&base_url, &token.access_token).await {
            Ok(user) => user,
            Err(error) => {
                let _ = self.revoke_token(&base_url, &token.access_token).await;
                return Err(error);
            }
        };
        if user.sub.is_empty() {
            let _ = self.revoke_token(&base_url, &token.access_token).await;
            return Err(AuthError::new(AuthErrorCategory::Internal));
        }
        let identity = user.into_identity();
        let session_ref = SessionRef(self.next_id("session"));
        let account = AccountRef {
            connection_id: connection_id.clone(),
            user_id: identity.user_id.clone(),
        };
        let created = now_nanos();
        let previous = self.token_targets(&account);
        let record = StoredSessionRecord {
            account: account.clone(),
            session_ref: session_ref.clone(),
            connection_id: connection_id.clone(),
            identity: identity.clone(),
            created,
            base_url: base_url.clone(),
            token: token.access_token.clone(),
            refresh_token: token.refresh_token.clone(),
        };
        if let Err(error) = self.save_session_record(&account, &record) {
            let _ = self.revoke_token(&base_url, &token.access_token).await;
            return Err(error);
        }
        let previous_sessions: Vec<SessionRef> = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == account)
            .map(|(session_ref, _)| session_ref.clone())
            .collect();
        for previous_session in previous_sessions {
            self.sessions.remove(&previous_session);
            self.session_access.remove(&previous_session);
        }
        self.sessions.insert(
            session_ref.clone(),
            StoredSession {
                account,
                connection_id: connection_id.clone(),
                identity: identity.clone(),
                created,
                base_url,
                token: token.access_token,
                refresh_token: token.refresh_token,
                needs_save: false,
            },
        );
        self.publish_session_access(&session_ref);
        let _ = self.revoke_targets(&previous).await;
        Ok(AuthStep::Completed {
            session: Session {
                session_ref,
                connection_id,
                identity,
            },
        })
    }

    async fn complete_redirect_exchange(
        &mut self,
        attempt: AttemptState,
        code: &str,
    ) -> Result<AuthStep, AuthError> {
        match attempt {
            AttemptState::OidcRedirect {
                connection_id,
                verifier,
                nonce,
                ..
            } => {
                let Some(connection) = self.connections.get(&connection_id).cloned() else {
                    return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
                };
                let token = self
                    .request_token(
                        &connection.base_url,
                        &[
                            ("grant_type", GRANT_OIDC),
                            ("client_id", CLIENT_ID),
                            ("code", code),
                            ("redirect_uri", REDIRECT_URI),
                            ("code_verifier", verifier.as_str()),
                            ("nonce", nonce.as_str()),
                        ],
                    )
                    .await?;
                self.complete_sign_in(connection_id, connection.base_url, token)
                    .await
            }
            AttemptState::WebRedirect {
                connection_id,
                verifier,
                ..
            } => {
                let Some(connection) = self.connections.get(&connection_id).cloned() else {
                    return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
                };
                let token = self
                    .request_token(
                        &connection.base_url,
                        &[
                            ("grant_type", GRANT_AUTHORIZATION_CODE),
                            ("client_id", CLIENT_ID),
                            ("code", code),
                            ("redirect_uri", REDIRECT_URI),
                            ("code_verifier", verifier.as_str()),
                        ],
                    )
                    .await?;
                self.complete_sign_in(connection_id, connection.base_url, token)
                    .await
            }
        }
    }

    async fn begin_none_auth(
        &mut self,
        connection_id: &ConnectionId,
        connection: &ConnectionState,
    ) -> Result<AuthStep, AuthError> {
        let token = self
            .request_token(
                &connection.base_url,
                &[("grant_type", GRANT_NONE), ("client_id", CLIENT_ID)],
            )
            .await?;
        self.complete_sign_in(connection_id.clone(), connection.base_url.clone(), token)
            .await
    }

    fn begin_oidc_auth(
        &mut self,
        connection_id: &ConnectionId,
        connection: &ConnectionState,
        authorization_endpoint: &str,
        client_id: &str,
        scopes: &[String],
    ) -> Result<AuthStep, AuthError> {
        let mut handoff = Url::parse(authorization_endpoint)
            .map_err(|_| AuthError::new(AuthErrorCategory::Unsupported))?;
        if !matches!(handoff.scheme(), "http" | "https") {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let state = random_value()?;
        let verifier = random_value()?;
        let nonce = random_value()?;
        let challenge = code_challenge(&verifier);
        handoff
            .query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", REDIRECT_URI)
            .append_pair("scope", &scopes.join(" "))
            .append_pair("state", &state)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
        let attempt_id = AttemptId(self.next_id("attempt"));
        let handoff_url = handoff.to_string();
        let created = now_nanos();
        let attempt = AttemptState::OidcRedirect {
            connection_id: connection_id.clone(),
            state,
            verifier,
            nonce,
            handoff_url: handoff_url.clone(),
        };
        self.save_pending_redirect(&PendingRedirectRecord {
            attempt_id: attempt_id.clone(),
            connection_id: connection_id.clone(),
            base_url: connection.base_url.clone(),
            mode: connection.mode.clone(),
            attempt: attempt.clone(),
            handoff_url: handoff_url.clone(),
            created,
        })?;
        self.replace_pending_attempt(attempt_id.clone(), attempt, created);
        Ok(AuthStep::RedirectRequired {
            attempt_id,
            handoff: RedirectHandoff { url: handoff_url },
        })
    }

    fn begin_web_auth(
        &mut self,
        connection_id: &ConnectionId,
        connection: &ConnectionState,
    ) -> Result<AuthStep, AuthError> {
        let state = random_value()?;
        let verifier = random_value()?;
        let challenge = code_challenge(&verifier);
        let mut handoff = Url::parse(&format!("{}/i/", connection.base_url.trim_end_matches('/')))
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        handoff
            .query_pairs_mut()
            .append_pair("c", "ClientAuth")
            .append_pair("a", "authorize")
            .append_pair("response_type", "code")
            .append_pair("client_id", CLIENT_ID)
            .append_pair("redirect_uri", REDIRECT_URI)
            .append_pair("state", &state)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
        let attempt_id = AttemptId(self.next_id("attempt"));
        let handoff_url = handoff.to_string();
        let created = now_nanos();
        let attempt = AttemptState::WebRedirect {
            connection_id: connection_id.clone(),
            state,
            verifier,
            handoff_url: handoff_url.clone(),
        };
        self.save_pending_redirect(&PendingRedirectRecord {
            attempt_id: attempt_id.clone(),
            connection_id: connection_id.clone(),
            base_url: connection.base_url.clone(),
            mode: connection.mode.clone(),
            attempt: attempt.clone(),
            handoff_url: handoff_url.clone(),
            created,
        })?;
        self.replace_pending_attempt(attempt_id.clone(), attempt, created);
        Ok(AuthStep::RedirectRequired {
            attempt_id,
            handoff: RedirectHandoff { url: handoff_url },
        })
    }

    async fn revoke_token(&self, base_url: &str, token: &str) -> RemoteSignOut {
        match self
            .extension_request(
                Method::POST,
                base_url,
                (CLIENT_AUTH_EXTENSION, "revoke"),
                Some(token),
                None,
                false,
            )
            .await
        {
            Ok(_) => RemoteSignOut::Ended,
            Err(error) => RemoteSignOut::Failed {
                category: error.category,
            },
        }
    }

    fn token_targets(&self, account: &AccountRef) -> Vec<(String, String)> {
        let mut targets = Vec::new();
        for stored in self
            .sessions
            .values()
            .filter(|stored| stored.account == *account)
        {
            let target = (stored.base_url.clone(), stored.token.clone());
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        if let Ok(Some(record)) = self.load_session_record(account) {
            let target = (record.base_url, record.token);
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        targets
    }

    async fn revoke_targets(&self, targets: &[(String, String)]) -> RemoteSignOut {
        if targets.is_empty() {
            return RemoteSignOut::NotSupported;
        }
        let mut remote = RemoteSignOut::Ended;
        for (base_url, token) in targets {
            if let RemoteSignOut::Failed { category } = self.revoke_token(base_url, token).await
                && matches!(remote, RemoteSignOut::Ended)
            {
                remote = RemoteSignOut::Failed { category };
            }
        }
        remote
    }

    fn update_validated_identity(&mut self, session: &Session, response: UserInfo) -> Session {
        let identity = response.into_identity();
        if let Some(current) = self.sessions.get_mut(&session.session_ref) {
            current.identity = identity.clone();
        }
        Session {
            session_ref: session.session_ref.clone(),
            connection_id: session.connection_id.clone(),
            identity,
        }
    }

    fn expire_session(&mut self, session_ref: &SessionRef, account: &AccountRef) -> AuthError {
        self.sessions.remove(session_ref);
        self.session_access.remove(session_ref);
        match self.clear_account_secrets(account) {
            Ok(()) => {
                let _ = self.storage.delete_pending_secret_cleanup(account);
            }
            Err(_) => {
                let _ = self
                    .storage
                    .save_pending_secret_cleanup(&PendingSecretCleanup {
                        account: account.clone(),
                        backend_kind: BACKEND_KIND.to_string(),
                    });
            }
        }
        AuthError::new(AuthErrorCategory::SessionExpired)
    }
}

#[async_trait]
impl AuthProvider for FreshRssAuthProvider {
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
        let (base_url, display_address) = normalize_address(raw_address)?;
        let calmcolumn: CalmColumnMetadataResponse = self
            .extension_json(
                Method::GET,
                &base_url,
                (CALMCOLUMN_EXTENSION, "metadata"),
                None,
                None,
                true,
            )
            .await?;
        if calmcolumn.protocol != 1 {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let metadata: MetadataResponse = self
            .extension_json(
                Method::GET,
                &base_url,
                (CLIENT_AUTH_EXTENSION, "metadata"),
                None,
                None,
                true,
            )
            .await?;
        if metadata.protocol != 3 {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let mode = match metadata.auth_type.as_str() {
            "form" => Mode::WebRedirect,
            "http_auth" => match metadata.oidc {
                Some(oidc) => Mode::Oidc {
                    authorization_endpoint: oidc.authorization_endpoint,
                    client_id: oidc.client_id,
                    scopes: oidc.scopes,
                },
                None => Mode::WebRedirect,
            },
            "none" => Mode::None,
            _ => return Err(AuthError::new(AuthErrorCategory::Unsupported)),
        };
        if let Mode::Oidc {
            authorization_endpoint,
            client_id,
            scopes,
        } = &mode
        {
            let valid_url = Url::parse(authorization_endpoint).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https") && url.host_str().is_some()
            });
            if !valid_url || client_id.is_empty() || scopes.is_empty() {
                return Err(AuthError::new(AuthErrorCategory::Unsupported));
            }
        }
        let auth_options = auth_options(&mode);
        self.connections.insert(
            ConnectionId(format!("{BACKEND_KIND}:{base_url}")),
            ConnectionState {
                base_url: base_url.clone(),
                mode,
            },
        );
        Ok(BackendConnection {
            id: ConnectionId(format!("{BACKEND_KIND}:{base_url}")),
            display_address,
            auth_options,
        })
    }

    async fn begin_auth(
        &mut self,
        connection_id: &ConnectionId,
        option_id: &OptionId,
    ) -> Result<AuthStep, AuthError> {
        let Some(connection) = self.connections.get(connection_id).cloned() else {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        };
        let expected_option = option_id_for_mode(&connection.mode);
        if option_id.0 != expected_option {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        }
        match connection.mode.clone() {
            Mode::None => self.begin_none_auth(connection_id, &connection).await,
            Mode::Oidc {
                authorization_endpoint,
                client_id,
                scopes,
            } => self.begin_oidc_auth(
                connection_id,
                &connection,
                &authorization_endpoint,
                &client_id,
                &scopes,
            ),
            Mode::WebRedirect => self.begin_web_auth(connection_id, &connection),
        }
    }

    async fn submit_credentials(
        &mut self,
        attempt_id: &AttemptId,
        _values: &CredentialValues,
    ) -> Result<AuthStep, AuthError> {
        self.attempts.remove(attempt_id);
        self.clear_pending_redirect(attempt_id);
        Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged))
    }

    async fn submit_redirect_result(
        &mut self,
        attempt_id: &AttemptId,
        result: RedirectResult,
    ) -> Result<AuthStep, AuthError> {
        let callback = match result {
            RedirectResult::Cancelled => {
                self.attempts.remove(attempt_id);
                self.clear_pending_redirect(attempt_id);
                return Ok(AuthStep::Cancelled {
                    attempt_id: attempt_id.clone(),
                });
            }
            RedirectResult::Failed { category } => {
                self.attempts.remove(attempt_id);
                self.clear_pending_redirect(attempt_id);
                return Err(AuthError::new(category));
            }
            RedirectResult::Callback { url } => match parse_callback(&url) {
                Ok(callback) => callback,
                Err(_) => return self.keep_pending_redirect(attempt_id),
            },
        };
        let now = now_nanos();
        let (state_matches, expired) = match self.attempts.get(attempt_id) {
            Some(attempt) => {
                let state_matches = match &attempt.state {
                    AttemptState::OidcRedirect { state, .. }
                    | AttemptState::WebRedirect { state, .. } => {
                        callback.state.as_deref() == Some(state.as_str())
                    }
                };
                (state_matches, attempt.is_expired(now))
            }
            None => return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged)),
        };
        if expired {
            self.attempts.remove(attempt_id);
            self.clear_pending_redirect(attempt_id);
            return Err(AuthError::new(AuthErrorCategory::MfaTimeout));
        }
        if !state_matches {
            return self.keep_pending_redirect(attempt_id);
        }
        let Some(attempt) = self.attempts.remove(attempt_id) else {
            return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
        };
        self.clear_pending_redirect(attempt_id);
        let attempt = attempt.state;
        if let Some(error) = callback.error {
            return Err(AuthError::new(match error.as_str() {
                "server_error" => AuthErrorCategory::Internal,
                "temporarily_unavailable" => AuthErrorCategory::Unreachable,
                _ => AuthErrorCategory::Denied,
            }));
        }
        let Some(code) = callback.code else {
            return Err(AuthError::new(AuthErrorCategory::Denied));
        };
        if code.is_empty() {
            return Err(AuthError::new(AuthErrorCategory::Denied));
        }
        self.complete_redirect_exchange(attempt, &code).await
    }

    async fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        self.attempts.remove(attempt_id);
        self.clear_pending_redirect(attempt_id);
        Ok(AuthStep::Cancelled {
            attempt_id: attempt_id.clone(),
        })
    }

    async fn restore_redirect_attempt(
        &mut self,
        attempt_id: &AttemptId,
    ) -> Result<Option<AuthStep>, AuthError> {
        let Some(record) = self.load_pending_redirect()? else {
            return Ok(None);
        };
        if record.attempt_id != *attempt_id {
            return Ok(None);
        }
        if now_nanos().saturating_sub(record.created) > PENDING_REDIRECT_TTL_NANOS
            || !matches!(
                record.attempt,
                AttemptState::OidcRedirect { .. } | AttemptState::WebRedirect { .. }
            )
        {
            self.clear_pending_redirect(attempt_id);
            return Ok(None);
        }
        self.connections.insert(
            record.connection_id.clone(),
            ConnectionState {
                base_url: record.base_url,
                mode: record.mode,
            },
        );
        self.replace_pending_attempt(attempt_id.clone(), record.attempt, record.created);
        Ok(Some(AuthStep::RedirectRequired {
            attempt_id: attempt_id.clone(),
            handoff: RedirectHandoff {
                url: record.handoff_url,
            },
        }))
    }

    async fn restore_session(
        &mut self,
        account: &AccountRef,
    ) -> Result<Option<Session>, AuthError> {
        if let Some(session_ref) = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == *account)
            .max_by_key(|(_, stored)| stored.created)
            .map(|(session_ref, _)| session_ref.clone())
        {
            let Some(stored) = self.sessions.get(&session_ref) else {
                return Ok(None);
            };
            return Ok(Some(Session {
                session_ref,
                connection_id: stored.connection_id.clone(),
                identity: stored.identity.clone(),
            }));
        }
        let Some(record) = self.load_session_record(account)? else {
            return Ok(None);
        };
        if record.account != *account || record.identity.user_id != account.user_id {
            let _ = self.secrets.delete(account, SESSION_SECRET_KEY);
            return Ok(None);
        }
        let session = Session {
            session_ref: record.session_ref.clone(),
            connection_id: record.connection_id.clone(),
            identity: record.identity.clone(),
        };
        let restored_ref = record.session_ref.clone();
        self.sessions.insert(
            record.session_ref,
            StoredSession {
                account: record.account,
                connection_id: record.connection_id,
                identity: record.identity,
                created: record.created,
                base_url: record.base_url,
                token: record.token,
                refresh_token: record.refresh_token,
                needs_save: false,
            },
        );
        self.publish_session_access(&restored_ref);
        Ok(Some(session))
    }

    async fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        let Some(stored) = self.sessions.get(&session.session_ref).cloned() else {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        };
        if stored.needs_save
            && self.save_stored_session(
                &stored,
                &session.session_ref,
                &stored.token,
                &stored.refresh_token,
            )
            && let Some(current) = self.sessions.get_mut(&session.session_ref)
        {
            current.needs_save = false;
        }
        match self.fetch_userinfo(&stored.base_url, &stored.token).await {
            Ok(response) => {
                return Ok(self.update_validated_identity(session, response));
            }
            Err(error)
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired
                        | AuthErrorCategory::InvalidCredentials
                        | AuthErrorCategory::Denied
                        | AuthErrorCategory::Unauthorized
                ) && !stored.refresh_token.is_empty() => {}
            Err(error)
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired | AuthErrorCategory::InvalidCredentials
                ) =>
            {
                return Err(self.expire_session(&session.session_ref, &stored.account));
            }
            Err(error) => return Err(error),
        }

        let refreshed = self
            .request_token(
                &stored.base_url,
                &[
                    ("grant_type", GRANT_REFRESH_TOKEN),
                    ("client_id", CLIENT_ID),
                    ("refresh_token", stored.refresh_token.as_str()),
                ],
            )
            .await;
        let token = match refreshed {
            Ok(token) => token,
            Err(error)
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired
                        | AuthErrorCategory::InvalidCredentials
                        | AuthErrorCategory::Denied
                        | AuthErrorCategory::Unauthorized
                ) =>
            {
                return Err(self.expire_session(&session.session_ref, &stored.account));
            }
            Err(error) => return Err(error),
        };
        let persisted = self.save_stored_session(
            &stored,
            &session.session_ref,
            &token.access_token,
            &token.refresh_token,
        );
        if let Some(current) = self.sessions.get_mut(&session.session_ref) {
            current.token.clone_from(&token.access_token);
            current.refresh_token = token.refresh_token;
            current.needs_save = !persisted;
        }
        self.publish_session_access(&session.session_ref);
        let response = match self
            .fetch_userinfo(&stored.base_url, &token.access_token)
            .await
        {
            Ok(response) => response,
            Err(error)
                if matches!(
                    error.category,
                    AuthErrorCategory::SessionExpired
                        | AuthErrorCategory::InvalidCredentials
                        | AuthErrorCategory::Denied
                        | AuthErrorCategory::Unauthorized
                ) =>
            {
                return Err(self.expire_session(&session.session_ref, &stored.account));
            }
            Err(error) => return Err(error),
        };
        Ok(self.update_validated_identity(session, response))
    }

    async fn sign_out(&mut self, session: &Session) -> Result<SignOutOutcome, AuthError> {
        let account = self.sessions.get(&session.session_ref).map_or_else(
            || AccountRef {
                connection_id: session.connection_id.clone(),
                user_id: session.identity.user_id.clone(),
            },
            |stored| stored.account.clone(),
        );
        let targets = self.token_targets(&account);
        let clear_result = self.clear_account_secrets(&account);
        let session_refs: Vec<SessionRef> = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == account)
            .map(|(session_ref, _)| session_ref.clone())
            .collect();
        for session_ref in session_refs {
            self.sessions.remove(&session_ref);
            self.session_access.remove(&session_ref);
        }
        self.sessions.remove(&session.session_ref);
        self.session_access.remove(&session.session_ref);
        if clear_result.is_ok() {
            let _ = self.storage.delete_pending_secret_cleanup(&account);
        }
        let remote = self.revoke_targets(&targets).await;
        clear_result?;
        Ok(SignOutOutcome { remote })
    }

    async fn forget_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        let targets = self.token_targets(account);
        let clear_result = self.clear_account_secrets(account);
        let session_refs: Vec<SessionRef> = self
            .sessions
            .iter()
            .filter(|(_, stored)| stored.account == *account)
            .map(|(session_ref, _)| session_ref.clone())
            .collect();
        for session_ref in session_refs {
            self.sessions.remove(&session_ref);
            self.session_access.remove(&session_ref);
        }
        if clear_result.is_ok() {
            let _ = self.storage.delete_pending_secret_cleanup(account);
        }
        let remote = self.revoke_targets(&targets).await;
        clear_result?;
        Ok(SignOutOutcome { remote })
    }

    async fn remove_account(&mut self, account: &AccountRef) -> Result<SignOutOutcome, AuthError> {
        if account.connection_id.0 == PENDING_ACCOUNT_CONNECTION {
            self.clear_pending_secret_cleanup(account).await?;
            return Ok(SignOutOutcome {
                remote: RemoteSignOut::NotSupported,
            });
        }
        self.forget_account(account).await
    }

    fn supports_persistent_access(&self) -> bool {
        self.secrets.supports_persistent_storage()
    }

    fn has_persistent_access(&self) -> bool {
        self.secrets.persists_writes()
    }

    async fn clear_pending_secret_cleanup(
        &mut self,
        account: &AccountRef,
    ) -> Result<(), AuthError> {
        let result = self.secrets.delete_persisted_all(account);
        if result.is_ok() {
            let _ = self.storage.delete_pending_secret_cleanup(account);
        }
        result.map_err(AuthError::from)
    }
}

fn pending_account() -> AccountRef {
    AccountRef {
        connection_id: ConnectionId(PENDING_ACCOUNT_CONNECTION.to_string()),
        user_id: PENDING_ACCOUNT_USER.to_string(),
    }
}

fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        })
}

fn map_secret_error(error: StorageError) -> AuthError {
    match error {
        StorageError::InvalidData => AuthError::new(AuthErrorCategory::SessionExpired),
        StorageError::Unavailable | StorageError::Io => AuthError::new(AuthErrorCategory::Internal),
    }
}

fn classify_unstructured_failure(
    status: StatusCode,
    extension: &str,
    probe: bool,
    body: &[u8],
) -> AuthErrorCategory {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => AuthErrorCategory::Unauthorized,
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED
            if extension == CALMCOLUMN_EXTENSION =>
        {
            AuthErrorCategory::MissingServiceExtension
        }
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED => {
            AuthErrorCategory::MissingAuthExtension
        }
        StatusCode::SERVICE_UNAVAILABLE if probe && body == b"Service Unavailable!" => {
            AuthErrorCategory::Unauthorized
        }
        StatusCode::SERVICE_UNAVAILABLE => AuthErrorCategory::NetworkFailure,
        _ => AuthErrorCategory::Internal,
    }
}

fn category_from_extension_error(code: &str) -> AuthErrorCategory {
    match code {
        "invalid_credentials" => AuthErrorCategory::InvalidCredentials,
        "invalid_grant" | "access_denied" | "denied" => AuthErrorCategory::Denied,
        "cancelled" => AuthErrorCategory::Cancelled,
        "account_unavailable" => AuthErrorCategory::AccountUnavailable,
        "unauthorized" => AuthErrorCategory::Unauthorized,
        "mfa_timeout" => AuthErrorCategory::MfaTimeout,
        "auth_options_changed" => AuthErrorCategory::AuthOptionsChanged,
        "invalid_request"
        | "invalid_client"
        | "unauthorized_client"
        | "unsupported_grant_type"
        | "unsupported" => AuthErrorCategory::Unsupported,
        "session_expired" => AuthErrorCategory::SessionExpired,
        "network_failure" => AuthErrorCategory::NetworkFailure,
        "unreachable" => AuthErrorCategory::Unreachable,
        _ => AuthErrorCategory::Internal,
    }
}

fn random_value() -> Result<String, AuthError> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn code_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn parse_callback(raw: &str) -> Result<CallbackParams, AuthError> {
    let url = Url::parse(raw).map_err(|_| AuthError::new(AuthErrorCategory::Denied))?;
    if url.scheme() != "dev.calmcolumn.reader"
        || url.host_str() != Some("auth")
        || url.path() != "/callback"
    {
        return Err(AuthError::new(AuthErrorCategory::Denied));
    }
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "code" => set_once(&mut code, value.into_owned())?,
            "state" => set_once(&mut state, value.into_owned())?,
            "error" => set_once(&mut error, value.into_owned())?,
            _ => {}
        }
    }
    if state.as_deref() == Some("") {
        return Err(AuthError::new(AuthErrorCategory::Denied));
    }
    Ok(CallbackParams { code, state, error })
}

fn set_once(slot: &mut Option<String>, value: String) -> Result<(), AuthError> {
    if slot.replace(value).is_some() {
        return Err(AuthError::new(AuthErrorCategory::Denied));
    }
    Ok(())
}

fn auth_options(mode: &Mode) -> Vec<AuthOption> {
    let option = match mode {
        Mode::Oidc { .. } => AuthOption {
            id: OptionId(OIDC_OPTION_ID.to_string()),
            kind: AuthOptionKind::Redirect,
            label: "Sign in with single sign-on".to_string(),
            help: Some("Continue to your identity provider to sign in.".to_string()),
            credential_fields: Vec::new(),
        },
        Mode::WebRedirect => AuthOption {
            id: OptionId(WEB_OPTION_ID.to_string()),
            kind: AuthOptionKind::Redirect,
            label: "Sign in with your reader".to_string(),
            help: Some("Continue in your browser to sign in.".to_string()),
            credential_fields: Vec::new(),
        },
        Mode::None => AuthOption {
            id: OptionId(NONE_OPTION_ID.to_string()),
            kind: AuthOptionKind::None,
            label: "Continue".to_string(),
            help: None,
            credential_fields: Vec::new(),
        },
    };
    vec![option]
}

fn option_id_for_mode(mode: &Mode) -> &'static str {
    match mode {
        Mode::Oidc { .. } => OIDC_OPTION_ID,
        Mode::WebRedirect => WEB_OPTION_ID,
        Mode::None => NONE_OPTION_ID,
    }
}

fn normalize_address(raw: &str) -> Result<(String, String), AuthError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut url =
        Url::parse(&with_scheme).map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    let mut display_url = url.clone();
    let display_path = display_url.path().trim_end_matches('/').to_string();
    if display_path.is_empty() {
        display_url.set_path("/");
    } else {
        display_url.set_path(&display_path);
    }
    let display_address = display_url.as_str().trim_end_matches('/').to_string();

    let path = url.path().trim_end_matches('/').to_string();
    let path_lower = path.to_ascii_lowercase();
    let base_path = if path_lower.ends_with("/api/misc.php") {
        path[..path.len() - "/api/misc.php".len()].to_string()
    } else if path_lower.ends_with("/i") {
        path[..path.len() - "/i".len()].to_string()
    } else {
        path
    };
    url.set_path(if base_path.is_empty() {
        "/"
    } else {
        &base_path
    });
    url.set_query(None);
    url.set_fragment(None);
    let base_url = url.as_str().trim_end_matches('/').to_string();
    Ok((base_url, display_address))
}

#[cfg(test)]
mod tests;
