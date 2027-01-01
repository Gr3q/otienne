use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use otium_reader_core::{
    AppStorage, PendingSecretCleanup, SavedAccount, SecretStore, SessionSecretStore, StorageError,
    UserPreferences,
};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::*;

struct FakeState {
    base_url: String,
    auth_type: String,
    oidc: bool,
    valid_tokens: Mutex<HashMap<String, String>>,
    refresh_tokens: Mutex<HashMap<String, String>>,
    token_pairs: Mutex<HashMap<String, String>>,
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
            token_pairs: Mutex::new(HashMap::new()),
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
        self.state.token_pairs.lock().expect("token pairs").clear();
    }

    fn expire_access_tokens(&self) {
        self.state.valid_tokens.lock().expect("tokens").clear();
    }

    fn has_access_token(&self, token: &str) -> bool {
        self.state
            .valid_tokens
            .lock()
            .expect("tokens")
            .contains_key(token)
    }

    fn has_refresh_token(&self, token: &str) -> bool {
        self.state
            .refresh_tokens
            .lock()
            .expect("refresh tokens")
            .contains_key(token)
    }

    fn token_pair(&self) -> (String, String) {
        self.state
            .token_pairs
            .lock()
            .expect("token pairs")
            .iter()
            .next()
            .map(|(access, refresh)| (access.clone(), refresh.clone()))
            .expect("token pair")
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
    if request.url.path() == "/api/misc.php/Otium/v1/service" {
        if !state.otium_present.load(Ordering::SeqCst) {
            return ResponseTemplate::new(404).set_body_string("Not Found!");
        }
        return json_response(
            200,
            &serde_json::json!({
                "service": "freshrss-extension",
                "contract": {"name": "otium-backend", "major": 1, "revision": 1},
                "implementation": {"name": "xExtension-Otium", "version": "0.2.0"},
                "limits": {"defaultPageSize": 50, "maxPageSize": 200},
            }),
        );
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
    if extension == Some("ClientAuth") && !state.client_auth_present.load(Ordering::SeqCst) {
        return ResponseTemplate::new(404).set_body_string("Not Found!");
    }
    if extension != Some("ClientAuth") {
        return json_response(404, &serde_json::json!({"error": "unsupported"}));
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
    state
        .token_pairs
        .lock()
        .expect("token pairs")
        .insert(token.clone(), refresh_token.clone());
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
            let old_access = state
                .token_pairs
                .lock()
                .expect("token pairs")
                .iter()
                .find_map(|(access, refresh)| (refresh == refresh_token).then(|| access.clone()));
            if let Some(old_access) = old_access {
                state
                    .token_pairs
                    .lock()
                    .expect("token pairs")
                    .remove(&old_access);
                state
                    .valid_tokens
                    .lock()
                    .expect("tokens")
                    .remove(&old_access);
            }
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
    if let Some(token) = bearer_token(request) {
        let refresh = state
            .token_pairs
            .lock()
            .expect("token pairs")
            .remove(&token);
        if let Some(refresh) = refresh {
            state.valid_tokens.lock().expect("tokens").remove(&token);
            state
                .refresh_tokens
                .lock()
                .expect("refresh tokens")
                .remove(&refresh);
        } else if state
            .refresh_tokens
            .lock()
            .expect("refresh tokens")
            .remove(&token)
            .is_some()
        {
            let access = {
                let mut pairs = state.token_pairs.lock().expect("token pairs");
                let access = pairs
                    .iter()
                    .find_map(|(access, refresh)| (refresh == &token).then(|| access.clone()));
                if let Some(access) = &access {
                    pairs.remove(access);
                }
                access
            };
            if let Some(access) = access {
                state.valid_tokens.lock().expect("tokens").remove(&access);
            }
        }
    }
    ResponseTemplate::new(204)
}

fn draft(model: &FakeFreshRss) -> BackendConnectionDraft {
    BackendConnectionDraft {
        profile: BACKEND_PROFILE.to_string(),
        server_address: Some(model.base_url.clone()),
    }
}

#[derive(Default)]
struct FakeAppStorage {
    cleanups: Mutex<Vec<PendingSecretCleanup>>,
}

impl FakeAppStorage {
    fn cleanups(&self) -> Vec<PendingSecretCleanup> {
        self.cleanups.lock().expect("cleanups").clone()
    }
}

impl AppStorage for FakeAppStorage {
    fn load_accounts(&self) -> Result<Vec<SavedAccount>, StorageError> {
        Ok(Vec::new())
    }

    fn save_accounts(&self, _accounts: &[SavedAccount]) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_active_account(&self) -> Result<Option<AccountRef>, StorageError> {
        Ok(None)
    }

    fn save_active_account(&self, _account: Option<&AccountRef>) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_preferences(&self, _account: &AccountRef) -> Result<UserPreferences, StorageError> {
        Ok(UserPreferences::default())
    }

    fn set_preference(
        &self,
        _account: &AccountRef,
        _key: &str,
        _value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_feed_snapshot(
        &self,
        _account: &AccountRef,
    ) -> Result<Option<otium_reader_core::FeedSnapshot>, StorageError> {
        Ok(None)
    }

    fn save_feed_snapshot(
        &self,
        _account: &AccountRef,
        _snapshot: &otium_reader_core::FeedSnapshot,
    ) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_adapter_state(
        &self,
        _account: &AccountRef,
        _key: &str,
    ) -> Result<Option<serde_json::Value>, StorageError> {
        Ok(None)
    }

    fn save_adapter_state(
        &self,
        _account: &AccountRef,
        _key: &str,
        _value: &serde_json::Value,
    ) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_source_fetch_states(
        &self,
        _account: &AccountRef,
    ) -> Result<std::collections::HashMap<String, otium_reader_core::SourceFetchState>, StorageError>
    {
        Ok(std::collections::HashMap::new())
    }

    fn save_source_fetch_states(
        &self,
        _account: &AccountRef,
        _states: &std::collections::HashMap<String, otium_reader_core::SourceFetchState>,
    ) -> Result<(), StorageError> {
        Ok(())
    }

    fn delete_user_data(&self, _account: &AccountRef) -> Result<(), StorageError> {
        Ok(())
    }

    fn load_pending_secret_cleanups(&self) -> Result<Vec<PendingSecretCleanup>, StorageError> {
        Ok(self.cleanups())
    }

    fn save_pending_secret_cleanup(
        &self,
        cleanup: &PendingSecretCleanup,
    ) -> Result<(), StorageError> {
        let mut cleanups = self.cleanups.lock().expect("cleanups");
        if let Some(existing) = cleanups
            .iter_mut()
            .find(|existing| existing.account == cleanup.account)
        {
            *existing = cleanup.clone();
        } else {
            cleanups.push(cleanup.clone());
        }
        Ok(())
    }

    fn delete_pending_secret_cleanup(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.cleanups
            .lock()
            .expect("cleanups")
            .retain(|cleanup| cleanup.account != *account);
        Ok(())
    }
}

fn provider_with_storage(
    secrets: Arc<dyn SecretStore>,
    storage: Arc<dyn AppStorage>,
) -> FreshRssAuthProvider {
    FreshRssAuthProvider::new(secrets, storage).expect("provider")
}

fn provider_with_secrets(secrets: Arc<dyn SecretStore>) -> FreshRssAuthProvider {
    provider_with_storage(secrets, Arc::new(FakeAppStorage::default()))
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
async fn session_access_follows_sign_in_refresh_and_sign_out() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let access = provider.session_access();
    let first = sign_in_none(&mut provider, &model).await;
    let initial = access
        .connection(&first.session_ref)
        .expect("initial session access");
    assert_eq!(initial.base_url, model.base_url);
    assert!(model.has_access_token(&initial.token));

    let second = sign_in_none(&mut provider, &model).await;
    assert_eq!(access.connection(&first.session_ref), None);

    model.expire_access_tokens();
    provider
        .validate_session(&second)
        .await
        .expect("refresh access token");
    let refreshed = access
        .connection(&second.session_ref)
        .expect("refreshed session access");
    assert_ne!(refreshed.token, initial.token);
    assert!(model.has_access_token(&refreshed.token));

    provider.sign_out(&second).await.expect("sign out");
    assert_eq!(access.connection(&second.session_ref), None);
}

#[tokio::test]
async fn session_access_publishes_restored_session_and_clears_on_expiry() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, secrets) = provider();
    let session = sign_in_none(&mut provider, &model).await;
    let account = account_ref(&session);

    let mut restarted = provider_with_secrets(secrets);
    let access = restarted.session_access();
    assert!(
        restarted
            .restore_session(&account)
            .await
            .expect("restore session")
            .is_some()
    );
    let connection = access
        .connection(&session.session_ref)
        .expect("restored session access");
    assert_eq!(connection.base_url, model.base_url);
    assert!(model.has_access_token(&connection.token));

    model.expire_tokens();
    let error = restarted
        .validate_session(&session)
        .await
        .expect_err("expired session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    assert_eq!(access.connection(&session.session_ref), None);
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
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        ..
    } = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=oidc-code&state=wrong"),
            },
        )
        .await
        .expect("wrong state ignored")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);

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

struct ToggleSecretStore {
    inner: SessionSecretStore,
    fail_writes: AtomicBool,
    fail_deletes: AtomicBool,
    fail_reads: AtomicBool,
}

impl ToggleSecretStore {
    fn new() -> Self {
        Self {
            inner: SessionSecretStore::new(),
            fail_writes: AtomicBool::new(false),
            fail_deletes: AtomicBool::new(false),
            fail_reads: AtomicBool::new(false),
        }
    }

    fn set_fail_writes(&self, fail: bool) {
        self.fail_writes.store(fail, Ordering::SeqCst);
    }

    fn set_fail_deletes(&self, fail: bool) {
        self.fail_deletes.store(fail, Ordering::SeqCst);
    }

    fn set_fail_reads(&self, fail: bool) {
        self.fail_reads.store(fail, Ordering::SeqCst);
    }
}

impl SecretStore for ToggleSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable);
        }
        self.inner.read(account, key)
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        if self.fail_writes.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable);
        }
        self.inner.write(account, key, value)
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        if self.fail_deletes.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable);
        }
        self.inner.delete(account, key)
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        if self.fail_deletes.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable);
        }
        self.inner.delete_all(account)
    }

    fn delete_persisted_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        if self.fail_deletes.load(Ordering::SeqCst) {
            return Err(StorageError::Unavailable);
        }
        self.inner.delete_all(account)
    }

    fn supports_persistent_storage(&self) -> bool {
        true
    }

    fn persists_writes(&self) -> bool {
        false
    }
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
async fn service_unavailable_maps_to_unreachable() {
    let model = FakeFreshRss::start("form", false).await;
    model.set_api_disabled(true);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("unavailable api");
    assert_eq!(error.category, AuthErrorCategory::Unreachable);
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

#[tokio::test]
async fn callback_errors_and_mismatched_states_keep_pending_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let (mut provider, _) = provider();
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
    let handoff_url = handoff.url.clone();
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    for callback in [
        format!("{REDIRECT_URI}?error=access_denied&state=wrong"),
        format!("{REDIRECT_URI}?error=access_denied"),
        format!("{REDIRECT_URI}?code=web-code&state=wrong"),
    ] {
        let AuthStep::RedirectRequired {
            attempt_id: pending,
            handoff,
        } = provider
            .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
            .await
            .expect("ignored callback")
        else {
            panic!("expected pending redirect");
        };
        assert_eq!(pending, attempt_id);
        assert_eq!(handoff.url, handoff_url);
    }
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");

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
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?error=access_denied&state={state}"),
            },
        )
        .await
        .expect_err("matching error");
    assert_eq!(error.category, AuthErrorCategory::Denied);
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=web-code&state={state}"),
            },
        )
        .await
        .expect_err("consumed attempt");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
}

#[tokio::test]
async fn refresh_save_failure_preserves_session_and_retries_persistence() {
    let model = FakeFreshRss::start("none", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let storage: Arc<dyn AppStorage> = Arc::new(FakeAppStorage::default());
    let mut provider = provider_with_storage(Arc::clone(&secrets), Arc::clone(&storage));
    let session = sign_in_none(&mut provider, &model).await;
    let initial = model.token_pair();

    model.expire_access_tokens();
    store.set_fail_writes(true);
    let validated = provider
        .validate_session(&session)
        .await
        .expect("refresh without persistence");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 1);
    assert_eq!(model.sign_out_calls(), 0);
    let refreshed = model.token_pair();
    assert_ne!(refreshed.0, initial.0);
    assert!(!model.has_access_token(&initial.0));
    assert!(!model.has_refresh_token(&initial.1));
    assert!(model.has_refresh_token(&refreshed.1));

    store.set_fail_writes(false);
    let validated = provider
        .validate_session(&session)
        .await
        .expect("persistence retry");
    assert_eq!(validated.identity.user_id, "admin");

    let mut restarted = provider_with_storage(Arc::clone(&secrets), Arc::clone(&storage));
    let restored = restarted
        .restore_session(&account_ref(&session))
        .await
        .expect("restore")
        .expect("stored session");
    model.expire_access_tokens();
    let validated = restarted
        .validate_session(&restored)
        .await
        .expect("refresh from persisted rotated token");
    assert_eq!(validated.identity.user_id, "admin");
    assert_eq!(model.refresh_calls(), 2);
}

#[tokio::test]
async fn repeated_sign_in_revokes_previous_tokens() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let first = sign_in_none(&mut provider, &model).await;
    let first_pair = model.token_pair();
    let second = sign_in_none(&mut provider, &model).await;
    assert_eq!(first.identity.user_id, second.identity.user_id);
    assert_eq!(model.sign_out_calls(), 1);
    assert!(!model.has_access_token(&first_pair.0));
    assert!(!model.has_refresh_token(&first_pair.1));
    let second_pair = model.token_pair();
    assert!(model.has_access_token(&second_pair.0));
    assert!(model.has_refresh_token(&second_pair.1));
}

#[tokio::test]
async fn pending_redirect_cleanup_is_queued_and_retried() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let storage = Arc::new(FakeAppStorage::default());
    let storage_trait: Arc<dyn AppStorage> = storage.clone();
    let mut provider = provider_with_storage(secrets, storage_trait);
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
    let pending = pending_account();
    store.set_fail_deletes(true);
    let AuthStep::Cancelled { .. } = provider.cancel_auth(&attempt_id).await.expect("cancel")
    else {
        panic!("expected cancelled");
    };
    assert_eq!(
        storage.cleanups(),
        vec![PendingSecretCleanup {
            account: pending.clone(),
            backend_kind: BACKEND_KIND.to_string(),
        }]
    );
    assert!(
        store
            .inner
            .read(&pending, PENDING_REDIRECT_KEY)
            .expect("read pending")
            .is_some()
    );

    store.set_fail_deletes(false);
    let outcome = provider
        .remove_account(&pending)
        .await
        .expect("retry cleanup");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        store
            .inner
            .read(&pending, PENDING_REDIRECT_KEY)
            .expect("read pending")
            .is_none()
    );
    assert_eq!(storage.cleanups(), vec![]);
}

#[tokio::test]
async fn stale_callback_during_secret_read_failure_keeps_pending_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let mut provider = provider_with_storage(secrets, Arc::new(FakeAppStorage::default()));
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
    let handoff_url = handoff.url.clone();
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    store.set_fail_reads(true);
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        handoff,
    } = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=web-code&state=wrong"),
            },
        )
        .await
        .expect("ignored stale callback")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);
    assert_eq!(handoff.url, handoff_url);
    store.set_fail_reads(false);
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
}

#[test]
fn problem_unavailable_maps_to_unreachable_connection_error() {
    assert_eq!(
        category_from_problem_code("unavailable"),
        Some(AuthErrorCategory::Unreachable)
    );
    assert_eq!(category_from_problem_code("account_unavailable"), None);
}
