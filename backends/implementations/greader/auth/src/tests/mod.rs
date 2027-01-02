use super::*;
use calmcolumn_reader_core::{
    AccountSelection, AppStorage, AuthCoordinator, ConnectionDraft, KeyringSecretStore,
    PendingSecretCleanup, PlatformStoreAvailability, SecretStore, SessionSecretStore,
    SqliteAppStorage, ValidationStatus, secret_store_or_session, secret_store_or_session_with,
    secret_store_with_platform,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};
struct FakeState {
    tokens: Mutex<HashSet<String>>,
    login_attempts: AtomicU64,
    fail_logins: AtomicBool,
    fail_validation: AtomicBool,
}
struct FakeGreader {
    _server: MockServer,
    base_url: String,
    state: Arc<FakeState>,
}
impl FakeGreader {
    async fn start() -> Self {
        let server = MockServer::start().await;
        let state = Arc::new(FakeState {
            tokens: Mutex::new(HashSet::new()),
            login_attempts: AtomicU64::new(0),
            fail_logins: AtomicBool::new(false),
            fail_validation: AtomicBool::new(false),
        });
        Mock::given(method("GET"))
            .and(path("/api/greader.php"))
            .respond_with(text_response(200, "OK"))
            .mount(&server)
            .await;
        let login_state = Arc::clone(&state);
        Mock::given(method("POST"))
            .and(path("/api/greader.php/accounts/ClientLogin"))
            .respond_with(move |request: &Request| login_response(&login_state, request))
            .mount(&server)
            .await;
        let token_state = Arc::clone(&state);
        Mock::given(method("GET"))
            .and(path("/api/greader.php/reader/api/0/token"))
            .respond_with(move |request: &Request| {
                if authorization_valid(&token_state, request) {
                    text_response(200, "post-token\n")
                } else {
                    text_response(401, "Unauthorized!")
                }
            })
            .mount(&server)
            .await;
        let user_info_state = Arc::clone(&state);
        Mock::given(method("GET"))
            .and(path("/api/greader.php/reader/api/0/user-info"))
            .respond_with(move |request: &Request| user_info_response(&user_info_state, request))
            .mount(&server)
            .await;
        Mock::given(any())
            .respond_with(text_response(401, "Unauthorized!"))
            .with_priority(10)
            .mount(&server)
            .await;
        let base_url = server.uri();
        Self {
            _server: server,
            base_url,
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
    let token = format!(
        "token-{}",
        state.login_attempts.fetch_add(1, Ordering::SeqCst)
    );
    state.tokens.lock().expect("tokens").insert(token.clone());
    token
}
fn authorization_valid(state: &FakeState, request: &Request) -> bool {
    let Some(header) = request
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
    else {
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
fn login_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.fail_logins.load(Ordering::SeqCst) {
        return text_response(503, "Unavailable");
    }
    let body = String::from_utf8_lossy(&request.body);
    let values = parse_form(&body);
    if values.get("Email").map(String::as_str) == Some("alice")
        && values.get("Passwd").map(String::as_str) == Some("secret")
    {
        let token = issue_token(state);
        text_response(
            200,
            format!("SID=alice/{token}\nLSID=null\nAuth=alice/{token}\n"),
        )
    } else {
        text_response(401, "Unauthorized!")
    }
}
fn user_info_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.fail_validation.load(Ordering::SeqCst) {
        return text_response(503, "Unavailable");
    }
    if authorization_valid(state, request) {
        json_response(
            200,
            "{\"userId\":\"alice\",\"userName\":\"Alice\",\"userEmail\":\"alice@example.net\"}",
        )
    } else {
        text_response(401, "Unauthorized!")
    }
}
fn text_response(status: u16, body: impl Into<String>) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_string(body)
}
fn json_response(status: u16, body: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_raw(body.as_bytes().to_vec(), "application/json")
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
fn gated_platform_store(
    available: &Arc<AtomicBool>,
    store: Arc<keyring_core::CredentialStore>,
) -> Arc<dyn SecretStore> {
    let gate = Arc::clone(available);
    secret_store_with_platform(
        move || {
            if gate.load(Ordering::SeqCst) {
                PlatformStoreAvailability::Available(store.clone())
            } else {
                PlatformStoreAvailability::Unavailable
            }
        },
        &[],
    )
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
fn candidate(display_address: &str, api_base: &str) -> AddressCandidate {
    AddressCandidate {
        display_address: display_address.to_string(),
        api_base: api_base.to_string(),
    }
}
fn keyring_account_identifier(account: &AccountRef) -> String {
    format!(
        "{}:{}|{}",
        account.connection_id.0.len(),
        account.connection_id.0,
        account.user_id
    )
}
fn account_secret_entry(
    store: &Arc<keyring_core::CredentialStore>,
    account: &AccountRef,
) -> keyring_core::Entry {
    keyring_core::Entry::new_in_store(
        store,
        "dev.calmcolumn.reader",
        &keyring_account_identifier(account),
    )
    .expect("account secret entry")
}
fn corrupt_account_secret(store: &Arc<keyring_core::CredentialStore>, account: &AccountRef) {
    account_secret_entry(store, account)
        .set_secret(b"corrupt secret value")
        .expect("corrupt account secret");
}
fn fail_probe(store: &Arc<keyring_core::CredentialStore>) {
    let entry =
        keyring_core::Entry::new_in_store(store, "dev.calmcolumn.reader.probe", "capability")
            .expect("probe entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}
fn fail_account_entry(store: &Arc<keyring_core::CredentialStore>, account: &AccountRef) {
    let entry = account_secret_entry(store, account);
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}
async fn coordinator_sign_in(coordinator: &mut AuthCoordinator, model: &FakeGreader) -> Session {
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

mod accounts;
mod cleanup;
mod connection;
mod session;
mod sign_in;
