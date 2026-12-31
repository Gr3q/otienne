use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use otium_reader_core::SessionSecretStore;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::*;

struct FakeState {
    base_url: String,
    auth_type: String,
    oidc: bool,
    valid_tokens: Mutex<HashSet<String>>,
    validation_unavailable: AtomicBool,
    last_oidc_exchange: Mutex<Option<serde_json::Value>>,
    last_code_exchange: Mutex<Option<serde_json::Value>>,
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
            valid_tokens: Mutex::new(HashSet::new()),
            validation_unavailable: AtomicBool::new(false),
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
    }

    fn set_validation_unavailable(&self, unavailable: bool) {
        self.state
            .validation_unavailable
            .store(unavailable, Ordering::SeqCst);
    }

    fn last_oidc_exchange(&self) -> serde_json::Value {
        self.state
            .last_oidc_exchange
            .lock()
            .expect("oidc exchange")
            .clone()
            .expect("recorded oidc exchange")
    }

    fn last_code_exchange(&self) -> serde_json::Value {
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

fn respond(state: &FakeState, request: &Request) -> ResponseTemplate {
    if request.url.path() != "/api/misc.php" {
        return json_response(404, &serde_json::json!({"error": "unsupported"}));
    }
    let query: BTreeMap<String, String> = request
        .url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    if query.get("ext").map(String::as_str) != Some("Otium") {
        return json_response(404, &serde_json::json!({"error": "unsupported"}));
    }
    let action = query.get("action").map_or("", String::as_str);
    match action {
        "metadata" => metadata_response(state),
        "auth/credentials" => credentials_response(state, request),
        "auth/none" => none_response(state),
        "auth/oidc/exchange" => oidc_exchange_response(state, request),
        "auth/code/exchange" => code_exchange_response(state, request),
        "session" => session_response(state, request),
        "sign-out" => sign_out_response(state, request),
        _ => json_response(404, &serde_json::json!({"error": "unsupported"})),
    }
}

fn metadata_response(state: &FakeState) -> ResponseTemplate {
    let oidc = state.oidc.then(|| {
        serde_json::json!({
            "authorizationEndpoint": format!("{}/idp/authorize", state.base_url),
            "clientId": "otium-client",
            "scopes": ["openid", "profile"],
            "redirectUri": "otium://auth/callback",
        })
    });
    json_response(
        200,
        &serde_json::json!({
            "protocol": 1,
            "extensionVersion": "0.1.0",
            "freshRssVersion": "1.31.0",
            "authType": state.auth_type,
            "oidc": oidc,
        }),
    )
}

fn issue_token(state: &FakeState, username: &str) -> ResponseTemplate {
    let token = format!(
        "token-{username}-{}",
        state.sign_out_calls.load(Ordering::SeqCst)
    );
    state
        .valid_tokens
        .lock()
        .expect("tokens")
        .insert(token.clone());
    json_response(
        200,
        &serde_json::json!({
            "token": token,
            "expiresAt": 1_801_000_000,
            "user": {
                "userId": username,
                "username": username,
                "displayName": username,
            },
        }),
    )
}

fn credentials_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.auth_type != "form" {
        return json_response(409, &serde_json::json!({"error": "auth_options_changed"}));
    }
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).unwrap_or(serde_json::Value::Null);
    if body.get("username").and_then(serde_json::Value::as_str) == Some("alice")
        && body.get("password").and_then(serde_json::Value::as_str) == Some("secret")
    {
        issue_token(state, "alice")
    } else {
        json_response(401, &serde_json::json!({"error": "invalid_credentials"}))
    }
}

fn none_response(state: &FakeState) -> ResponseTemplate {
    if state.auth_type != "none" {
        return json_response(409, &serde_json::json!({"error": "auth_options_changed"}));
    }
    issue_token(state, "admin")
}

fn oidc_exchange_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.auth_type != "http_auth" || !state.oidc {
        return json_response(409, &serde_json::json!({"error": "auth_options_changed"}));
    }
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).unwrap_or(serde_json::Value::Null);
    if body.get("code").and_then(serde_json::Value::as_str) != Some("oidc-code") {
        return json_response(401, &serde_json::json!({"error": "denied"}));
    }
    *state.last_oidc_exchange.lock().expect("oidc exchange") = Some(body);
    issue_token(state, "alice")
}

fn code_exchange_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).unwrap_or(serde_json::Value::Null);
    if body.get("code").and_then(serde_json::Value::as_str) != Some("web-code") {
        return json_response(401, &serde_json::json!({"error": "denied"}));
    }
    *state.last_code_exchange.lock().expect("code exchange") = Some(body);
    issue_token(state, "alice")
}

fn session_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    if state.validation_unavailable.load(Ordering::SeqCst) {
        return json_response(502, &serde_json::json!({"error": "network_failure"}));
    }
    let token = request
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let valid = token.is_some_and(|token| {
        state
            .valid_tokens
            .lock()
            .is_ok_and(|tokens| tokens.contains(token))
    });
    if !valid {
        return json_response(401, &serde_json::json!({"error": "session_expired"}));
    }
    json_response(
        200,
        &serde_json::json!({
            "user": {
                "userId": "alice",
                "username": "alice",
                "displayName": "Alice",
            },
            "expiresAt": 1_801_000_000,
        }),
    )
}

fn sign_out_response(state: &FakeState, request: &Request) -> ResponseTemplate {
    state.sign_out_calls.fetch_add(1, Ordering::SeqCst);
    if let Some(token) = request
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        && let Ok(mut tokens) = state.valid_tokens.lock()
    {
        tokens.remove(token);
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

fn credential_values(username: &str, password: &str) -> CredentialValues {
    CredentialValues::from([
        (USERNAME_FIELD.to_string(), username.to_string()),
        (PASSWORD_FIELD.to_string(), password.to_string()),
    ])
}

fn account_ref(session: &Session) -> AccountRef {
    AccountRef {
        connection_id: session.connection_id.clone(),
        user_id: session.identity.user_id.clone(),
    }
}

async fn begin_form(
    provider: &mut FreshRssAuthProvider,
    model: &FakeFreshRss,
) -> (ConnectionId, AuthStep) {
    let connection = provider
        .describe_connection(draft(model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let step = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin");
    (connection.id, step)
}

async fn sign_in_form(provider: &mut FreshRssAuthProvider, model: &FakeFreshRss) -> Session {
    let (_, step) = begin_form(provider, model).await;
    let AuthStep::CredentialsRequired { attempt_id, .. } = step else {
        panic!("expected credentials required");
    };
    let AuthStep::Completed { session } = provider
        .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
        .await
        .expect("submit credentials")
    else {
        panic!("expected completed");
    };
    session
}

#[tokio::test]
async fn form_connection_signs_in_validates_restores_and_signs_out() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, secrets) = provider();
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
    assert_eq!(option.kind, AuthOptionKind::Credentials);
    assert_eq!(option.id.0, FORM_OPTION_ID);
    assert_eq!(option.credential_fields.len(), 2);
    assert!(!option.credential_fields[0].secret);
    assert!(option.credential_fields[1].secret);

    let session = sign_in_form(&mut provider, &model).await;
    assert_eq!(session.identity.user_id, "alice");
    let validated = provider.validate_session(&session).await.expect("validate");
    assert_eq!(validated.identity.display_name.as_deref(), Some("Alice"));

    let mut restarted = provider_with_secrets(Arc::clone(&secrets));
    let restored = restarted
        .restore_session(&account_ref(&session))
        .await
        .expect("restore")
        .expect("restored session");
    assert_eq!(restored.session_ref, session.session_ref);

    let outcome = restarted.sign_out(&restored).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::Ended);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(
        restarted
            .restore_session(&account_ref(&session))
            .await
            .expect("restore after sign-out")
            .is_none()
    );
}

#[tokio::test]
async fn form_invalid_credentials_map_to_invalid_credentials() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let (_, step) = begin_form(&mut provider, &model).await;
    let AuthStep::CredentialsRequired { attempt_id, .. } = step else {
        panic!("expected credentials required");
    };
    let error = provider
        .submit_credentials(&attempt_id, &credential_values("alice", "wrong"))
        .await
        .expect_err("invalid credentials");
    assert_eq!(error.category, AuthErrorCategory::InvalidCredentials);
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
    assert_eq!(exchange["redirectUri"], REDIRECT_URI);
    assert_eq!(exchange["nonce"], *nonce);
    let verifier = exchange["codeVerifier"].as_str().expect("verifier");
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
    assert_eq!(query.get("c").map(String::as_str), Some("Otium"));
    assert_eq!(query.get("a").map(String::as_str), Some("authorize"));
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
    let verifier = exchange["codeVerifier"].as_str().expect("verifier");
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
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_form(&mut provider, &model).await;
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
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let session = sign_in_form(&mut provider, &model).await;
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
