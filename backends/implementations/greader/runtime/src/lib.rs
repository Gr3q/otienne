use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use greader_api::models;
use greader_api::{
    ApiError, AuthData, AuthInput, GReaderApi, GoogleAuth, GoogleAuthInput,
    models::{PostToken, StreamQuery},
};
use reqwest::{Client, StatusCode, Url};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    Unreachable,
    NetworkFailure,
    InvalidCredentials,
    AccountUnavailable,
    Unauthorized,
    SessionExpired,
    Unsupported,
    Internal,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for RuntimeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GReaderUser {
    pub user_id: String,
    pub user_name: String,
}

#[derive(Debug, Clone)]
pub struct AuthSession {
    pub session_ref: String,
    pub user: GReaderUser,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SessionMaterial {
    pub api_base: String,
    pub username: String,
    pub auth_token: String,
    pub post_token: Option<String>,
}

#[derive(Clone)]
struct SessionEntry {
    api: Arc<GReaderApi>,
    api_base: String,
}

struct RuntimeInner {
    client: Client,
    sessions: Mutex<HashMap<String, SessionEntry>>,
    sequence: AtomicU64,
}

#[derive(Clone)]
pub struct GReaderRuntime {
    inner: Arc<RuntimeInner>,
}

impl GReaderRuntime {
    /// Creates a runtime with its shared HTTP client.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot be initialised.
    pub fn new() -> Result<Self, RuntimeError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(format!("Otium/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| RuntimeError::Internal)?;
        Ok(Self {
            inner: Arc::new(RuntimeInner {
                client,
                sessions: Mutex::new(HashMap::new()),
                sequence: AtomicU64::new(0),
            }),
        })
    }

    /// Checks that a `GReader` API endpoint responds as available.
    ///
    /// # Errors
    ///
    /// Returns a mapped connectivity or availability error.
    pub async fn probe(&self, api_base: &str) -> Result<(), RuntimeError> {
        let response = self
            .inner
            .client
            .get(format!("{api_base}/reader/api/0/user-info"))
            .send()
            .await
            .map_err(|_| RuntimeError::Unreachable)?;
        match response.status() {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Ok(()),
            StatusCode::SERVICE_UNAVAILABLE => Err(RuntimeError::AccountUnavailable),
            StatusCode::NOT_FOUND => Err(RuntimeError::Unreachable),
            _ => Err(RuntimeError::Unsupported),
        }
    }

    /// Signs in through `GReader` client login and stores a token-only session client.
    ///
    /// # Errors
    ///
    /// Returns a mapped `GReader` authentication or network error.
    pub async fn login(
        &self,
        api_base: &str,
        username: &str,
        password: &str,
    ) -> Result<AuthSession, RuntimeError> {
        let url = Url::parse(api_base).map_err(|_| RuntimeError::Unreachable)?;
        let login_api = GReaderApi::new(url.clone(), AuthData::Uninitialized);
        let auth_input = AuthInput::Google(GoogleAuthInput {
            username: username.to_owned(),
            password: password.to_owned(),
        });
        let auth_data = login_api
            .login(&auth_input, &self.inner.client)
            .await
            .map_err(map_login_error)?;
        let AuthData::Google(google) = auth_data else {
            return Err(RuntimeError::Internal);
        };
        let token = google.auth_token.ok_or(RuntimeError::Internal)?;
        let api = GReaderApi::new(
            url,
            AuthData::Google(GoogleAuth {
                username: username.to_owned(),
                password: String::new(),
                auth_token: Some(token),
                post_token: None,
            }),
        );
        let user = api
            .user_info(&self.inner.client)
            .await
            .map_err(map_login_error)?;
        let session_ref = format!(
            "session-{}-{}",
            now_nanos(),
            self.inner.sequence.fetch_add(1, Ordering::Relaxed)
        );
        self.inner
            .sessions
            .lock()
            .map_err(|_| RuntimeError::Internal)?
            .insert(
                session_ref.clone(),
                SessionEntry {
                    api: Arc::new(api),
                    api_base: api_base.to_string(),
                },
            );
        Ok(AuthSession {
            session_ref,
            user: GReaderUser {
                user_id: user.user_id,
                user_name: user.user_name,
            },
        })
    }

    /// Exports token-only session material for local restoration without network access.
    ///
    /// # Errors
    ///
    /// Returns `SessionExpired` when the session is not active, or another mapped error.
    pub async fn export_session_material(
        &self,
        session_ref: &str,
    ) -> Result<SessionMaterial, RuntimeError> {
        let (api, api_base) = self.session_entry(session_ref)?;
        match api.get_auth_data().await {
            AuthData::Google(google) => {
                let auth_token = google.auth_token.ok_or(RuntimeError::SessionExpired)?;
                Ok(SessionMaterial {
                    api_base,
                    username: google.username,
                    auth_token,
                    post_token: google.post_token.map(|token| token.token),
                })
            }
            _ => Err(RuntimeError::Internal),
        }
    }

    /// Imports token-only session material locally without contacting the backend.
    ///
    /// # Errors
    ///
    /// Returns `Internal` when the material is invalid or cannot be stored.
    pub fn import_session(
        &self,
        session_ref: String,
        material: SessionMaterial,
    ) -> Result<(), RuntimeError> {
        let url = Url::parse(&material.api_base).map_err(|_| RuntimeError::Internal)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || material.username.is_empty()
            || material.auth_token.is_empty()
        {
            return Err(RuntimeError::Internal);
        }
        let post_token = material.post_token.as_deref().map(PostToken::new);
        let api = GReaderApi::new(
            url,
            AuthData::Google(GoogleAuth {
                username: material.username,
                password: String::new(),
                auth_token: Some(material.auth_token),
                post_token,
            }),
        );
        self.inner
            .sessions
            .lock()
            .map_err(|_| RuntimeError::Internal)?
            .insert(
                session_ref,
                SessionEntry {
                    api: Arc::new(api),
                    api_base: material.api_base,
                },
            );
        Ok(())
    }

    /// Validates a stored session against the `GReader` user-info endpoint.
    ///
    /// # Errors
    ///
    /// Returns `SessionExpired` when the session is no longer accepted, or another mapped error.
    pub async fn validate_session(&self, session_ref: &str) -> Result<GReaderUser, RuntimeError> {
        let api = self.session(session_ref)?;
        let user = api
            .user_info(&self.inner.client)
            .await
            .map_err(map_session_error)?;
        Ok(GReaderUser {
            user_id: user.user_id,
            user_name: user.user_name,
        })
    }

    /// Returns a data-only client for an active session.
    ///
    /// # Errors
    ///
    /// Returns `SessionExpired` when the session is not active.
    pub fn data_client(&self, session_ref: &str) -> Result<DataClient, RuntimeError> {
        let api = self.session(session_ref)?;
        Ok(DataClient {
            api,
            client: self.inner.client.clone(),
        })
    }

    /// Clears session material and invalidates existing data clients.
    pub async fn clear_session(&self, session_ref: &str) {
        let removed = if let Ok(mut sessions) = self.inner.sessions.lock() {
            sessions.remove(session_ref)
        } else {
            None
        };
        if let Some(entry) = removed {
            entry.api.set_auth_data(AuthData::Uninitialized).await;
        }
    }

    fn session_entry(&self, session_ref: &str) -> Result<(GReaderApi, String), RuntimeError> {
        let sessions = self
            .inner
            .sessions
            .lock()
            .map_err(|_| RuntimeError::Internal)?;
        let entry = sessions
            .get(session_ref)
            .ok_or(RuntimeError::SessionExpired)?;
        Ok(((*entry.api).clone(), entry.api_base.clone()))
    }

    fn session(&self, session_ref: &str) -> Result<GReaderApi, RuntimeError> {
        let sessions = self
            .inner
            .sessions
            .lock()
            .map_err(|_| RuntimeError::Internal)?;
        let entry = sessions
            .get(session_ref)
            .ok_or(RuntimeError::SessionExpired)?;
        Ok((*entry.api).clone())
    }
}

#[derive(Clone)]
pub struct DataClient {
    api: GReaderApi,
    client: Client,
}

impl DataClient {
    /// Returns account information for the session.
    ///
    /// # Errors
    ///
    /// Returns a mapped `GReader` data or session error.
    pub async fn user_info(&self) -> Result<models::User, RuntimeError> {
        self.api
            .user_info(&self.client)
            .await
            .map_err(map_session_error)
    }

    /// Returns `GReader` subscriptions.
    ///
    /// # Errors
    ///
    /// Returns a mapped `GReader` data or session error.
    pub async fn subscription_list(&self) -> Result<models::Feeds, RuntimeError> {
        self.api
            .subscription_list(&self.client)
            .await
            .map_err(map_session_error)
    }

    /// Returns a `GReader` stream page.
    ///
    /// # Errors
    ///
    /// Returns a mapped `GReader` data or session error.
    pub async fn stream_contents(
        &self,
        query: &StreamQuery<'_>,
    ) -> Result<models::Stream, RuntimeError> {
        self.api
            .stream_contents(query, &self.client)
            .await
            .map_err(map_session_error)
    }
}

fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        })
}

fn map_status(status: StatusCode) -> RuntimeError {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => RuntimeError::SessionExpired,
        StatusCode::SERVICE_UNAVAILABLE => RuntimeError::AccountUnavailable,
        StatusCode::NOT_FOUND => RuntimeError::Unsupported,
        _ => RuntimeError::Internal,
    }
}

fn map_http_error(error: &reqwest::Error) -> RuntimeError {
    if error.is_connect() || error.is_timeout() {
        RuntimeError::Unreachable
    } else {
        RuntimeError::NetworkFailure
    }
}

fn map_login_error(error: ApiError) -> RuntimeError {
    match error {
        ApiError::AccessDenied | ApiError::BadRequest | ApiError::NotLoggedIn => {
            RuntimeError::InvalidCredentials
        }
        ApiError::Http(error) => map_http_error(&error),
        ApiError::UnexpectedStatus { status, .. } => match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::BAD_REQUEST => {
                RuntimeError::InvalidCredentials
            }
            StatusCode::SERVICE_UNAVAILABLE => RuntimeError::AccountUnavailable,
            StatusCode::NOT_FOUND => RuntimeError::Unreachable,
            _ => RuntimeError::Unsupported,
        },
        _ => RuntimeError::Internal,
    }
}

fn map_session_error(error: ApiError) -> RuntimeError {
    match error {
        ApiError::AccessDenied
        | ApiError::TokenExpired
        | ApiError::NotLoggedIn
        | ApiError::BadRequest => RuntimeError::SessionExpired,
        ApiError::Http(error) => map_http_error(&error),
        ApiError::UnexpectedStatus { status, .. } => map_status(status),
        ApiError::ApiLimit => RuntimeError::Unauthorized,
        _ => RuntimeError::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    struct FakeServer {
        base_url: String,
    }

    impl FakeServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let address = listener.local_addr().expect("address");
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    handle(stream);
                }
            });
            Self {
                base_url: format!("http://{address}"),
            }
        }
    }

    fn handle(mut stream: std::net::TcpStream) {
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
        let response = if path.starts_with("/not-greader/") {
            (
                "200 OK",
                "text/html",
                "<!doctype html><title>Reader</title>".to_string(),
            )
        } else {
            match (method, path) {
                ("GET", "/api/greader.php") => ("200 OK", "text/plain", "OK".to_string()),
                ("POST", "/api/greader.php/accounts/ClientLogin") => {
                    let values = parse_form(&body);
                    if values.get("Email").map(String::as_str) == Some("alice")
                        && values.get("Passwd").map(String::as_str) == Some("secret")
                    {
                        ("200 OK", "text/plain", "Auth=alice/token\n".to_string())
                    } else {
                        (
                            "401 Unauthorized",
                            "text/plain",
                            "Unauthorized!".to_string(),
                        )
                    }
                }
                ("GET", "/api/greader.php/reader/api/0/token") => {
                    ("200 OK", "text/plain", "post-token\n".to_string())
                }
                ("GET", "/api/greader.php/reader/api/0/user-info") => {
                    if headers.get("authorization").map(String::as_str)
                        == Some("GoogleLogin auth=alice/token")
                    {
                        (
                            "200 OK",
                            "application/json",
                            "{\"userId\":\"alice\",\"userName\":\"Alice\"}".to_string(),
                        )
                    } else {
                        (
                            "401 Unauthorized",
                            "text/plain",
                            "Unauthorized!".to_string(),
                        )
                    }
                }
                _ => ("404 Not Found", "text/plain", "Not found".to_string()),
            }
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

    #[tokio::test]
    async fn probe_rejects_pages_that_are_not_greader_endpoints() {
        let server = FakeServer::start();
        let runtime = GReaderRuntime::new().expect("runtime");
        let html = runtime
            .probe(&format!("{}/not-greader/api/greader.php", server.base_url))
            .await
            .expect_err("HTML page");
        assert_eq!(html, RuntimeError::Unsupported);
        let missing = runtime
            .probe(&format!("{}/missing/api/greader.php", server.base_url))
            .await
            .expect_err("missing endpoint");
        assert_eq!(missing, RuntimeError::Unreachable);
    }

    #[tokio::test]
    async fn data_client_reads_identity_and_is_invalidated_on_clear() {
        let server = FakeServer::start();
        let runtime = GReaderRuntime::new().expect("runtime");
        let api_base = format!("{}/api/greader.php", server.base_url);
        runtime.probe(&api_base).await.expect("probe");
        let session = runtime
            .login(&api_base, "alice", "secret")
            .await
            .expect("login");
        let adapter_runtime = runtime.clone();
        let client = adapter_runtime
            .data_client(&session.session_ref)
            .expect("data client");
        let user = client.user_info().await.expect("user info");
        assert_eq!(user.user_id, "alice");
        runtime.clear_session(&session.session_ref).await;
        let error = client.user_info().await.expect_err("cleared");
        assert_eq!(error, RuntimeError::SessionExpired);
        assert!(adapter_runtime.data_client(&session.session_ref).is_err());
    }

    #[tokio::test]
    async fn token_only_session_material_round_trips_without_password() {
        let server = FakeServer::start();
        let api_base = format!("{}/api/greader.php", server.base_url);
        let runtime = GReaderRuntime::new().expect("runtime");
        let session = runtime
            .login(&api_base, "alice", "secret")
            .await
            .expect("login");
        let material = runtime
            .export_session_material(&session.session_ref)
            .await
            .expect("export");
        assert_eq!(material.api_base, api_base);
        assert_eq!(material.username, "alice");
        assert_eq!(material.auth_token, "alice/token");

        let restored = GReaderRuntime::new().expect("restored runtime");
        restored
            .import_session(session.session_ref.clone(), material)
            .expect("import");
        let client = restored
            .data_client(&session.session_ref)
            .expect("restored data client");
        let user = client.user_info().await.expect("user info");
        assert_eq!(user.user_id, "alice");
    }

    #[tokio::test]
    async fn invalid_session_material_is_rejected_on_import() {
        let runtime = GReaderRuntime::new().expect("runtime");
        let error = runtime
            .import_session(
                "session".to_string(),
                SessionMaterial {
                    api_base: "not-a-url".to_string(),
                    username: "alice".to_string(),
                    auth_token: "token".to_string(),
                    post_token: None,
                },
            )
            .expect_err("invalid material");
        assert_eq!(error, RuntimeError::Internal);
    }
}
