use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use otium_reader_core::{SecretStore, SessionSecretStore, StorageError};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::*;

struct FakeState {
    base_url: String,
    auth_type: String,
    oidc: bool,
    valid_tokens: Mutex<HashMap<String, String>>,
    refresh_tokens: Mutex<HashMap<String, String>>,
    token_sequence: AtomicU64,
    refresh_calls: AtomicU64,
    validation_unavailable: AtomicBool,
    api_disabled: AtomicBool,
    otium_present: AtomicBool,
    client_auth_present: AtomicBool,
    last_oidc_exchange: Mutex<Option<BTreeMap<String, String>>>,
    last_code_exchange: Mutex<Option<BTreeMap<String, String>>>,
    sign_out_calls: AtomicU64,
}

struct FakeFreshRss {
    _server: MockServer,
    base_url: String,
    state: Arc<FakeState>,
}

impl FakeFreshRss {
    async fn start(auth_type: &str, oidc: bool) -> Self {
        let server = MockServer::start().await;
        let base_url = server.uri();
        let state = Arc::new(FakeState {
            base_url: base_url.clone(),
            auth_type: auth_type.to_string(),
            oidc,
            valid_tokens: Mutex::new(HashMap::new()),
            refresh_tokens: Mutex::new(HashMap::new()),
            token_sequence: AtomicU64::new(0),
            refresh_calls: AtomicU64::new(0),
            validation_unavailable: AtomicBool::new(false),
            api_disabled: AtomicBool::new(false),
            otium_present: AtomicBool::new(true),
            client_auth_present: AtomicBool::new(true),
            last_oidc_exchange: Mutex::new(None),
            last_code_exchange: Mutex::new(None),
            sign_out_calls: AtomicU64::new(0),
        });
        let responder_state = Arc::clone(&state);
        Mock::given(any())
            .respond_with(move |request: &Request| respond(&responder_state, request))
            .mount(&server)
            .await;
        Self {
            _server: server,
            base_url,
            state,
        }
    }

    fn expire_tokens(&self) {
        self.state.valid_tokens.lock().expect("tokens").clear();
        self.state
            .refresh_tokens
            .lock()
            .expect("refresh tokens")
            .clear();
    }

    fn expire_access_tokens(&self) {
        self.state.valid_tokens.lock().expect("tokens").clear();
    }

    fn refresh_calls(&self) -> u64 {
        self.state.refresh_calls.load(Ordering::SeqCst)
    }

    fn set_validation_unavailable(&self, unavailable: bool) {
        self.state
            .validation_unavailable
            .store(unavailable, Ordering::SeqCst);
    }

    fn set_api_disabled(&self, disabled: bool) {
        self.state.api_disabled.store(disabled, Ordering::SeqCst);
    }

    fn set_otium_present(&self, present: bool) {
        self.state.otium_present.store(present, Ordering::SeqCst);
    }

    fn set_client_auth_present(&self, present: bool) {
        self.state
            .client_auth_present
            .store(present, Ordering::SeqCst);
    }

    fn last_oidc_exchange(&self) -> BTreeMap<String, String> {
        self.state
            .last_oidc_exchange
            .lock()
            .expect("oidc exchange")
            .clone()
            .expect("recorded oidc exchange")
    }

    fn last_code_exchange(&self) -> BTreeMap<String, String> {
        self.state
            .last_code_exchange
            .lock()
            .expect("code exchange")
            .clone()
            .expect("recorded code exchange")
    }

    fn sign_out_calls(&self) -> u64 {
        self.state.sign_out_calls.load(Ordering::SeqCst)
    }
}

fn json_response(status: u16, body: &serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_raw(
        serde_json::to_vec(&body).expect("json body"),
        "application/json",
    )
}

fn parse_form(request: &Request) -> BTreeMap<String, String> {
    url::form_urlencoded::parse(&request.body)
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

fn respond(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.api_disabled.load(Ordering::SeqCst) {
        return ResponseTemplate::new(503).set_body_string("Service Unavailable!");
    }
    if request.url.path() != "/api/misc.php" {
        return json_response(404, &serde_json::json!({"error": "unsupported"}));
    }
    let query: BTreeMap<String, String> = request
        .url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    let extension = query.get("ext").map(String::as_str);
    let action = query.get("action").map_or("", String::as_str);
    match extension {
        Some("Otium") => {
            if !state.otium_present.load(Ordering::SeqCst) {
                return ResponseTemplate::new(404).set_body_string("Not Found!");
            }
            if action == "metadata" {
                return json_response(
                    200,
                    &serde_json::json!({
                        "protocol": 1,
                        "extension_version": "0.1.0",
                        "implemented": false,
                        "capabilities": [],
                    }),
                );
            }
            return json_response(501, &serde_json::json!({"error": "not_implemented"}));
        }
        Some("ClientAuth") => {
            if !state.client_auth_present.load(Ordering::SeqCst) {
                return ResponseTemplate::new(404).set_body_string("Not Found!");
            }
        }
        _ => return json_response(404, &serde_json::json!({"error": "unsupported"})),
    }
    match action {
        "metadata" => metadata_response(state),
        "token" => token_response(state, request),
        "userinfo" => userinfo_response(state, request),
        "revoke" => revoke_response(state, request),
        _ => json_response(404, &serde_json::json!({"error": "unsupported"})),
    }
}

fn metadata_response(state: &FakeState) -> ResponseTemplate {
    let oidc = state.oidc.then(|| {
        serde_json::json!({
            "authorization_endpoint": format!("{}/idp/authorize", state.base_url),
            "client_id": "otium-client",
            "scopes": ["openid", "profile"],
        })
    });
    json_response(
        200,
        &serde_json::json!({
            "protocol": 2,
            "extension_version": "0.1.0",
            "fresh_rss_version": "1.31.0",
            "auth_type": state.auth_type,
            "grant_types": [
                GRANT_AUTHORIZATION_CODE,
                GRANT_REFRESH_TOKEN,
                GRANT_OIDC,
                GRANT_NONE,
            ],
            "oidc": oidc,
        }),
    )
}

fn issue_token(state: &FakeState, username: &str) -> ResponseTemplate {
    let sequence = state.token_sequence.fetch_add(1, Ordering::SeqCst);
    let token = format!("token-{username}-{sequence}");
    let refresh_token = format!("refresh-{username}-{sequence}");
    state
        .valid_tokens
        .lock()
        .expect("tokens")
        .insert(token.clone(), username.to_string());
    state
        .refresh_tokens
        .lock()
        .expect("refresh tokens")
        .insert(refresh_token.clone(), username.to_string());
    json_response(
        200,
        &serde_json::json!({
            "access_token": token,
            "token_type": "Bearer",
            "expires_in": 3_600,
            "refresh_token": refresh_token,
        }),
    )
}

fn token_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    let form = parse_form(request);
    if form.get("client_id").map(String::as_str) != Some(CLIENT_ID) {
        return json_response(401, &serde_json::json!({"error": "invalid_client"}));
    }
    match form.get("grant_type").map(String::as_str) {
        Some(GRANT_NONE) => {
            if state.auth_type != "none" {
                return json_response(409, &serde_json::json!({"error": "auth_options_changed"}));
            }
            issue_token(state, "admin")
        }
        Some(GRANT_OIDC) => {
            if state.auth_type != "http_auth" || !state.oidc {
                return json_response(409, &serde_json::json!({"error": "auth_options_changed"}));
            }
            if form.get("code").map(String::as_str) != Some("oidc-code")
                || form.get("redirect_uri").map(String::as_str) != Some(REDIRECT_URI)
            {
                return json_response(401, &serde_json::json!({"error": "invalid_grant"}));
            }
            *state.last_oidc_exchange.lock().expect("oidc exchange") = Some(form);
            issue_token(state, "alice")
        }
        Some(GRANT_REFRESH_TOKEN) => {
            state.refresh_calls.fetch_add(1, Ordering::SeqCst);
            let refresh_token = form.get("refresh_token").map_or("", String::as_str);
            let username = state
                .refresh_tokens
                .lock()
                .expect("refresh tokens")
                .remove(refresh_token);
            let Some(username) = username else {
                return json_response(401, &serde_json::json!({"error": "invalid_grant"}));
            };
            issue_token(state, &username)
        }
        Some(GRANT_AUTHORIZATION_CODE) => {
            if form.get("code").map(String::as_str) != Some("web-code")
                || form.get("redirect_uri").map(String::as_str) != Some(REDIRECT_URI)
            {
                return json_response(401, &serde_json::json!({"error": "invalid_grant"}));
            }
            *state.last_code_exchange.lock().expect("code exchange") = Some(form);
            issue_token(state, "alice")
        }
        _ => json_response(400, &serde_json::json!({"error": "unsupported_grant_type"})),
    }
}

fn bearer_token(request: &Request) -> Option<String> {
    request
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::to_string)
}

fn userinfo_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.validation_unavailable.load(Ordering::SeqCst) {
        return json_response(502, &serde_json::json!({"error": "network_failure"}));
    }
    let username = bearer_token(request).and_then(|token| {
        state
            .valid_tokens
            .lock()
            .ok()
            .and_then(|tokens| tokens.get(&token).cloned())
    });
    let Some(username) = username else {
        return json_response(401, &serde_json::json!({"error": "session_expired"}));
    };
    let name = if username == "alice" {
        "Alice"
    } else {
        username.as_str()
    };
    json_response(
        200,
        &serde_json::json!({
            "sub": username,
            "preferred_username": username,
            "name": name,
        }),
    )
}

fn revoke_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    state.sign_out_calls.fetch_add(1, Ordering::SeqCst);
    if let Some(token) = bearer_token(request)
        && let Ok(mut tokens) = state.valid_tokens.lock()
    {
        tokens.remove(&token);
    }
    ResponseTemplate::new(204)
}

fn draft(model: &FakeFreshRss) -> BackendConnectionDraft {
    BackendConnectionDraft {
        profile: BACKEND_PROFILE.to_string(),
        server_address: Some(model.base_url.clone()),
    }
}

fn provider_with_secrets(secrets: Arc<dyn SecretStore>) -> FreshRssAuthProvider {
    FreshRssAuthProvider::new(secrets).expect("provider")
}

fn provider() -> (FreshRssAuthProvider, Arc<dyn SecretStore>) {
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    (provider_with_secrets(Arc::clone(&secrets)), secrets)
}

fn account_ref(session: &Session) -> AccountRef {
    AccountRef {
        connection_id: session.connection_id.clone(),
        user_id: session.identity.user_id.clone(),
    }
}

async fn sign_in_none(provider: &mut FreshRssAuthProvider, model: &FakeFreshRss) -> Session {
    let connection = provider
        .describe_connection(draft(model))
        .await
        .expect("describe");
    let AuthStep::Completed { session } = provider
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin none")
    else {
        panic!("expected completed");
    };
    session
}

#[tokio::test]
async fn form_connection_uses_freshrss_browser_redirect() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    assert_eq!(provider.backend_kind(), BACKEND_KIND);
    assert_eq!(
        connection.id.0,
        format!("{BACKEND_KIND}:{}", model.base_url)
    );
    assert_eq!(connection.display_address, model.base_url);
    assert_eq!(connection.auth_options.len(), 1);
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, WEB_OPTION_ID);

    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin form redirect")
    else {
        panic!("expected redirect required");
    };
    let handoff_url = Url::parse(&handoff.url).expect("handoff url");
    assert_eq!(handoff_url.path(), "/i/");
    let query: BTreeMap<String, String> = handoff_url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    assert_eq!(query.get("c").map(String::as_str), Some("ClientAuth"));
    assert_eq!(query.get("a").map(String::as_str), Some("authorize"));
    assert_eq!(query.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(query.get("client_id").map(String::as_str), Some(CLIENT_ID));
    assert_eq!(
        query.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    let state = query.get("state").expect("state");
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
}

#[tokio::test]
async fn none_auth_completes_without_input() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe none");
    assert_eq!(connection.auth_options[0].kind, AuthOptionKind::None);
    let AuthStep::Completed { session } = provider
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin none")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "admin");
    assert!(provider.validate_session(&session).await.is_ok());
}

#[tokio::test]
async fn oidc_redirects_directly_to_identity_provider_and_exchanges_code() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe oidc");
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, OIDC_OPTION_ID);
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin oidc")
    else {
        panic!("expected redirect required");
    };
    let handoff_url = Url::parse(&handoff.url).expect("handoff url");
    assert_eq!(handoff_url.path(), "/idp/authorize");
    let query: BTreeMap<String, String> = handoff_url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    assert_eq!(query.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(
        query.get("client_id").map(String::as_str),
        Some("otium-client")
    );
    assert_eq!(
        query.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    assert_eq!(
        query.get("scope").map(String::as_str),
        Some("openid profile")
    );
    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    let state = query.get("state").expect("state");
    let nonce = query.get("nonce").expect("nonce");
    let challenge = query.get("code_challenge").expect("challenge");
    let callback = format!("{REDIRECT_URI}?code=oidc-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    let exchange = model.last_oidc_exchange();
    assert_eq!(
        exchange.get("grant_type").map(String::as_str),
        Some(GRANT_OIDC)
    );
    assert_eq!(
        exchange.get("client_id").map(String::as_str),
        Some(CLIENT_ID)
    );
    assert_eq!(
        exchange.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    assert_eq!(
        exchange.get("nonce").map(String::as_str),
        Some(nonce.as_str())
    );
    let verifier = exchange.get("code_verifier").expect("verifier");
    assert_eq!(&code_challenge(verifier), challenge);
}

#[tokio::test]
async fn web_redirect_uses_freshrss_authorize_and_exchanges_code() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe web redirect");
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, WEB_OPTION_ID);
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin web redirect")
    else {
        panic!("expected redirect required");
    };
    let handoff_url = Url::parse(&handoff.url).expect("handoff url");
    assert_eq!(handoff_url.path(), "/i/");
    let query: BTreeMap<String, String> = handoff_url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    assert_eq!(query.get("c").map(String::as_str), Some("ClientAuth"));
    assert_eq!(query.get("a").map(String::as_str), Some("authorize"));
    assert_eq!(query.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(query.get("client_id").map(String::as_str), Some(CLIENT_ID));
    assert_eq!(
        query.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    let state = query.get("state").expect("state");
    let challenge = query.get("code_challenge").expect("challenge");
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    let exchange = model.last_code_exchange();
    assert_eq!(
        exchange.get("grant_type").map(String::as_str),
        Some(GRANT_AUTHORIZATION_CODE)
    );
    assert_eq!(
        exchange.get("client_id").map(String::as_str),
        Some(CLIENT_ID)
    );
    assert_eq!(
        exchange.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    let verifier = exchange.get("code_verifier").expect("verifier");
    assert_eq!(&code_challenge(verifier), challenge);
}

#[tokio::test]
async fn redirect_rejects_wrong_state_and_maps_denied_and_cancelled() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=oidc-code&state=wrong"),
            },
        )
        .await
        .expect_err("wrong state");
    assert_eq!(error.category, AuthErrorCategory::Denied);

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let AuthStep::Cancelled { .. } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Cancelled)
        .await
        .expect("cancel")
    else {
        panic!("expected cancelled");
    };

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Failed {
                category: AuthErrorCategory::Unreachable,
            },
        )
        .await
        .expect_err("failed handoff");
    assert_eq!(error.category, AuthErrorCategory::Unreachable);
}

#[tokio::test]
async fn offline_validation_preserves_access_and_expiry_clears_it() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    model.set_validation_unavailable(true);
    let error = provider
        .validate_session(&session)
        .await
        .expect_err("offline validation");
    assert_eq!(error.category, AuthErrorCategory::NetworkFailure);
    let mut restarted = provider_with_secrets(Arc::clone(&secrets));
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore offline")
            .is_some()
    );

    model.set_validation_unavailable(false);
    model.expire_tokens();
    let error = restarted
        .validate_session(&session)
        .await
        .expect_err("expired session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore after expiry")
            .is_none()
    );
}

#[tokio::test]
async fn forget_account_revokes_remote_session_and_clears_local_access() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let outcome = provider
        .forget_account(&account_ref(&session))
        .await
        .expect("forget");
    assert_eq!(outcome.remote, RemoteSignOut::Ended);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(
        provider
            .restore_session(&account_ref(&session))
            .await
            .expect("restore after forget")
            .is_none()
    );
}

#[tokio::test]
async fn connection_validation_rejects_missing_urls_profiles_and_extensions() {
    let model = FakeFreshRss::start("unknown", false).await;
    let (mut provider, _) = provider();
    assert_eq!(
        provider
            .describe_connection(BackendConnectionDraft {
                profile: "other".to_string(),
                server_address: Some(model.base_url.clone()),
            })
            .await
            .expect_err("profile")
            .category,
        AuthErrorCategory::Unsupported
    );
    assert_eq!(
        provider
            .describe_connection(BackendConnectionDraft {
                profile: BACKEND_PROFILE.to_string(),
                server_address: None,
            })
            .await
            .expect_err("missing address")
            .category,
        AuthErrorCategory::Unreachable
    );
    assert_eq!(
        provider
            .describe_connection(draft(&model))
            .await
            .expect_err("unknown auth type")
            .category,
        AuthErrorCategory::Unsupported
    );
}

#[tokio::test]
async fn normalized_connection_address_accepts_freshrss_i_paths() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some(format!("{}/i", model.base_url)),
        })
        .await
        .expect("describe i path");
    assert_eq!(
        connection.id.0,
        format!("{BACKEND_KIND}:{}", model.base_url)
    );
    assert_eq!(connection.display_address, format!("{}/i", model.base_url));
}

struct FailingWriteStore;

impl SecretStore for FailingWriteStore {
    fn read(&self, _account: &AccountRef, _key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        Ok(None)
    }

    fn write(&self, _account: &AccountRef, _key: &str, _value: &[u8]) -> Result<(), StorageError> {
        Err(StorageError::Unavailable)
    }

    fn delete(&self, _account: &AccountRef, _key: &str) -> Result<(), StorageError> {
        Ok(())
    }

    fn delete_all(&self, _account: &AccountRef) -> Result<(), StorageError> {
        Ok(())
    }

    fn delete_persisted_all(&self, _account: &AccountRef) -> Result<(), StorageError> {
        Ok(())
    }

    fn supports_persistent_storage(&self) -> bool {
        false
    }

    fn persists_writes(&self) -> bool {
        false
    }
}

#[tokio::test]
async fn disabled_freshrss_api_maps_to_unauthorized() {
    let model = FakeFreshRss::start("form", false).await;
    model.set_api_disabled(true);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("disabled api");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);
}

#[tokio::test]
async fn failed_session_save_revokes_issued_token() {
    let model = FakeFreshRss::start("none", false).await;
    let mut provider = provider_with_secrets(Arc::new(FailingWriteStore));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let error = provider
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect_err("save failure");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(model.state.valid_tokens.lock().expect("tokens").is_empty());
}
#[tokio::test]
async fn redirect_attempt_resumes_after_provider_restart() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let callback = format!("{REDIRECT_URI}?code=oidc-code&state={state}");

    let mut restarted = provider_with_secrets(secrets);
    let restored = restarted
        .restore_redirect_attempt(&attempt_id)
        .await
        .expect("restore")
        .expect("restored attempt");
    assert!(matches!(
        restored,
        AuthStep::RedirectRequired { attempt_id: ref id, .. } if *id == attempt_id
    ));
    let AuthStep::Completed { session } = restarted
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("submit callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    assert!(
        restarted
            .restore_redirect_attempt(&attempt_id)
            .await
            .expect("restore after completion")
            .is_none()
    );
}

#[tokio::test]
async fn cancel_clears_pending_redirect_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    provider.cancel_auth(&attempt_id).await.expect("cancel");
    let mut restarted = provider_with_secrets(secrets);
    assert!(
        restarted
            .restore_redirect_attempt(&attempt_id)
            .await
            .expect("restore after cancel")
            .is_none()
    );
}

#[tokio::test]
async fn access_expiry_refreshes_tokens_silently() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    model.expire_access_tokens();
    let validated = provider
        .validate_session(&session)
        .await
        .expect("refresh access token");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 1);
}

#[tokio::test]
async fn missing_otium_extension_maps_to_missing_service_extension() {
    let model = FakeFreshRss::start("none", false).await;
    model.set_otium_present(false);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("missing otium extension");
    assert_eq!(error.category, AuthErrorCategory::MissingServiceExtension);
}

#[tokio::test]
async fn missing_client_auth_extension_maps_to_missing_auth_extension() {
    let model = FakeFreshRss::start("none", false).await;
    model.set_client_auth_present(false);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("missing client auth extension");
    assert_eq!(error.category, AuthErrorCategory::MissingAuthExtension);
}
