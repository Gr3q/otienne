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
#[test]
fn refresh_response_supports_sync_and_async_results() {
    assert!(matches!(
        parse_refresh_response(StatusCode::OK, br#"{"failures":[]}"#),
        Ok(RefreshResponse::Completed)
    ));
    match parse_refresh_response(StatusCode::ACCEPTED, br#"{"jobId":"job-1"}"#) {
        Ok(RefreshResponse::Accepted { job_id }) => assert_eq!(job_id, "job-1"),
        _ => panic!("expected accepted refresh response"),
    }
    let malformed = parse_refresh_response(StatusCode::ACCEPTED, b"{}")
        .err()
        .expect("malformed accepted response");
    assert_eq!(malformed.category, BackendErrorCategory::Internal);
    let unexpected = parse_refresh_response(StatusCode::CREATED, b"{}")
        .err()
        .expect("unexpected refresh response");
    assert_eq!(unexpected.category, BackendErrorCategory::Internal);
}
