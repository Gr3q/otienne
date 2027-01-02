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
            .user_agent(format!("CalmColumn/{}", env!("CARGO_PKG_VERSION")))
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
mod tests;
