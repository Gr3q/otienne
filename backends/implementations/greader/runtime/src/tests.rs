use super::*;
use std::collections::HashMap;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

struct FakeServer {
    _server: MockServer,
    base_url: String,
}

impl FakeServer {
    async fn start() -> Self {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex("^/not-greader/"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                b"<!doctype html><title>Reader</title>".to_vec(),
                "text/html",
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/greader.php"))
            .respond_with(text_response(200, "OK"))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/greader.php/accounts/ClientLogin"))
            .respond_with(|request: &Request| login_response(request))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/greader.php/reader/api/0/token"))
            .respond_with(text_response(200, "post-token\n"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/greader.php/reader/api/0/user-info"))
            .respond_with(|request: &Request| user_info_response(request))
            .mount(&server)
            .await;
        let base_url = server.uri();
        Self {
            _server: server,
            base_url,
        }
    }
}

fn login_response(request: &Request) -> ResponseTemplate {
    let body = String::from_utf8_lossy(&request.body);
    let values = parse_form(&body);
    if values.get("Email").map(String::as_str) == Some("alice")
        && values.get("Passwd").map(String::as_str) == Some("secret")
    {
        text_response(200, "Auth=alice/token\n")
    } else {
        text_response(401, "Unauthorized!")
    }
}

fn user_info_response(request: &Request) -> ResponseTemplate {
    if request
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        == Some("GoogleLogin auth=alice/token")
    {
        ResponseTemplate::new(200).set_body_raw(
            b"{\"userId\":\"alice\",\"userName\":\"Alice\"}".to_vec(),
            "application/json",
        )
    } else {
        text_response(401, "Unauthorized!")
    }
}

fn text_response(status: u16, body: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_string(body)
}

fn parse_form(body: &str) -> HashMap<String, String> {
    body.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[tokio::test]
async fn probe_rejects_pages_that_are_not_greader_endpoints() {
    let server = FakeServer::start().await;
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
    let server = FakeServer::start().await;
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
    let server = FakeServer::start().await;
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
