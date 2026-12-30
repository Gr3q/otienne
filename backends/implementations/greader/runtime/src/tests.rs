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
