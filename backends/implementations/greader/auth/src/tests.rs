use super::*;
use otium_reader_core::{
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

#[tokio::test]
async fn credentials_are_owned_by_the_injected_secret_store() {
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    assert_eq!(provider.backend_kind(), BACKEND_KIND);
    assert_eq!(connection.auth_options.len(), 1);
    assert_eq!(connection.auth_options[0].kind, AuthOptionKind::Credentials);
    assert_eq!(
        connection.auth_options[0].help.as_deref(),
        Some("Use your reader's username and API password.")
    );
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
        address_candidates("https://reader.example/api/greader.php").expect("explicit endpoint"),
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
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
    let model = FakeGreader::start().await;
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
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
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = provider_with_secrets(Arc::clone(&fallback));

    let fallback_session = sign_in(&mut second, &model).await;
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials")
            .is_some()
    );
    assert!(!fallback.persists_writes());
    available.store(true, Ordering::SeqCst);
    second
        .sign_out(&fallback_session)
        .await
        .expect("sign out fallback session");
    assert_eq!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials cleared"),
        None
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
        "dev.otium.reader",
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
    let entry = keyring_core::Entry::new_in_store(store, "dev.otium.reader.probe", "capability")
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

#[tokio::test]
async fn coordinator_restores_active_account_with_persistent_store_across_restart() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let secrets = persistent_secrets();
    let mut first = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&secrets))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    drop(first);

    let mut second = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&secrets))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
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
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("third coordinator");
    third.restore_active_account().await;
    assert!(third.snapshot().active_session.is_none());
}

#[tokio::test]
async fn selecting_account_activates_stored_session_when_validation_server_unavailable() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let secrets = persistent_secrets();
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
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
            session: session.clone(),
            validation: ValidationStatus::Deferred,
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
}

#[tokio::test]
async fn unavailable_os_store_on_launch_and_selection_preserves_stored_access() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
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
}

#[tokio::test]
async fn session_only_fallback_sign_in_and_use_still_works() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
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
}

#[tokio::test]
async fn session_only_restart_requires_sign_in_and_completes_cleanup() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let fallback = secret_store_or_session_with(|| None);
    let mut first = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");
    drop(first);

    let fallback = secret_store_or_session_with(|| None);
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("restart coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("resolved pending cleanup")
            .len(),
        0
    );
    assert_eq!(
        second
            .select_account(&account)
            .await
            .expect("select account"),
        AccountSelection::SignInRequired
    );
    assert!(second.snapshot().active_session.is_none());
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued cleanup")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(!second.snapshot().accounts[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued sign-out cleanup")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    let outcome = second
        .forget_account(&account_ref(&session))
        .await
        .expect("remove account");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert_eq!(second.snapshot().accounts.len(), 0);
    assert_eq!(storage.load_accounts().expect("stored accounts").len(), 0);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued removal cleanup")
            .len(),
        0
    );
}

#[tokio::test]
async fn session_only_restart_marks_all_saved_accounts_sign_in_required() {
    let model_one = FakeGreader::start().await;
    let model_two = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let fallback = secret_store_or_session_with(|| None);
    let mut first = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("first coordinator");
    let first_session = coordinator_sign_in(&mut first, &model_one).await;
    let second_session = coordinator_sign_in(&mut first, &model_two).await;
    let first_account = account_ref(&first_session);
    let second_account = account_ref(&second_session);
    assert_ne!(first_account, second_account);
    assert_eq!(first.snapshot().accounts.len(), 2);
    storage
        .set_preference(&first_account, "show_read.feed", &serde_json::json!(true))
        .expect("first preference");
    storage
        .set_preference(&second_account, "show_read.feed", &serde_json::json!(false))
        .expect("second preference");
    drop(first);

    let fallback = secret_store_or_session_with(|| None);
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("restart coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 2);
    assert!(
        snapshot
            .accounts
            .iter()
            .all(|saved| !saved.has_stored_access)
    );
    let stored = storage.load_accounts().expect("stored accounts");
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|saved| !saved.has_stored_access));
    assert_eq!(
        storage
            .load_preferences(&first_account)
            .expect("first preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        storage
            .load_preferences(&second_account)
            .expect("second preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(false))
    );
    assert_eq!(
        second
            .select_account(&first_account)
            .await
            .expect("select inactive account"),
        AccountSelection::SignInRequired
    );
    assert_eq!(
        second
            .select_account(&second_account)
            .await
            .expect("select active account"),
        AccountSelection::SignInRequired
    );
    assert!(second.snapshot().active_session.is_none());
}

#[tokio::test]
async fn unavailable_platform_store_recovers_for_selection_without_restart() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback coordinator");
    second.restore_active_account().await;
    assert!(second.snapshot().active_session.is_none());
    assert!(second.snapshot().accounts[0].has_stored_access);
    let error = second
        .select_account(&account)
        .await
        .expect_err("unavailable store selection");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert!(second.snapshot().accounts[0].has_stored_access);

    available.store(true, Ordering::SeqCst);
    assert_eq!(
        second
            .select_account(&account)
            .await
            .expect("recovered selection"),
        AccountSelection::Active {
            session: session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    assert_eq!(second.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn unavailable_platform_store_recovers_for_sign_in_without_restart() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut coordinator =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&fallback))], storage.clone())
            .expect("fallback coordinator");
    let first_session = coordinator_sign_in(&mut coordinator, &model).await;
    let account = account_ref(&first_session);
    assert!(!fallback.persists_writes());
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");

    available.store(true, Ordering::SeqCst);
    let second_session = coordinator_sign_in(&mut coordinator, &model).await;
    assert!(fallback.persists_writes());
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
    let platform = KeyringSecretStore::open(store.clone()).expect("open platform store");
    assert!(
        platform
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("persistent credentials")
            .is_some()
    );
    assert!(
        platform
            .read(&account, SESSION_SECRET_KEY)
            .expect("persistent session")
            .is_some()
    );
    drop(coordinator);

    let persistent = Arc::new(KeyringSecretStore::open(store).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let mut restarted = AuthCoordinator::new(vec![boxed_provider(persistent)], storage.clone())
        .expect("restart coordinator");
    restarted.restore_active_account().await;
    assert_eq!(restarted.snapshot().active_session, Some(second_session));
}

#[tokio::test]
async fn pending_cleanup_preserves_active_fallback_session() {
    let model = FakeGreader::start().await;
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let mut first = provider_with_secrets(Arc::clone(&persistent));
    let old_session = sign_in(&mut first, &model).await;
    let account = account_ref(&old_session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = provider_with_secrets(Arc::clone(&fallback));
    let active_session = sign_in(&mut second, &model).await;
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials")
            .is_some()
    );
    assert!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old persistent credentials")
            .is_some()
    );

    available.store(true, Ordering::SeqCst);
    second
        .clear_pending_secret_cleanup(&account)
        .await
        .expect("persistent cleanup");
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
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("preserved fallback credentials")
            .is_some()
    );
    assert!(
        fallback
            .read(&account, SESSION_SECRET_KEY)
            .expect("preserved fallback session")
            .is_some()
    );
    let validated = second
        .validate_session(&active_session)
        .await
        .expect("active fallback session preserved");
    assert_eq!(validated.session_ref, active_session.session_ref);
}

#[tokio::test]
async fn corrupt_stored_secret_requires_sign_in_on_launch_and_selection() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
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
}

#[tokio::test]
async fn corrupt_saved_credentials_on_rejected_session_requires_sign_in() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);
    model.expire();
    secrets
        .write(&account, CREDENTIALS_SECRET_KEY, b"corrupt credentials")
        .expect("corrupt credentials");

    let mut second =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("second coordinator");
    second.restore_active_account().await;
    assert_eq!(second.snapshot().active_session, Some(session.clone()));
    let error = second
        .validate_session(&session)
        .await
        .expect_err("rejected session with damaged credentials");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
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
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    assert_eq!(model.login_count(), 2);
    assert_eq!(session.identity.user_id, "alice");
}

#[tokio::test]
async fn removing_account_while_os_store_unavailable_retries_cleanup_later() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store.clone()));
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

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store));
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
}

#[tokio::test]
async fn selecting_sign_in_needed_account_does_not_restore_stale_os_store_session() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;

    let mut first = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&persistent))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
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

    fail_probe(&store);
    let fallback = secret_store_or_session(Some(store.clone()));
    let mut second = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&fallback))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("fallback coordinator");
    second.restore_active_account().await;
    let fallback_session = coordinator_sign_in(&mut second, &model).await;
    assert_eq!(model.login_count(), 2);
    fail_account_entry(&store, &account);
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
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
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
}

#[tokio::test]
async fn pending_cleanup_survives_fallback_sign_in_and_clears_old_secrets_on_recovery() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("cleanup coordinator");
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials")
            .is_some()
    );
    drop(second);

    let fallback = gated_platform_store(&available, store.clone());
    let mut third = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback coordinator");
    let new_session = coordinator_sign_in(&mut third, &model).await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup preserved")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials remain")
            .is_some()
    );
    let validated = third
        .validate_session(&new_session)
        .await
        .expect("session-only session");
    assert_eq!(validated.identity.user_id, "alice");
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("recovered coordinator");
    fourth.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup cleared")
            .len(),
        0
    );
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials cleared"),
        None
    );
    assert_eq!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("old session cleared"),
        None
    );
    assert!(fourth.snapshot().active_session.is_none());
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
}

#[tokio::test]
async fn persistent_sign_in_resolves_pending_cleanup_without_deleting_new_access() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store.clone()));
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("cleanup coordinator");
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    drop(second);

    let mut third =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("persistent coordinator");
    let new_session = coordinator_sign_in(&mut third, &model).await;
    assert_ne!(new_session.session_ref, session.session_ref);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("new credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("new session")
            .is_some()
    );
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("restart coordinator");
    fourth.restore_active_account().await;
    assert_eq!(fourth.snapshot().active_session, Some(new_session));
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("new credentials kept")
            .is_some()
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no pending cleanup")
            .len(),
        0
    );
}

#[tokio::test]
async fn supported_platform_open_failure_preserves_access_and_retries_cleanup() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("open-failure coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(snapshot.accounts[0].has_stored_access);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    let error = second
        .select_account(&account)
        .await
        .expect_err("open failure preserves access");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("stored credentials")
            .is_some()
    );

    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    second.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("still pending")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials remain")
            .is_some()
    );

    available.store(true, Ordering::SeqCst);
    second.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleanup resolved")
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
}
