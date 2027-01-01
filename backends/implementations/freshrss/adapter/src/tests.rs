use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use reqwest::header::{HeaderValue, LOCATION, RETRY_AFTER};
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (name, value) in pairs {
        if *name == LOCATION.as_str() {
            map.insert(LOCATION, HeaderValue::from_str(value).expect("location"));
        } else if *name == RETRY_AFTER.as_str() {
            map.insert(
                RETRY_AFTER,
                HeaderValue::from_str(value).expect("retry after"),
            );
        }
    }
    map
}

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
    let expired = problem_error(
        StatusCode::CONFLICT,
        br#"{"type":"urn:otium:problem:sync-token-expired","code":"syncTokenExpired"}"#,
    );
    assert_eq!(expired.category, BackendErrorCategory::Conflict);
    let vendor = problem_error(StatusCode::CONFLICT, br#"{"code":"vendor.custom"}"#);
    assert_eq!(vendor.category, BackendErrorCategory::Conflict);
}

#[tokio::test]
async fn subscriptions_follow_pagination_links() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &wiremock::Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                assert!(request.url.query_pairs().any(|(key, value)| key == "limit" && value == "200"));
                ResponseTemplate::new(200).set_body_string(
                    r#"{"items":[{"sourceId":"source-1","title":"One"}],"links":{"next":"?limit=200&cursor=next-page"}}"#,
                )
            } else {
                assert!(request.url.query_pairs().any(|(key, value)| key == "cursor" && value == "next-page"));
                ResponseTemplate::new(200)
                    .set_body_string(r#"{"items":[{"sourceId":"source-2","title":"Two"}]}"#)
            }
        })
        .mount(&server)
        .await;
    let client = Client::builder().build().expect("client");
    let sources = fetch_subscriptions(&client, &server.uri(), "token")
        .await
        .expect("subscriptions");
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].source_id, "source-1");
    assert_eq!(sources[1].source_id, "source-2");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn refresh_outcome_parses_sync_failures() {
    let outcome = parse_refresh_start(
        StatusCode::OK,
        &HeaderMap::new(),
        br#"{"failures":[{"sourceId":"source-1","code":"unavailable"}]}"#,
        &Url::parse("https://reader.example/api/misc.php/Otium/v1/refresh").expect("url"),
    )
    .expect("outcome");
    match outcome {
        RefreshStart::Completed(outcome) => {
            assert_eq!(
                outcome.failures,
                vec![RefreshFailure {
                    source_id: Some("source-1".to_string()),
                    category: BackendErrorCategory::Unavailable,
                }]
            );
        }
        RefreshStart::Accepted { .. } => panic!("expected completed refresh"),
    }
}

#[test]
fn accepted_refresh_uses_location_and_retry_after_headers() {
    let refresh_url =
        Url::parse("https://reader.example/api/misc.php/Otium/v1/refresh").expect("url");
    let outcome = parse_refresh_start(
        StatusCode::ACCEPTED,
        &headers(&[
            (LOCATION.as_str(), "/api/misc.php/Otium/v1/refresh/job-1"),
            (RETRY_AFTER.as_str(), "3"),
        ]),
        br#"{"jobId":"job-1"}"#,
        &refresh_url,
    )
    .expect("accepted");
    match outcome {
        RefreshStart::Accepted {
            status_url,
            retry_after,
        } => {
            assert_eq!(
                status_url.as_str(),
                "https://reader.example/api/misc.php/Otium/v1/refresh/job-1"
            );
            assert_eq!(retry_after, Duration::from_secs(3));
        }
        RefreshStart::Completed(_) => panic!("expected accepted refresh"),
    }
}

#[test]
fn accepted_refresh_falls_back_to_job_path_and_default_delay() {
    let refresh_url =
        Url::parse("https://reader.example/api/misc.php/Otium/v1/refresh").expect("url");
    let outcome = parse_refresh_start(
        StatusCode::ACCEPTED,
        &HeaderMap::new(),
        br#"{"jobId":"job-2"}"#,
        &refresh_url,
    )
    .expect("accepted");
    match outcome {
        RefreshStart::Accepted {
            status_url,
            retry_after,
        } => {
            assert_eq!(
                status_url.as_str(),
                "https://reader.example/api/misc.php/Otium/v1/refresh/job-2"
            );
            assert_eq!(retry_after, REFRESH_POLL_INTERVAL);
        }
        RefreshStart::Completed(_) => panic!("expected accepted refresh"),
    }
}

#[test]
fn accepted_refresh_rejects_cross_origin_status_location() {
    let refresh_url =
        Url::parse("https://reader.example/api/misc.php/Otium/v1/refresh").expect("url");
    let error = parse_refresh_start(
        StatusCode::ACCEPTED,
        &headers(&[(LOCATION.as_str(), "https://evil.example/refresh/job-1")]),
        br#"{"jobId":"job-1"}"#,
        &refresh_url,
    )
    .err()
    .expect("cross-origin rejected");
    assert_eq!(error.category, BackendErrorCategory::Internal);
}

#[tokio::test]
async fn async_refresh_polls_until_completed_and_maps_failures() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |_request: &wiremock::Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(200)
                    .insert_header("retry-after", "0")
                    .set_body_string(r#"{"jobId":"job-1","status":"running","failures":[]}"#)
            } else {
                ResponseTemplate::new(200).set_body_string(
                    r#"{"jobId":"job-1","status":"completed","failures":[{"sourceId":"source-2","code":"rateLimited"}]}"#,
                )
            }
        })
        .mount(&server)
        .await;
    let client = Client::builder().build().expect("client");
    let status_url = Url::parse(&format!(
        "{}/api/misc.php/Otium/v1/refresh/job-1",
        server.uri()
    ))
    .expect("url");
    let outcome = wait_for_refresh_started(&client, "token", status_url, Duration::ZERO)
        .await
        .expect("completed");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        outcome.failures,
        vec![RefreshFailure {
            source_id: Some("source-2".to_string()),
            category: BackendErrorCategory::RateLimited,
        }]
    );
}

#[test]
fn retry_after_parses_seconds_and_ignores_invalid_values() {
    assert_eq!(
        parse_retry_after(&headers(&[(RETRY_AFTER.as_str(), "5")])),
        Some(Duration::from_secs(5))
    );
    assert_eq!(
        parse_retry_after(&headers(&[(RETRY_AFTER.as_str(), "later")])),
        None
    );
}
