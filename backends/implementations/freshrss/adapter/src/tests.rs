use super::*;

#[test]
fn service_url_uses_versioned_extension_path() {
    assert_eq!(
        service_url("https://reader.example", "subscriptions")
            .expect("url")
            .as_str(),
        "https://reader.example/api/misc.php/Otium/v1/subscriptions"
    );
}

#[test]
fn problem_codes_map_to_backend_categories() {
    let error = problem_error(
        StatusCode::UNAUTHORIZED,
        br#"{"type":"urn:otium:problem:session-expired","code":"sessionExpired"}"#,
    );
    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
    let fallback = problem_error(StatusCode::TOO_MANY_REQUESTS, b"");
    assert_eq!(fallback.category, BackendErrorCategory::RateLimited);
}
