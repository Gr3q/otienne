use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use otium_reader_core::{
    AccountRef, ConnectionId, ReadingState, SavedAccount, Session, SessionRef, SqliteAppStorage,
    UserIdentity,
};
use reqwest::header::{HeaderValue, LOCATION, RETRY_AFTER};
use serde_json::json;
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
    let no_headers = HeaderMap::new();
    let error = problem_error(
        StatusCode::UNAUTHORIZED,
        &no_headers,
        br#"{"type":"urn:otium:problem:session-expired","code":"sessionExpired"}"#,
    );
    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
    let fallback = problem_error(
        StatusCode::TOO_MANY_REQUESTS,
        &headers(&[(RETRY_AFTER.as_str(), "5")]),
        b"",
    );
    assert_eq!(fallback.category, BackendErrorCategory::RateLimited);
    assert_eq!(fallback.retry_after_seconds, Some(5));
    let expired = problem_error(
        StatusCode::CONFLICT,
        &no_headers,
        br#"{"type":"urn:otium:problem:sync-token-expired","code":"syncTokenExpired"}"#,
    );
    assert_eq!(expired.category, BackendErrorCategory::Conflict);
    let vendor = problem_error(
        StatusCode::CONFLICT,
        &no_headers,
        br#"{"code":"vendor.custom"}"#,
    );
    assert_eq!(vendor.category, BackendErrorCategory::Conflict);
    let body_retry = problem_error(
        StatusCode::SERVICE_UNAVAILABLE,
        &no_headers,
        br#"{"code":"unavailable","retryAfter":3}"#,
    );
    assert_eq!(body_retry.category, BackendErrorCategory::Unavailable);
    assert_eq!(body_retry.retry_after_seconds, Some(3));
    let header_retry = problem_error(
        StatusCode::SERVICE_UNAVAILABLE,
        &headers(&[(RETRY_AFTER.as_str(), "0")]),
        br#"{"code":"unavailable"}"#,
    );
    assert_eq!(header_retry.retry_after_seconds, Some(0));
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
    let fetched = fetch_subscriptions(&client, &server.uri(), "token", None)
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
        .respond_with(move |request: &wiremock::Request| {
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
    let client = Client::builder().build().expect("client");
    let fetched = fetch_subscriptions(&client, &server.uri(), "token", Some("\"etag-1\""))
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
    let client = Client::builder().build().expect("client");
    let fetched = fetch_subscriptions(&client, &server.uri(), "token", None)
        .await
        .expect("subscriptions");
    let SubscriptionsFetch::Full { sources, etag } = fetched else {
        panic!("expected full subscriptions");
    };
    assert_eq!(sources.len(), 1);
    assert_eq!(etag.as_deref(), Some("\"etag-2\""));
}

#[test]
fn contract_changes_fixture_deserializes_removed_subscription() {
    let page: ChangePageResponse = serde_json::from_str(include_str!(
        "../../../../../contracts/backend/openapi/fixtures/change-removed-subscription.json"
    ))
    .expect("contract fixture");
    let subscriptions = page.changes.subscriptions.expect("subscriptions changes");
    assert_eq!(subscriptions.removed.len(), 1);
    assert_eq!(subscriptions.removed[0].source_id, "src_example");
    assert_eq!(page.next_token.as_deref(), Some("st_example"));
}

#[test]
fn capabilities_parse_delta_sync_and_ignore_unknown_flags() {
    let enabled = parse_capabilities(
        br#"{"capabilities":{"deltaSync":{"available":true},"tags":{"available":false}}}"#,
    )
    .expect("capabilities");
    assert!(enabled.delta_sync);
    let old = parse_capabilities(br#"{"capabilities":{"serverPreferences":{"available":false}}}"#)
        .expect("old capabilities");
    assert!(!old.delta_sync);
}

#[tokio::test]
async fn fetch_changes_follows_pagination_links() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &wiremock::Request| {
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
    let client = Client::builder().build().expect("client");
    let result = fetch_changes(&client, &server.uri(), "token", "st-old")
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
        sync_token: Some("st-old".to_string()),
        subscriptions_etag: Some("\"etag-1\"".to_string()),
        initialized: true,
        pending_refresh_idempotency_key: None,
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
    delta.state_changed.push(ArticleStateChangeResponse {
        article_id: "existing".to_string(),
        state: ArticleState {
            reading_state: ReadingState::Read,
            read_later: false,
            starred: true,
            dismissed: false,
        },
    });
    let updated = apply_delta(&previous, delta, "st-new".to_string());
    assert!(updated.initialized);
    assert!(updated.pending_refresh_idempotency_key.is_none());
    assert_eq!(updated.sync_token.as_deref(), Some("st-new"));
    assert!(updated.subscriptions_etag.is_none());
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
    let client = Client::builder().build().expect("client");
    let token = fetch_baseline_token(&client, &server.uri(), "token")
        .await
        .expect("baseline");
    assert_eq!(token.as_deref(), Some("st-baseline"));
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

#[tokio::test]
async fn async_refresh_follows_failure_pages() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .respond_with(move |request: &wiremock::Request| {
            if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(200).set_body_json(json!({
                    "jobId": "job-1",
                    "status": "completed",
                    "failures": [{"sourceId": "source-1", "code": "unavailable"}],
                    "links": {"next": "?cursor=failures-page-2"}
                }))
            } else {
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

    let first = adapter
        .prepare_refresh_key(&scope, None)
        .expect("first key");
    let pending = storage
        .load_feed_snapshot(&scope.account)
        .expect("load snapshot")
        .expect("pending snapshot");
    assert!(!pending.initialized);
    assert_eq!(
        pending.pending_refresh_idempotency_key.as_deref(),
        Some(first.as_str())
    );

    let reused = adapter
        .prepare_refresh_key(&scope, Some(&pending))
        .expect("reused key");
    assert_eq!(reused, first);

    let completed = FeedSnapshot {
        initialized: true,
        ..FeedSnapshot::default()
    };
    let next = adapter
        .prepare_refresh_key(&scope, Some(&completed))
        .expect("next key");
    assert_ne!(next, first);
    let stored = storage
        .load_feed_snapshot(&scope.account)
        .expect("load snapshot")
        .expect("pending snapshot");
    assert!(stored.initialized);
    assert_eq!(
        stored.pending_refresh_idempotency_key.as_deref(),
        Some(next.as_str())
    );
}
