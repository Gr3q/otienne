use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use calmcolumn_reader_core::{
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
    maintenance: AtomicBool,
    calmcolumn_present: AtomicBool,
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
            maintenance: AtomicBool::new(false),
            calmcolumn_present: AtomicBool::new(true),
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

    fn set_maintenance(&self, maintenance: bool) {
        self.state.maintenance.store(maintenance, Ordering::SeqCst);
    }

    fn set_calmcolumn_present(&self, present: bool) {
        self.state
            .calmcolumn_present
            .store(present, Ordering::SeqCst);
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
    if state.maintenance.load(Ordering::SeqCst) {
        return ResponseTemplate::new(503).set_body_string("Temporarily unavailable");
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
        Some("CalmColumn") => {
            if !state.calmcolumn_present.load(Ordering::SeqCst) {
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
            "client_id": "calmcolumn-client",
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
    ) -> Result<Option<calmcolumn_reader_core::FeedSnapshot>, StorageError> {
        Ok(None)
    }

    fn save_feed_snapshot(
        &self,
        _account: &AccountRef,
        _snapshot: &calmcolumn_reader_core::FeedSnapshot,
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
    ) -> Result<
        std::collections::HashMap<String, calmcolumn_reader_core::SourceFetchState>,
        StorageError,
    > {
        Ok(std::collections::HashMap::new())
    }

    fn save_source_fetch_states(
        &self,
        _account: &AccountRef,
        _states: &std::collections::HashMap<String, calmcolumn_reader_core::SourceFetchState>,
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

mod connection;
mod redirect;
mod session;
