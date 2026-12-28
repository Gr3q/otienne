use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use otienne_reader_core::{
    AttemptId, AuthError, AuthErrorCategory, AuthOption, AuthOptionKind, AuthProvider, AuthStep,
    Connection, ConnectionDraft, ConnectionId, CredentialField, CredentialValues, OptionId,
    RedirectResult, RemoteSignOut, Session, SessionRef, SignOutOutcome, UserIdentity,
};
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::Deserialize;

const BACKEND_KIND: &str = "greader";
const USERNAME_FIELD: &str = "username";
const API_PASSWORD_FIELD: &str = "api_password";
const API_OPTION_ID: &str = "greader-api-password";

#[derive(Debug, Clone)]
struct ConnectionState {
    api_base: String,
}

#[derive(Debug, Clone)]
struct StoredSession {
    connection_id: ConnectionId,
    identity: UserIdentity,
    api_base: String,
    token: String,
    created: u64,
}

enum AttemptState {
    Credentials {
        connection_id: ConnectionId,
        fields: Vec<CredentialField>,
    },
}

pub struct GreaderAuthProvider {
    client: Client,
    connections: HashMap<ConnectionId, ConnectionState>,
    attempts: HashMap<AttemptId, AttemptState>,
    sessions: Arc<Mutex<HashMap<SessionRef, StoredSession>>>,
    sequence: u64,
    created: u64,
}

impl GreaderAuthProvider {
    /// Creates a provider with in-memory session storage.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot be initialised.
    pub fn new() -> Result<Self, AuthError> {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(15))
            .user_agent(format!("Otienne/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        Ok(Self {
            client,
            connections: HashMap::new(),
            attempts: HashMap::new(),
            sessions: Arc::new(Mutex::new(HashMap::new())),
            sequence: 0,
            created: now_nanos(),
        })
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.sequence = self.sequence.wrapping_add(1);
        format!("{prefix}-{}-{}", self.created, self.sequence)
    }

    fn fetch_identity(&self, api_base: &str, auth_token: &str) -> Result<UserIdentity, AuthError> {
        let url = format!("{api_base}/reader/api/0/user-info");
        let response = self
            .client
            .get(url)
            .header("Authorization", format!("GoogleLogin auth={auth_token}"))
            .send()
            .map_err(|_| AuthError::new(AuthErrorCategory::NetworkFailure))?;
        match response.status() {
            status if status.is_success() => {
                let info: UserInfo = response
                    .json()
                    .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
                Ok(UserIdentity {
                    user_id: info.user_id.clone(),
                    display_name: Some(info.user_name.unwrap_or_else(|| info.user_id.clone())),
                    username: Some(info.user_id),
                    avatar: None,
                })
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                Err(AuthError::new(AuthErrorCategory::InvalidCredentials))
            }
            StatusCode::SERVICE_UNAVAILABLE => {
                Err(AuthError::new(AuthErrorCategory::AccountUnavailable))
            }
            _ => Err(AuthError::new(AuthErrorCategory::Unsupported)),
        }
    }

    fn store_session(
        &mut self,
        connection_id: ConnectionId,
        api_base: String,
        identity: UserIdentity,
        token: String,
    ) -> Result<Session, AuthError> {
        let session_ref = SessionRef(self.next_id("session"));
        let stored = StoredSession {
            connection_id: connection_id.clone(),
            identity: identity.clone(),
            api_base,
            token,
            created: now_nanos(),
        };
        self.sessions
            .lock()
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?
            .insert(session_ref.clone(), stored);
        Ok(Session {
            session_ref,
            connection_id,
            identity,
        })
    }

    fn lookup_session(&self, session_ref: &SessionRef) -> Result<Option<StoredSession>, AuthError> {
        Ok(self
            .sessions
            .lock()
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?
            .get(session_ref)
            .cloned())
    }

    fn remove_session(&self, session_ref: &SessionRef) {
        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.remove(session_ref);
        }
    }
}

impl AuthProvider for GreaderAuthProvider {
    fn describe_connection(&mut self, draft: ConnectionDraft) -> Result<Connection, AuthError> {
        if draft.backend_kind != BACKEND_KIND {
            return Err(AuthError::new(AuthErrorCategory::Unsupported));
        }
        let raw_address = draft
            .server_address
            .as_deref()
            .ok_or_else(|| AuthError::new(AuthErrorCategory::Unreachable))?;
        let (display_address, api_base) = normalize_address(raw_address)?;

        let response = self
            .client
            .get(&api_base)
            .send()
            .map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?;
        match response.status() {
            status if status.is_success() => {}
            StatusCode::SERVICE_UNAVAILABLE => {
                return Err(AuthError::new(AuthErrorCategory::AccountUnavailable));
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AuthError::new(AuthErrorCategory::Unauthorized));
            }
            StatusCode::NOT_FOUND => {
                return Err(AuthError::new(AuthErrorCategory::Unreachable));
            }
            _ => return Err(AuthError::new(AuthErrorCategory::Unsupported)),
        }

        let id = ConnectionId(format!("{BACKEND_KIND}:{api_base}"));
        self.connections
            .insert(id.clone(), ConnectionState { api_base });
        Ok(Connection {
            id,
            display_address,
            auth_options: vec![api_password_option()],
        })
    }

    fn begin_auth(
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

    fn submit_credentials(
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

        let login_url = format!("{}/accounts/ClientLogin", connection.api_base);
        let response = self
            .client
            .post(login_url)
            .form(&[("Email", username), ("Passwd", api_password)])
            .send()
            .map_err(|_| AuthError::new(AuthErrorCategory::NetworkFailure))?;
        match response.status() {
            status if status.is_success() => {}
            StatusCode::UNAUTHORIZED | StatusCode::BAD_REQUEST | StatusCode::FORBIDDEN => {
                return Err(AuthError::new(AuthErrorCategory::InvalidCredentials));
            }
            StatusCode::SERVICE_UNAVAILABLE => {
                return Err(AuthError::new(AuthErrorCategory::AccountUnavailable));
            }
            _ => return Err(AuthError::new(AuthErrorCategory::Unsupported)),
        }
        let body = response
            .text()
            .map_err(|_| AuthError::new(AuthErrorCategory::NetworkFailure))?;
        let auth_token =
            parse_auth_token(&body).ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))?;
        let identity = self.fetch_identity(&connection.api_base, &auth_token)?;
        let session =
            self.store_session(connection_id, connection.api_base, identity, auth_token)?;
        Ok(AuthStep::Completed { session })
    }

    fn submit_redirect_result(
        &mut self,
        _attempt_id: &AttemptId,
        _result: RedirectResult,
    ) -> Result<AuthStep, AuthError> {
        Err(AuthError::new(AuthErrorCategory::Unsupported))
    }

    fn cancel_auth(&mut self, attempt_id: &AttemptId) -> Result<AuthStep, AuthError> {
        self.attempts.remove(attempt_id);
        Ok(AuthStep::Cancelled {
            attempt_id: attempt_id.clone(),
        })
    }

    fn restore_session(
        &mut self,
        connection_id: &ConnectionId,
    ) -> Result<Option<Session>, AuthError> {
        let sessions = self
            .sessions
            .lock()
            .map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
        let Some((session_ref, stored)) = sessions
            .iter()
            .filter(|(_, stored)| stored.connection_id == *connection_id)
            .max_by_key(|(_, stored)| stored.created)
        else {
            return Ok(None);
        };
        Ok(Some(Session {
            session_ref: session_ref.clone(),
            connection_id: stored.connection_id.clone(),
            identity: stored.identity.clone(),
        }))
    }

    fn validate_session(&mut self, session: &Session) -> Result<Session, AuthError> {
        let Some(stored) = self.lookup_session(&session.session_ref)? else {
            return Err(AuthError::new(AuthErrorCategory::SessionExpired));
        };
        let result = self
            .fetch_identity(&stored.api_base, &stored.token)
            .map_err(|error| match error.category {
                AuthErrorCategory::InvalidCredentials => {
                    AuthError::new(AuthErrorCategory::SessionExpired)
                }
                _ => error,
            });
        match result {
            Ok(identity) => {
                let session_out = Session {
                    session_ref: session.session_ref.clone(),
                    connection_id: stored.connection_id,
                    identity: identity.clone(),
                };
                if let Ok(mut sessions) = self.sessions.lock()
                    && let Some(entry) = sessions.get_mut(&session.session_ref)
                {
                    entry.identity = identity;
                }
                Ok(session_out)
            }
            Err(error) => {
                if error.category == AuthErrorCategory::SessionExpired {
                    self.remove_session(&session.session_ref);
                }
                Err(error)
            }
        }
    }

    fn sign_out(&mut self, session: &Session) -> SignOutOutcome {
        self.remove_session(&session.session_ref);
        SignOutOutcome {
            remote: RemoteSignOut::NotSupported,
        }
    }
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    #[serde(rename = "userId")]
    user_id: String,
    #[serde(rename = "userName")]
    user_name: Option<String>,
}

fn now_nanos() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        })
}

fn normalize_address(raw: &str) -> Result<(String, String), AuthError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    let url =
        reqwest::Url::parse(trimmed).map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(AuthError::new(AuthErrorCategory::Unreachable));
    }
    let mut normalized = url.to_string();
    while normalized.ends_with('/') {
        normalized.pop();
    }
    let path = url.path().to_ascii_lowercase();
    let is_endpoint = std::path::Path::new(&path)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("php"));
    let api_base = if is_endpoint {
        normalized.clone()
    } else {
        format!("{normalized}/api/greader.php")
    };
    Ok((normalized, api_base))
}

fn parse_auth_token(body: &str) -> Option<String> {
    body.lines().find_map(|line| {
        line.strip_prefix("Auth=")
            .or_else(|| line.strip_prefix("SID="))
            .map(str::trim)
            .filter(|value| !value.is_empty() && *value != "null")
            .map(str::to_owned)
    })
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
            help: Some("Enable API access in your reader and use its GReader API password from your profile.".to_string()),
            secret: true,
        },
    ]
}

fn api_password_option() -> AuthOption {
    AuthOption {
        id: OptionId(API_OPTION_ID.to_string()),
        kind: AuthOptionKind::Credentials,
        label: "Sign in with API password".to_string(),
        help: Some("Use your reader's username and GReader API password.".to_string()),
        credential_fields: api_password_fields(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    struct FakeGreader {
        base_url: String,
        expired: Arc<AtomicBool>,
    }

    impl FakeGreader {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake GReader");
            let address = listener.local_addr().expect("fake GReader address");
            let expired = Arc::new(AtomicBool::new(false));
            let worker_expired = Arc::clone(&expired);
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    handle_connection(stream, &worker_expired);
                }
            });
            Self {
                base_url: format!("http://{address}"),
                expired,
            }
        }

        fn expire(&self) {
            self.expired.store(true, Ordering::SeqCst);
        }
    }

    fn handle_connection(mut stream: std::net::TcpStream, expired: &AtomicBool) {
        let mut buffer = [0_u8; 8192];
        let Ok(read) = stream.read(&mut buffer) else {
            return;
        };
        let request = String::from_utf8_lossy(&buffer[..read]);
        let mut lines = request.lines();
        let request_line = lines.next().unwrap_or_default();
        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or_default();
        let path = parts.next().unwrap_or_default();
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
                let values = parse_form(&body);
                if values.get("Email").map(String::as_str) == Some("alice")
                    && values.get("Passwd").map(String::as_str) == Some("secret")
                {
                    (
                        "200 OK",
                        "text/plain",
                        "SID=alice/token\nLSID=null\nAuth=alice/token\n".to_string(),
                    )
                } else {
                    (
                        "401 Unauthorized",
                        "text/plain",
                        "Unauthorized!".to_string(),
                    )
                }
            }
            ("GET", "/api/greader.php/reader/api/0/user-info") => {
                if !expired.load(Ordering::SeqCst)
                    && headers.get("authorization").map(String::as_str)
                        == Some("GoogleLogin auth=alice/token")
                {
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

    fn draft(model: &FakeGreader) -> ConnectionDraft {
        ConnectionDraft {
            backend_kind: BACKEND_KIND.to_string(),
            server_address: Some(model.base_url.clone()),
        }
    }

    fn credential_values(username: &str, password: &str) -> CredentialValues {
        BTreeMap::from([
            (USERNAME_FIELD.to_string(), username.to_string()),
            (API_PASSWORD_FIELD.to_string(), password.to_string()),
        ])
    }

    #[test]
    fn credentials_sign_in_restore_validate_and_sign_out() {
        let model = FakeGreader::start();
        let mut provider = GreaderAuthProvider::new().expect("provider");
        let connection = provider
            .describe_connection(draft(&model))
            .expect("describe");
        assert_eq!(connection.auth_options.len(), 1);
        assert_eq!(connection.auth_options[0].kind, AuthOptionKind::Credentials);
        let option_id = connection.auth_options[0].id.clone();
        let attempt = provider
            .begin_auth(&connection.id, &option_id)
            .expect("begin");
        let AuthStep::CredentialsRequired { attempt_id, .. } = attempt else {
            panic!("expected credentials required");
        };
        let AuthStep::Completed { session } = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .expect("submit")
        else {
            panic!("expected completed");
        };
        assert_eq!(session.identity.user_id, "alice");
        let restored = provider
            .restore_session(&connection.id)
            .expect("restore")
            .expect("stored session");
        assert_eq!(restored.session_ref, session.session_ref);
        let validated = provider.validate_session(&restored).expect("validate");
        assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));
        let outcome = provider.sign_out(&validated);
        assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
        assert!(
            provider
                .restore_session(&connection.id)
                .expect("restore")
                .is_none()
        );
        let error = provider.validate_session(&validated).expect_err("expired");
        assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    }

    #[test]
    fn invalid_credentials_are_rejected_without_session() {
        let model = FakeGreader::start();
        let mut provider = GreaderAuthProvider::new().expect("provider");
        let connection = provider
            .describe_connection(draft(&model))
            .expect("describe");
        let option_id = connection.auth_options[0].id.clone();
        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        let error = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "wrong"))
            .expect_err("invalid");
        assert_eq!(error.category, AuthErrorCategory::InvalidCredentials);
        assert!(
            provider
                .restore_session(&connection.id)
                .expect("restore")
                .is_none()
        );
    }

    #[test]
    fn session_expiry_maps_to_session_expired_and_clears_stored_session() {
        let model = FakeGreader::start();
        let mut provider = GreaderAuthProvider::new().expect("provider");
        let connection = provider
            .describe_connection(draft(&model))
            .expect("describe");
        let option_id = connection.auth_options[0].id.clone();
        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        let AuthStep::Completed { session } = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .expect("submit")
        else {
            panic!("expected completed");
        };
        model.expire();
        let error = provider.validate_session(&session).expect_err("expired");
        assert_eq!(error.category, AuthErrorCategory::SessionExpired);
        assert!(
            provider
                .restore_session(&connection.id)
                .expect("restore")
                .is_none()
        );
    }

    #[test]
    fn cancel_is_idempotent_and_ends_attempt() {
        let model = FakeGreader::start();
        let mut provider = GreaderAuthProvider::new().expect("provider");
        let connection = provider
            .describe_connection(draft(&model))
            .expect("describe");
        let option_id = connection.auth_options[0].id.clone();
        let AuthStep::CredentialsRequired { attempt_id, .. } = provider
            .begin_auth(&connection.id, &option_id)
            .expect("begin")
        else {
            panic!("expected credentials required");
        };
        assert_eq!(
            provider.cancel_auth(&attempt_id).expect("cancel"),
            AuthStep::Cancelled {
                attempt_id: attempt_id.clone()
            }
        );
        let error = provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .expect_err("cancelled attempt");
        assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
    }

    #[test]
    fn stale_option_is_reported() {
        let model = FakeGreader::start();
        let mut provider = GreaderAuthProvider::new().expect("provider");
        let connection = provider
            .describe_connection(draft(&model))
            .expect("describe");
        let stale = OptionId("missing".to_string());
        let error = provider
            .begin_auth(&connection.id, &stale)
            .expect_err("stale");
        assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
    }
}
