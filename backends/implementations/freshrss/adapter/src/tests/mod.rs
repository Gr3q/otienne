use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use calmcolumn_http::{ErrorCode, Problem};
use calmcolumn_reader_core::{
    AccountRef, ConnectionId, ReadingState, RefreshFailure, SavedAccount, Session, SessionRef,
    SqliteAppStorage, UserIdentity,
};
use http::StatusCode;
use indexmap::IndexMap;
use reqwest::{Client, Url};
use serde_json::json;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use crate::api::{
    CalmColumnClient, problem_backend_error, retry_after_duration, v1_base_url,
    validate_refresh_location,
};

use super::*;

fn test_client(server: &MockServer) -> CalmColumnClient {
    CalmColumnClient::new(
        &server.uri(),
        "token",
        Client::builder().build().expect("client"),
    )
    .expect("client")
}

fn problem(code: ErrorCode, retry_after: Option<i64>) -> Problem {
    Problem {
        r#type: "urn:calmcolumn:problem:test".to_string(),
        title: "test".to_string(),
        status: 0,
        detail: None,
        code,
        retry_after,
        fields: None,
        additional_properties: IndexMap::new(),
    }
}

#[test]
fn service_url_uses_versioned_extension_path() {
    assert_eq!(
        v1_base_url("https://reader.example/")
            .expect("url")
            .as_str(),
        "https://reader.example/api/misc.php/CalmColumn/v1"
    );
}

#[test]
fn problem_codes_map_to_backend_categories() {
    let error = problem_backend_error(
        StatusCode::UNAUTHORIZED,
        None,
        Some(&problem(ErrorCode::SessionExpired, None)),
    );
    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
    let fallback = problem_backend_error(StatusCode::TOO_MANY_REQUESTS, Some(5), None);
    assert_eq!(fallback.category, BackendErrorCategory::RateLimited);
    assert_eq!(fallback.retry_after_seconds, Some(5));
    let expired = problem_backend_error(
        StatusCode::CONFLICT,
        None,
        Some(&problem(ErrorCode::SyncTokenExpired, None)),
    );
    assert_eq!(expired.category, BackendErrorCategory::Conflict);
    let vendor = problem_backend_error(
        StatusCode::CONFLICT,
        None,
        Some(&problem(
            ErrorCode::Other("vendor.custom".to_string()),
            None,
        )),
    );
    assert_eq!(vendor.category, BackendErrorCategory::Conflict);
    let body_retry = problem_backend_error(
        StatusCode::SERVICE_UNAVAILABLE,
        None,
        Some(&problem(ErrorCode::Unavailable, Some(3))),
    );
    assert_eq!(body_retry.category, BackendErrorCategory::Unavailable);
    assert_eq!(body_retry.retry_after_seconds, Some(3));
    let header_retry = problem_backend_error(
        StatusCode::SERVICE_UNAVAILABLE,
        Some(0),
        Some(&problem(ErrorCode::Unavailable, None)),
    );
    assert_eq!(header_retry.retry_after_seconds, Some(0));
}

#[tokio::test]
async fn subscriptions_follow_pagination_links() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                assert!(
                    request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "limit" && value == "200")
                );
                assert_eq!(
                    request.url.path(),
                    "/api/misc.php/CalmColumn/v1/subscriptions"
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "items": [{"sourceId": "source-1", "title": "One"}],
                    "links": {"next": "?limit=200&cursor=next-page"}
                }))
            } else {
                assert!(
                    request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "cursor" && value == "next-page")
                );
                ResponseTemplate::new(200)
                    .set_body_json(json!({"items": [{"sourceId": "source-2", "title": "Two"}]}))
            }
        })
        .mount(&server)
        .await;
    let fetched = test_client(&server)
        .subscriptions(None)
        .await
        .expect("subscriptions");
    let SubscriptionsFetch::Full { sources, etag } = fetched else {
        panic!("expected full subscriptions");
    };
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].source_id, "source-1");
    assert_eq!(sources[1].source_id, "source-2");
    assert!(etag.is_none());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn subscriptions_conditional_request_uses_etag_and_returns_not_modified() {
    let server = MockServer::start().await;
    let saw_conditional = Arc::new(AtomicUsize::new(0));
    let saw_conditional_for_response = Arc::clone(&saw_conditional);
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            if request
                .headers
                .get("if-none-match")
                .and_then(|value| value.to_str().ok())
                == Some("\"etag-1\"")
            {
                saw_conditional_for_response.fetch_add(1, Ordering::SeqCst);
                ResponseTemplate::new(304)
            } else {
                ResponseTemplate::new(200).set_body_json(json!({"items": []}))
            }
        })
        .mount(&server)
        .await;
    let fetched = test_client(&server)
        .subscriptions(Some("\"etag-1\""))
        .await
        .expect("subscriptions");
    assert!(matches!(fetched, SubscriptionsFetch::NotModified));
    assert_eq!(saw_conditional.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn subscriptions_single_page_captures_etag() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "\"etag-2\"")
                .set_body_json(json!({"items": [{"sourceId": "source-1", "title": "One"}]})),
        )
        .mount(&server)
        .await;
    let fetched = test_client(&server)
        .subscriptions(None)
        .await
        .expect("subscriptions");
    let SubscriptionsFetch::Full { sources, etag } = fetched else {
        panic!("expected full subscriptions");
    };
    assert_eq!(sources.len(), 1);
    assert_eq!(etag.as_deref(), Some("\"etag-2\""));
}

#[tokio::test]
async fn refresh_sends_bearer_idempotency_key_and_empty_body() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(|request: &Request| {
            assert_eq!(
                request
                    .headers
                    .get("authorization")
                    .and_then(|value| value.to_str().ok()),
                Some("Bearer token")
            );
            assert_eq!(
                request
                    .headers
                    .get("idempotency-key")
                    .and_then(|value| value.to_str().ok()),
                Some("refresh-key")
            );
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&request.body).expect("request body"),
                json!({})
            );
            ResponseTemplate::new(200).set_body_json(json!({"failures": []}))
        })
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect("refresh");
    assert_eq!(outcome.failures, Vec::new());
}

#[tokio::test]
async fn typed_problem_responses_preserve_status_and_retry_metadata() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "5")
                .set_body_json(json!({
                    "type": "urn:calmcolumn:problem:rate-limited",
                    "title": "Rate limited",
                    "status": 429,
                    "code": "rateLimited",
                    "retryAfter": 5
                })),
        )
        .mount(&server)
        .await;
    let error = test_client(&server)
        .subscriptions(None)
        .await
        .expect_err("rate limited");
    assert_eq!(error.category, BackendErrorCategory::RateLimited);
    assert_eq!(error.retry_after_seconds, Some(5));

    let unavailable_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("retry-after", "3")
                .set_body_json(json!({
                    "type": "urn:calmcolumn:problem:unavailable",
                    "title": "Unavailable",
                    "status": 503,
                    "code": "unavailable",
                    "retryAfter": 3
                })),
        )
        .mount(&unavailable_server)
        .await;
    let error = test_client(&unavailable_server)
        .capabilities()
        .await
        .expect_err("unavailable");
    assert_eq!(error.category, BackendErrorCategory::Unavailable);
    assert_eq!(error.retry_after_seconds, Some(3));

    let session_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "type": "urn:calmcolumn:problem:session-expired",
            "title": "Session expired",
            "status": 401,
            "code": "sessionExpired"
        })))
        .mount(&session_server)
        .await;
    let error = test_client(&session_server)
        .subscriptions(None)
        .await
        .expect_err("session expired");
    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
    assert_eq!(error.retry_after_seconds, None);
}

#[tokio::test]
async fn malformed_problem_json_falls_back_to_status_and_retry_after() {
    let non_problem_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "4")
                .set_body_json(json!({"error": "slow down"})),
        )
        .mount(&non_problem_server)
        .await;
    let error = test_client(&non_problem_server)
        .subscriptions(None)
        .await
        .expect_err("rate limited");
    assert_eq!(error.category, BackendErrorCategory::RateLimited);
    assert_eq!(error.retry_after_seconds, Some(4));

    let invalid_json_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_raw("{not json", "application/json"))
        .mount(&invalid_json_server)
        .await;
    let error = test_client(&invalid_json_server)
        .subscriptions(None)
        .await
        .expect_err("session expired");
    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
    assert_eq!(error.retry_after_seconds, None);

    let unavailable_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("retry-after", "2")
                .set_body_json(json!({"error": "overloaded"})),
        )
        .mount(&unavailable_server)
        .await;
    let error = test_client(&unavailable_server)
        .capabilities()
        .await
        .expect_err("unavailable");
    assert_eq!(error.category, BackendErrorCategory::Unavailable);
    assert_eq!(error.retry_after_seconds, Some(2));
}

#[tokio::test]
async fn undeclared_problem_response_falls_back_to_status_and_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("retry-after", "2")
                .set_body_string("unavailable"),
        )
        .mount(&server)
        .await;
    let error = test_client(&server)
        .capabilities()
        .await
        .expect_err("unavailable");
    assert_eq!(error.category, BackendErrorCategory::Unavailable);
    assert_eq!(error.retry_after_seconds, Some(2));
}

#[tokio::test]
async fn pagination_links_must_resolve_to_the_same_endpoint() {
    let cross_origin_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [],
            "links": {"next": "https://evil.example/api/misc.php/CalmColumn/v1/subscriptions?cursor=next"}
        })))
        .mount(&cross_origin_server)
        .await;
    let error = test_client(&cross_origin_server)
        .subscriptions(None)
        .await
        .expect_err("cross-origin link");
    assert_eq!(error.category, BackendErrorCategory::Internal);

    let other_path_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [],
            "links": {"next": "/api/misc.php/CalmColumn/v1/other?cursor=next"}
        })))
        .mount(&other_path_server)
        .await;
    let error = test_client(&other_path_server)
        .articles()
        .await
        .expect_err("wrong path link");
    assert_eq!(error.category, BackendErrorCategory::Internal);

    let missing_cursor_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [],
            "links": {"next": "?limit=200"}
        })))
        .mount(&missing_cursor_server)
        .await;
    let error = test_client(&missing_cursor_server)
        .subscriptions(None)
        .await
        .expect_err("missing cursor");
    assert_eq!(error.category, BackendErrorCategory::Internal);
}

#[tokio::test]
async fn articles_follow_pagination_and_map_summaries() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                assert_eq!(request.url.path(), "/api/misc.php/CalmColumn/v1/articles");
                assert!(
                    request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "showRead" && value == "true")
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "items": [{
                        "articleId": "art-1",
                        "sourceId": "source-1",
                        "title": "First",
                        "publishedAt": "2026-01-05T09:00:00Z",
                        "excerpt": "Summary",
                        "originalUrl": "https://example.com/1",
                        "state": {
                            "readingState": "inProgress",
                            "readLater": true,
                            "starred": true,
                            "dismissed": false
                        }
                    }],
                    "links": {"next": "?view=feed&showRead=true&limit=200&cursor=next-page"}
                }))
            } else {
                assert!(
                    request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "cursor" && value == "next-page")
                );
                ResponseTemplate::new(200).set_body_json(json!({"items": []}))
            }
        })
        .mount(&server)
        .await;
    let articles = test_client(&server).articles().await.expect("articles");
    assert_eq!(articles.len(), 1);
    let article = &articles[0];
    assert_eq!(article.article_id, "art-1");
    assert_eq!(article.source_id, "source-1");
    assert_eq!(article.title, "First");
    assert_eq!(article.published_at, "2026-01-05T09:00:00Z");
    assert_eq!(article.excerpt.as_deref(), Some("Summary"));
    assert_eq!(
        article.original_url.as_deref(),
        Some("https://example.com/1")
    );
    assert_eq!(article.state.reading_state, ReadingState::InProgress);
    assert!(article.state.read_later);
    assert!(article.state.starred);
    assert!(!article.state.dismissed);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn contract_changes_fixture_deserializes_removed_subscription_through_client() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../../../../../contracts/backend/openapi/fixtures/change-removed-subscription.json"
            ))
            .expect("fixture json"),
        ))
        .mount(&server)
        .await;
    let result = test_client(&server)
        .changes("st_old")
        .await
        .expect("changes");
    assert_eq!(result.accumulator.subscriptions_removed.len(), 1);
    assert_eq!(
        result.accumulator.subscriptions_removed[0].source_id,
        "src_example"
    );
    assert_eq!(result.next_token, "st_example");
}

#[tokio::test]
async fn baseline_token_missing_or_expired_returns_none() {
    let missing_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "type": "urn:calmcolumn:problem:not-found",
            "title": "Not found",
            "status": 404,
            "code": "notFound"
        })))
        .mount(&missing_server)
        .await;
    let missing = test_client(&missing_server)
        .baseline_token()
        .await
        .expect("missing baseline");
    assert!(missing.is_none());

    let expired_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "type": "urn:calmcolumn:problem:sync-token-expired",
            "title": "Sync token expired",
            "status": 409,
            "code": "syncTokenExpired"
        })))
        .mount(&expired_server)
        .await;
    let expired = test_client(&expired_server)
        .baseline_token()
        .await
        .expect("expired baseline");
    assert!(expired.is_none());
}

#[tokio::test]
async fn capabilities_parse_delta_sync_and_ignore_unknown_flags() {
    let enabled_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "capabilities": {"deltaSync": {"available": true}, "tags": {"available": false}}
        })))
        .mount(&enabled_server)
        .await;
    let enabled = test_client(&enabled_server)
        .capabilities()
        .await
        .expect("capabilities");
    assert!(enabled.delta_sync);

    let old_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "capabilities": {"serverPreferences": {"available": false}}
        })))
        .mount(&old_server)
        .await;
    let old = test_client(&old_server)
        .capabilities()
        .await
        .expect("old capabilities");
    assert!(!old.delta_sync);
}

#[tokio::test]
async fn fetch_changes_follows_pagination_links() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            let call = calls_for_response.fetch_add(1, Ordering::SeqCst);
            if call == 0 {
                let query: HashMap<String, String> = request
                    .url
                    .query_pairs()
                    .map(|(key, value)| (key.to_string(), value.to_string()))
                    .collect();
                assert_eq!(query.get("since").map(String::as_str), Some("st-old"));
                assert_eq!(
                    query.get("types").map(String::as_str),
                    Some("subscriptions,content,state")
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "changes": {
                        "state": [{
                            "articleId": "existing",
                            "state": {
                                "readingState": "read",
                                "readLater": false,
                                "starred": true,
                                "dismissed": false
                            }
                        }]
                    },
                    "links": {"next": "?cursor=page-2"}
                }))
            } else {
                let query: HashMap<String, String> = request
                    .url
                    .query_pairs()
                    .map(|(key, value)| (key.to_string(), value.to_string()))
                    .collect();
                assert_eq!(query.get("cursor").map(String::as_str), Some("page-2"));
                assert!(!query.contains_key("since"));
                assert!(!query.contains_key("types"));
                ResponseTemplate::new(200).set_body_json(json!({
                    "changes": {
                        "subscriptions": {
                            "added": [{"sourceId": "source-2", "title": "New Feed"}],
                            "updated": [],
                            "removed": [{"sourceId": "source-removed"}]
                        },
                        "content": {
                            "added": [],
                            "updated": [{
                                "articleId": "existing",
                                "sourceId": "source-1",
                                "title": "Updated title",
                                "publishedAt": "2026-01-02T00:00:00Z",
                                "state": {
                                    "readingState": "unread",
                                    "readLater": false,
                                    "starred": false,
                                    "dismissed": false
                                }
                            }]
                        }
                    },
                    "nextToken": "st-new"
                }))
            }
        })
        .mount(&server)
        .await;
    let result = test_client(&server)
        .changes("st-old")
        .await
        .expect("changes");
    assert_eq!(result.next_token, "st-new");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(result.accumulator.state_changed.len(), 1);
    assert_eq!(result.accumulator.subscriptions_added.len(), 1);
    assert_eq!(result.accumulator.subscriptions_removed.len(), 1);
    assert_eq!(result.accumulator.content_updated.len(), 1);
}

fn source(source_id: &str, title: &str) -> Source {
    Source {
        source_id: source_id.to_string(),
        title: title.to_string(),
        site_url: None,
        feed_url: None,
        icon_url: None,
    }
}

fn summary(
    article_id: &str,
    source_id: &str,
    title: &str,
    reading_state: ReadingState,
) -> ArticleSummary {
    ArticleSummary {
        article_id: article_id.to_string(),
        source_id: source_id.to_string(),
        title: title.to_string(),
        published_at: "2026-01-02T00:00:00Z".to_string(),
        excerpt: None,
        original_url: None,
        state: ArticleState {
            reading_state,
            read_later: false,
            starred: false,
            dismissed: false,
        },
    }
}

#[test]
fn apply_delta_updates_snapshot_and_preserves_state() {
    let previous = FeedSnapshot {
        sources: vec![
            source("source-1", "Field Notes"),
            source("source-removed", "Old Feed"),
        ],
        articles: vec![
            summary(
                "existing",
                "source-1",
                "Old title",
                ReadingState::InProgress,
            ),
            summary(
                "removed",
                "source-removed",
                "Removed article",
                ReadingState::Unread,
            ),
        ],
    };
    let mut delta = DeltaAccumulator::default();
    delta
        .subscriptions_added
        .push(source("source-2", "New Feed"));
    delta
        .subscriptions_updated
        .push(source("source-1", "Updated Feed"));
    delta.subscriptions_removed.push(SourceRemoval {
        source_id: "source-removed".to_string(),
    });
    delta.content_added.push(summary(
        "new",
        "source-2",
        "New article",
        ReadingState::Unread,
    ));
    delta.content_updated.push(summary(
        "existing",
        "source-1",
        "Updated title",
        ReadingState::Unread,
    ));
    delta.state_changed.push(ArticleStateChange {
        article_id: "existing".to_string(),
        state: ArticleState {
            reading_state: ReadingState::Read,
            read_later: false,
            starred: true,
            dismissed: false,
        },
    });
    let application = apply_delta(&previous, delta);
    assert!(application.subscriptions_changed);
    let updated = application.snapshot;
    assert_eq!(updated.sources.len(), 2);
    assert_eq!(
        updated
            .sources
            .iter()
            .find(|entry| entry.source_id == "source-1")
            .map(|entry| entry.title.as_str()),
        Some("Updated Feed")
    );
    assert!(
        updated
            .sources
            .iter()
            .any(|entry| entry.source_id == "source-2")
    );
    assert_eq!(updated.articles.len(), 2);
    let existing = updated
        .articles
        .iter()
        .find(|article| article.article_id == "existing")
        .expect("existing article");
    assert_eq!(existing.title, "Updated title");
    assert_eq!(existing.state.reading_state, ReadingState::Read);
    assert!(existing.state.starred);
    assert!(
        updated
            .articles
            .iter()
            .any(|article| article.article_id == "new")
    );
    assert!(
        !updated
            .articles
            .iter()
            .any(|article| article.article_id == "removed")
    );
}

#[tokio::test]
async fn baseline_token_reads_empty_changes_response() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "changes": {},
            "nextToken": "st-baseline"
        })))
        .mount(&server)
        .await;
    let token = test_client(&server)
        .baseline_token()
        .await
        .expect("baseline");
    assert_eq!(token.as_deref(), Some("st-baseline"));
}

#[tokio::test]
async fn refresh_outcome_parses_sync_failures() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "failures": [{"sourceId": "source-1", "code": "unavailable"}]
        })))
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect("outcome");
    assert_eq!(
        outcome.failures,
        vec![RefreshFailure {
            source_id: Some("source-1".to_string()),
            category: BackendErrorCategory::Unavailable,
        }]
    );
}

#[tokio::test]
async fn accepted_refresh_follows_job_and_retry_after() {
    let server = MockServer::start().await;
    let job_calls = Arc::new(AtomicUsize::new(0));
    let job_calls_for_response = Arc::clone(&job_calls);
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("location", "/api/misc.php/CalmColumn/v1/refresh/job-1")
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-1"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            assert_eq!(
                request.url.path(),
                "/api/misc.php/CalmColumn/v1/refresh/job-1"
            );
            job_calls_for_response.fetch_add(1, Ordering::SeqCst);
            ResponseTemplate::new(200).set_body_json(json!({
                "jobId": "job-1",
                "status": "completed",
                "failures": []
            }))
        })
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect("accepted");
    assert_eq!(outcome.failures, Vec::new());
    assert_eq!(job_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn accepted_refresh_falls_back_to_job_path_without_location() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-2"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "jobId": "job-2",
            "status": "completed",
            "failures": []
        })))
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect("accepted");
    assert_eq!(outcome.failures, Vec::new());
}

#[tokio::test]
async fn accepted_refresh_rejects_cross_origin_status_location() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("location", "https://evil.example/refresh/job-1")
                .set_body_json(json!({"jobId": "job-1"})),
        )
        .mount(&server)
        .await;
    let error = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect_err("cross-origin rejected");
    assert_eq!(error.category, BackendErrorCategory::Internal);
}

#[test]
fn refresh_location_validation_accepts_same_origin_and_rejects_other_targets() {
    let refresh_url = Url::parse("https://reader.example/api/misc.php/CalmColumn/v1/refresh")
        .expect("refresh url");
    let status_url = Url::parse("https://reader.example/api/misc.php/CalmColumn/v1/refresh/job-1")
        .expect("status url");
    assert!(
        validate_refresh_location(
            &refresh_url,
            &status_url,
            Some("/api/misc.php/CalmColumn/v1/refresh/job-1")
        )
        .is_ok()
    );
    assert!(validate_refresh_location(&refresh_url, &status_url, Some("refresh/job-1")).is_ok());
    assert!(validate_refresh_location(&refresh_url, &status_url, None).is_ok());
    assert!(
        validate_refresh_location(
            &refresh_url,
            &status_url,
            Some("https://evil.example/refresh/job-1")
        )
        .is_err()
    );
    assert!(
        validate_refresh_location(
            &refresh_url,
            &status_url,
            Some("/api/misc.php/CalmColumn/v1/refresh/job-2")
        )
        .is_err()
    );
    assert!(
        validate_refresh_location(
            &refresh_url,
            &status_url,
            Some("/api/misc.php/CalmColumn/v1/refresh/job-1?x=1")
        )
        .is_err()
    );
}

#[tokio::test]
async fn async_refresh_polls_until_completed_and_maps_failures() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-1"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(move |_request: &Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(200)
                    .insert_header("retry-after", "0")
                    .set_body_json(json!({"jobId": "job-1", "status": "running", "failures": []}))
            } else {
                ResponseTemplate::new(200).set_body_json(json!({
                    "jobId": "job-1",
                    "status": "completed",
                    "failures": [{"sourceId": "source-2", "code": "rateLimited"}]
                }))
            }
        })
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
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

#[tokio::test]
async fn async_refresh_follows_failure_pages() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-1"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                assert_eq!(
                    request.url.path(),
                    "/api/misc.php/CalmColumn/v1/refresh/job-1"
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "jobId": "job-1",
                    "status": "completed",
                    "failures": [{"sourceId": "source-1", "code": "unavailable"}],
                    "links": {"next": "job-1/failures?cursor=failures-page-2"}
                }))
            } else {
                assert_eq!(
                    request.url.path(),
                    "/api/misc.php/CalmColumn/v1/refresh/job-1/failures"
                );
                assert!(
                    request
                        .url
                        .query_pairs()
                        .any(|(key, value)| key == "cursor" && value == "failures-page-2")
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "items": [
                        {"sourceId": "source-2", "code": "rateLimited"},
                        {"sourceId": "source-3", "code": "vendor.custom"}
                    ]
                }))
            }
        })
        .mount(&server)
        .await;
    let outcome = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect("completed");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        outcome.failures,
        vec![
            RefreshFailure {
                source_id: Some("source-1".to_string()),
                category: BackendErrorCategory::Unavailable,
            },
            RefreshFailure {
                source_id: Some("source-2".to_string()),
                category: BackendErrorCategory::RateLimited,
            },
            RefreshFailure {
                source_id: Some("source-3".to_string()),
                category: BackendErrorCategory::Internal,
            },
        ]
    );
}

#[tokio::test]
async fn async_refresh_rejects_failure_link_resolved_from_job_status_url() {
    let server = MockServer::start().await;
    let job_calls = Arc::new(AtomicUsize::new(0));
    let job_calls_for_response = Arc::clone(&job_calls);
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-1"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(move |request: &Request| {
            assert_eq!(
                request.url.path(),
                "/api/misc.php/CalmColumn/v1/refresh/job-1"
            );
            job_calls_for_response.fetch_add(1, Ordering::SeqCst);
            ResponseTemplate::new(200).set_body_json(json!({
                "jobId": "job-1",
                "status": "completed",
                "failures": [],
                "links": {"next": "?cursor=failures-page-2"}
            }))
        })
        .mount(&server)
        .await;
    let error = test_client(&server)
        .refresh("refresh-key")
        .await
        .expect_err("wrong failure base");
    assert_eq!(error.category, BackendErrorCategory::Internal);
    assert_eq!(job_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn retry_after_duration_parses_seconds_and_ignores_invalid_values() {
    assert_eq!(retry_after_duration(Some(5)), Some(Duration::from_secs(5)));
    assert_eq!(retry_after_duration(None), None);
    assert_eq!(retry_after_duration(Some(-1)), None);
}

#[test]
fn pending_refresh_idempotency_key_is_persisted_until_refresh_completes() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(directory.path().to_path_buf()));
    let scope = BackendScope {
        account: AccountRef {
            connection_id: ConnectionId("freshrss:https://reader.example".to_string()),
            user_id: "user-1".to_string(),
        },
        session: Session {
            session_ref: SessionRef("session-1".to_string()),
            connection_id: ConnectionId("freshrss:https://reader.example".to_string()),
            identity: UserIdentity {
                user_id: "user-1".to_string(),
                display_name: None,
                username: Some("reader".to_string()),
                avatar: None,
            },
        },
    };
    storage
        .save_accounts(&[SavedAccount {
            account: scope.account.clone(),
            service_id: "freshrss-extension".to_string(),
            backend_kind: "freshrss".to_string(),
            display_address: "https://reader.example".to_string(),
            identity: scope.session.identity.clone(),
            has_stored_access: true,
        }])
        .expect("save account");
    let adapter = FreshRssBackendAdapter::new(FreshRssSessionAccess::default(), storage.clone())
        .expect("adapter");
    let mut state = FreshRssSyncState::default();

    let first = adapter
        .prepare_refresh_key(&scope, &mut state)
        .expect("first key");
    assert_eq!(
        storage
            .load_feed_snapshot(&scope.account)
            .expect("snapshot"),
        None
    );
    let pending = adapter.load_sync_state(&scope).expect("pending state");
    assert_eq!(
        pending.pending_refresh_idempotency_key.as_deref(),
        Some(first.as_str())
    );

    let reused = adapter
        .prepare_refresh_key(&scope, &mut state)
        .expect("reused key");
    assert_eq!(reused, first);

    state.sync_token = Some("st-token".to_string());
    state.subscriptions_etag = Some("\"etag-1\"".to_string());
    state.pending_refresh_idempotency_key = None;
    adapter
        .save_sync_state(&scope, &state)
        .expect("save completed state");
    let next = adapter
        .prepare_refresh_key(&scope, &mut state)
        .expect("next key");
    assert_ne!(next, first);
    let stored = adapter.load_sync_state(&scope).expect("next state");
    assert_eq!(stored.sync_token.as_deref(), Some("st-token"));
    assert_eq!(stored.subscriptions_etag.as_deref(), Some("\"etag-1\""));
    assert_eq!(
        stored.pending_refresh_idempotency_key.as_deref(),
        Some(next.as_str())
    );
}

#[tokio::test]
async fn async_refresh_terminal_failures_request_pending_key_clear() {
    let failed_server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-failed"})),
        )
        .mount(&failed_server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "jobId": "job-failed",
            "status": "failed",
            "failures": []
        })))
        .mount(&failed_server)
        .await;
    let failure = test_client(&failed_server)
        .refresh_with_outcome("refresh-key")
        .await
        .expect_err("failed job");
    assert_eq!(failure.error.category, BackendErrorCategory::Unavailable);
    assert!(failure.clear_pending_key);

    let missing_server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-missing"})),
        )
        .mount(&missing_server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "type": "urn:calmcolumn:problem:not-found",
            "title": "Not found",
            "status": 404,
            "code": "notFound"
        })))
        .mount(&missing_server)
        .await;
    let failure = test_client(&missing_server)
        .refresh_with_outcome("refresh-key")
        .await
        .expect_err("missing status");
    assert_eq!(failure.error.category, BackendErrorCategory::NotFound);
    assert!(failure.clear_pending_key);

    let unavailable_server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(202)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"jobId": "job-unavailable"})),
        )
        .mount(&unavailable_server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({
            "type": "urn:calmcolumn:problem:unavailable",
            "title": "Unavailable",
            "status": 503,
            "code": "unavailable"
        })))
        .mount(&unavailable_server)
        .await;
    let failure = test_client(&unavailable_server)
        .refresh_with_outcome("refresh-key")
        .await
        .expect_err("temporarily unavailable status");
    assert_eq!(failure.error.category, BackendErrorCategory::Unavailable);
    assert!(!failure.clear_pending_key);
}

#[test]
fn clearing_pending_refresh_key_preserves_snapshot_and_sync_state() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(directory.path().to_path_buf()));
    let scope = BackendScope {
        account: AccountRef {
            connection_id: ConnectionId("freshrss:https://reader.example".to_string()),
            user_id: "user-1".to_string(),
        },
        session: Session {
            session_ref: SessionRef("session-1".to_string()),
            connection_id: ConnectionId("freshrss:https://reader.example".to_string()),
            identity: UserIdentity {
                user_id: "user-1".to_string(),
                display_name: None,
                username: Some("reader".to_string()),
                avatar: None,
            },
        },
    };
    storage
        .save_accounts(&[SavedAccount {
            account: scope.account.clone(),
            service_id: "freshrss-extension".to_string(),
            backend_kind: "freshrss".to_string(),
            display_address: "https://reader.example".to_string(),
            identity: scope.session.identity.clone(),
            has_stored_access: true,
        }])
        .expect("save account");
    let adapter = FreshRssBackendAdapter::new(FreshRssSessionAccess::default(), storage.clone())
        .expect("adapter");
    let cached = FeedSnapshot {
        sources: vec![source("source-1", "Field Notes")],
        articles: vec![summary(
            "article-1",
            "source-1",
            "Cached",
            ReadingState::Unread,
        )],
    };
    storage
        .save_feed_snapshot(&scope.account, &cached)
        .expect("save snapshot");
    let mut state = FreshRssSyncState {
        sync_token: Some("st-token".to_string()),
        subscriptions_etag: Some("\"etag-1\"".to_string()),
        pending_refresh_idempotency_key: Some("pending-key".to_string()),
    };
    adapter
        .save_sync_state(&scope, &state)
        .expect("save pending state");

    adapter
        .clear_pending_refresh_key(&scope, &mut state)
        .expect("clear pending key");

    let stored = storage
        .load_feed_snapshot(&scope.account)
        .expect("load snapshot")
        .expect("snapshot");
    assert_eq!(stored, cached);
    let stored_state = adapter.load_sync_state(&scope).expect("sync state");
    assert!(stored_state.pending_refresh_idempotency_key.is_none());
    assert_eq!(stored_state.sync_token.as_deref(), Some("st-token"));
    assert_eq!(
        stored_state.subscriptions_etag.as_deref(),
        Some("\"etag-1\"")
    );
}
