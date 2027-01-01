use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use otium_reader_core::{
    AppStorage, ArticleState, ArticleSummary, ConnectionId, FeedSnapshot, ReadingState,
    SavedAccount, SourceFetchState, SqliteAppStorage,
};
use tempfile::tempdir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::*;
use otium_reader_core::{AccountRef, Session, SessionRef, UserIdentity};

const RSS_V1: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel>
<title>Feed V1</title>
<link>https://feed.example/</link>
<item>
<title>First item</title>
<link>https://feed.example/one</link>
<guid>item-1</guid>
<pubDate>Wed, 31 Dec 2026 12:00:00 GMT</pubDate>
<description><![CDATA[<p>First summary</p>]]></description>
</item>
</channel></rss>"#;

const RSS_V2: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel>
<title>Feed V2</title>
<link>https://feed.example/</link>
<item>
<title>First item updated</title>
<link>https://feed.example/one</link>
<guid>item-1</guid>
<pubDate>Wed, 31 Dec 2026 12:00:00 GMT</pubDate>
<description><![CDATA[<p>Updated summary</p>]]></description>
</item>
<item>
<title>Second item</title>
<link>https://feed.example/two</link>
<guid>item-2</guid>
<pubDate>Thu, 31 Dec 2026 13:00:00 GMT</pubDate>
<description><![CDATA[<p>Second summary</p>]]></description>
</item>
</channel></rss>"#;

fn scope(user_id: &str) -> BackendScope {
    BackendScope {
        account: AccountRef {
            connection_id: ConnectionId("local".to_string()),
            user_id: user_id.to_string(),
        },
        session: Session {
            session_ref: SessionRef("local-session".to_string()),
            connection_id: ConnectionId("local".to_string()),
            identity: UserIdentity {
                user_id: user_id.to_string(),
                display_name: Some(user_id.to_string()),
                username: Some(user_id.to_string()),
                avatar: None,
            },
        },
    }
}

fn storage_for(user_id: &str) -> (tempfile::TempDir, Arc<SqliteAppStorage>) {
    let directory = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(directory.path().to_path_buf()));
    let scope = scope(user_id);
    storage
        .save_accounts(&[SavedAccount {
            account: scope.account,
            service_id: "local".to_string(),
            backend_kind: "local".to_string(),
            display_address: String::new(),
            identity: scope.session.identity,
            has_stored_access: true,
        }])
        .expect("save account");
    (directory, storage)
}

fn feed_source(url: String) -> Source {
    Source {
        source_id: "source-1".to_string(),
        title: "Test feed".to_string(),
        site_url: None,
        feed_url: Some(url),
        icon_url: None,
    }
}

#[tokio::test]
async fn local_adapter_without_seed_stays_empty() {
    let (_directory, storage) = storage_for("maya");
    let adapter = LocalBackendAdapter::new(Arc::clone(&storage) as Arc<dyn AppStorage>, false)
        .expect("adapter");
    let scope = scope("maya");
    adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("initial snapshot");
    let snapshot = storage
        .load_feed_snapshot(&scope.account)
        .expect("snapshot load")
        .expect("saved snapshot");
    assert!(snapshot.initialized);
    assert_eq!(snapshot.sources.len(), 0);
    assert_eq!(
        adapter.list_sources(&scope).await.expect("sources").len(),
        0
    );
    assert_eq!(
        adapter
            .list_feed(&scope, &FeedQuery::default(),)
            .await
            .expect("page")
            .items
            .len(),
        0
    );
}

#[tokio::test]
async fn local_adapter_seeds_fixture_sources_without_fetching() {
    let (_directory, storage) = storage_for("maya");
    let adapter = LocalBackendAdapter::new(storage, true).expect("adapter");
    let scope = scope("maya");
    let sources = adapter.list_sources(&scope).await.expect("sources");
    assert_eq!(sources.len(), 6);
    assert!(sources.iter().all(|source| source.feed_url.is_some()));
    let page = adapter
        .list_feed(
            &scope,
            &FeedQuery {
                show_read: false,
                cursor: None,
                limit: Some(10),
                ..FeedQuery::default()
            },
        )
        .await
        .expect("page");
    assert_eq!(page.items, Vec::new());
}

#[tokio::test]
async fn local_adapter_fetches_initial_snapshot_and_refreshes_explicitly() {
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_for_response = Arc::clone(&calls);
    Mock::given(method("GET"))
        .and(path("/feed"))
        .respond_with(move |_request: &Request| {
            let body = if calls_for_response.fetch_add(1, Ordering::SeqCst) == 0 {
                RSS_V1
            } else {
                RSS_V2
            };
            ResponseTemplate::new(200)
                .insert_header("etag", "\"v1\"")
                .set_body_string(body)
        })
        .mount(&server)
        .await;

    let (_directory, storage) = storage_for("maya");
    let adapter = LocalBackendAdapter::with_seed_sources(
        Arc::clone(&storage) as Arc<dyn AppStorage>,
        vec![feed_source(format!("{}/feed", server.uri()))],
    )
    .expect("adapter");
    let scope = scope("maya");

    adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("initial snapshot");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let snapshot = storage
        .load_feed_snapshot(&scope.account)
        .expect("snapshot load")
        .expect("saved snapshot");
    assert_eq!(snapshot.sources[0].title, "Feed V1");
    assert_eq!(snapshot.articles.len(), 1);
    assert_eq!(snapshot.articles[0].title, "First item");
    assert_eq!(
        snapshot.articles[0].excerpt.as_deref(),
        Some("First summary")
    );
    let states = storage
        .load_source_fetch_states(&scope.account)
        .expect("states load");
    assert_eq!(
        states
            .get("source-1")
            .and_then(|state| state.etag.as_deref()),
        Some("\"v1\"")
    );
    assert!(states["source-1"].final_url.is_some());

    adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("second ensure");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    adapter.refresh(&scope).await.expect("refresh");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let refreshed = storage
        .load_feed_snapshot(&scope.account)
        .expect("snapshot load")
        .expect("saved snapshot");
    assert_eq!(refreshed.sources[0].title, "Feed V2");
    assert_eq!(refreshed.articles.len(), 2);
    let first = refreshed
        .articles
        .iter()
        .find(|article| article.title == "First item updated")
        .expect("updated first item");
    assert_eq!(first.excerpt.as_deref(), Some("Updated summary"));
    assert_eq!(first.state.reading_state, ReadingState::Unread);
    let page = adapter
        .list_feed(&scope, &FeedQuery::default())
        .await
        .expect("page");
    assert_eq!(page.items[0].title, "Second item");
}

#[tokio::test]
async fn local_adapter_returns_partial_failures_and_keeps_successful_updates() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/ok"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RSS_V1))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/down"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let (_directory, storage) = storage_for("maya");
    let scope = scope("maya");
    let sources = vec![
        Source {
            source_id: "source-ok".to_string(),
            title: "OK feed".to_string(),
            site_url: None,
            feed_url: Some(format!("{}/ok", server.uri())),
            icon_url: None,
        },
        Source {
            source_id: "source-down".to_string(),
            title: "Down feed".to_string(),
            site_url: None,
            feed_url: Some(format!("{}/down", server.uri())),
            icon_url: None,
        },
    ];
    let adapter = LocalBackendAdapter::with_seed_sources(
        Arc::clone(&storage) as Arc<dyn AppStorage>,
        sources,
    )
    .expect("adapter");

    let outcome = adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect("partial initial snapshot");
    assert_eq!(
        outcome.failures,
        vec![RefreshFailure {
            source_id: Some("source-down".to_string()),
            category: BackendErrorCategory::Unavailable,
        }]
    );
    let snapshot = storage
        .load_feed_snapshot(&scope.account)
        .expect("snapshot load")
        .expect("saved snapshot");
    assert_eq!(snapshot.sources.len(), 2);
    assert_eq!(snapshot.articles.len(), 1);
    assert_eq!(snapshot.articles[0].source_id, "source-ok");
}

#[tokio::test]
async fn local_adapter_keeps_saved_snapshot_when_all_sources_fail() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/feed"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let (_directory, storage) = storage_for("maya");
    let scope = scope("maya");
    let snapshot = FeedSnapshot {
        sources: vec![feed_source(format!("{}/feed", server.uri()))],
        articles: vec![ArticleSummary {
            article_id: "article-1".to_string(),
            source_id: "source-1".to_string(),
            title: "Cached title".to_string(),
            published_at: "2026-12-31T12:00:00Z".to_string(),
            excerpt: Some("Cached summary".to_string()),
            original_url: None,
            state: ArticleState {
                reading_state: ReadingState::Read,
                read_later: false,
                starred: true,
                dismissed: false,
            },
        }],
        ..FeedSnapshot::default()
    };
    storage
        .save_feed_snapshot(&scope.account, &snapshot)
        .expect("save snapshot");
    let adapter = LocalBackendAdapter::with_seed_sources(
        Arc::clone(&storage) as Arc<dyn AppStorage>,
        snapshot.sources.clone(),
    )
    .expect("adapter");

    let error = adapter.refresh(&scope).await.expect_err("refresh error");
    assert_eq!(error.category, BackendErrorCategory::Unavailable);
    assert_eq!(
        storage.load_feed_snapshot(&scope.account).expect("load"),
        Some(snapshot)
    );
}

#[tokio::test]
async fn local_adapter_initial_fetch_failure_does_not_save_snapshot() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/feed"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let (_directory, storage) = storage_for("maya");
    let scope = scope("maya");
    let adapter = LocalBackendAdapter::with_seed_sources(
        Arc::clone(&storage) as Arc<dyn AppStorage>,
        vec![feed_source(format!("{}/feed", server.uri()))],
    )
    .expect("adapter");

    let error = adapter
        .ensure_initial_snapshot(&scope)
        .await
        .expect_err("initial snapshot error");
    assert_eq!(error.category, BackendErrorCategory::Unavailable);
    assert_eq!(
        storage.load_feed_snapshot(&scope.account).expect("load"),
        None
    );
    let unused: HashMap<String, SourceFetchState> = HashMap::new();
    assert!(
        storage
            .load_source_fetch_states(&scope.account)
            .expect("states")
            .eq(&unused)
    );
}
