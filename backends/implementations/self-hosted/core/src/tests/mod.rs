use std::collections::HashMap;

use calmcolumn_reader_core::{ArticleState, ReadingState};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

fn source(id: &str, url: String) -> Source {
    Source {
        source_id: id.to_string(),
        title: format!("Source {id}"),
        site_url: None,
        feed_url: Some(url),
        icon_url: None,
    }
}

const RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel>
<title>RSS Feed</title>
<link>https://rss.example/</link>
<item>
<title>RSS item</title>
<link>https://rss.example/post</link>
<guid>rss-1</guid>
<pubDate>Wed, 31 Dec 2026 12:00:00 GMT</pubDate>
<description><![CDATA[<p>Hello <a href="https://rss.example/post">link</a></p><figure><img src="x.png" alt="ignored"></figure>]]></description>
</item>
</channel></rss>"#;

const ATOM: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
<title>Atom Feed</title>
<link rel="alternate" href="https://atom.example/"/>
<entry>
<id>urn:atom:1</id>
<title>Atom item</title>
<updated>2026-12-31T11:00:00Z</updated>
<link rel="alternate" href="/post"/>
<summary type="html">&lt;p&gt;Atom summary&lt;/p&gt;</summary>
</entry>
</feed>"#;

const JSON_FEED: &str = r#"{
  "version": "https://jsonfeed.org/version/1.1",
  "title": "JSON Feed",
  "home_page_url": "https://json.example/",
  "items": [
    {
      "id": "json-1",
      "url": "https://json.example/post",
      "title": "JSON item",
      "content_text": "JSON body text",
      "date_published": "2026-12-31T10:00:00Z"
    }
  ]
}"#;

#[tokio::test]
async fn refresh_parses_supported_feed_formats_and_builds_summaries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/rss"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "\"rss-v1\"")
                .set_body_string(RSS),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/atom"))
        .respond_with(ResponseTemplate::new(200).set_body_string(ATOM))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(JSON_FEED))
        .mount(&server)
        .await;

    let sources = vec![
        source("rss", format!("{}/rss", server.uri())),
        source("atom", format!("{}/atom", server.uri())),
        source("json", format!("{}/json", server.uri())),
    ];
    let refresher = FeedRefresher::new().expect("refresher");
    let report = refresher.refresh(&sources, &[], &HashMap::new()).await;

    assert_eq!(report.failures, Vec::new());
    assert_eq!(report.sources.len(), 3);
    assert_eq!(report.sources[0].title, "RSS Feed");
    assert_eq!(
        report.sources[0].site_url.as_deref(),
        Some("https://rss.example/")
    );
    assert_eq!(
        report.sources[1].site_url.as_deref(),
        Some("https://atom.example/")
    );
    assert_eq!(report.articles.len(), 3);

    let rss = report
        .articles
        .iter()
        .find(|article| article.source_id == "rss")
        .expect("rss article");
    assert_eq!(rss.title, "RSS item");
    assert_eq!(rss.excerpt.as_deref(), Some("Hello link"));
    assert_eq!(
        rss.original_url.as_deref(),
        Some("https://rss.example/post")
    );
    assert_eq!(rss.published_at, "2026-12-31T12:00:00Z");

    let atom = report
        .articles
        .iter()
        .find(|article| article.source_id == "atom")
        .expect("atom article");
    assert_eq!(atom.title, "Atom item");
    assert_eq!(atom.excerpt.as_deref(), Some("Atom summary"));
    assert_eq!(
        atom.original_url.as_deref(),
        Some(format!("{}/post", server.uri()).as_str())
    );
    assert_eq!(atom.published_at, "2026-12-31T11:00:00Z");

    let json = report
        .articles
        .iter()
        .find(|article| article.source_id == "json")
        .expect("json article");
    assert_eq!(json.title, "JSON item");
    assert_eq!(json.excerpt.as_deref(), Some("JSON body text"));
    assert_eq!(json.published_at, "2026-12-31T10:00:00Z");

    assert_eq!(
        report
            .fetch_states
            .get("rss")
            .and_then(|state| state.etag.as_deref()),
        Some("\"rss-v1\"")
    );
}

#[tokio::test]
async fn refresh_uses_conditional_get_and_keeps_existing_articles_on_304() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/feed"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "\"v1\"")
                .set_body_string(ATOM),
        )
        .mount(&server)
        .await;

    let sources = vec![source("atom", format!("{}/feed", server.uri()))];
    let refresher = FeedRefresher::new().expect("refresher");
    let first = refresher.refresh(&sources, &[], &HashMap::new()).await;
    assert_eq!(first.failures, Vec::new());
    assert_eq!(first.articles.len(), 1);

    Mock::given(method("GET"))
        .and(path("/feed"))
        .and(header("If-None-Match", "\"v1\""))
        .respond_with(ResponseTemplate::new(304))
        .mount(&server)
        .await;
    let second = refresher
        .refresh(&sources, &first.articles, &first.fetch_states)
        .await;
    assert_eq!(second.failures, Vec::new());
    assert_eq!(second.articles, first.articles);
    assert_eq!(
        second
            .fetch_states
            .get("atom")
            .and_then(|state| state.etag.as_deref()),
        Some("\"v1\"")
    );
}

#[tokio::test]
async fn refresh_preserves_article_state_and_isolates_source_failures() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/ok"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RSS))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/down"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let existing_id = article_id("rss", "rss-1");
    let existing = ArticleSummary {
        article_id: existing_id.clone(),
        source_id: "rss".to_string(),
        title: "Old title".to_string(),
        published_at: "2026-12-31T12:00:00Z".to_string(),
        excerpt: None,
        original_url: None,
        state: ArticleState {
            reading_state: ReadingState::Read,
            read_later: true,
            starred: true,
            dismissed: false,
        },
    };
    let sources = vec![
        source("rss", format!("{}/ok", server.uri())),
        source("down", format!("{}/down", server.uri())),
    ];
    let refresher = FeedRefresher::new().expect("refresher");
    let report = refresher
        .refresh(&sources, &[existing], &HashMap::new())
        .await;

    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].source_id, "down");
    assert_eq!(
        report.failures[0].category,
        BackendErrorCategory::Unavailable
    );
    let article = report
        .articles
        .iter()
        .find(|article| article.article_id == existing_id)
        .expect("updated article");
    assert_eq!(article.title, "RSS item");
    assert_eq!(article.state.reading_state, ReadingState::Read);
    assert!(article.state.read_later);
    assert!(article.state.starred);
    assert!(!article.state.dismissed);
}

#[tokio::test]
async fn refresh_reports_malformed_feed_and_missing_url_as_failures() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broken"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not a feed"))
        .mount(&server)
        .await;
    let sources = vec![
        source("broken", format!("{}/broken", server.uri())),
        Source {
            source_id: "missing".to_string(),
            title: "Missing".to_string(),
            site_url: None,
            feed_url: None,
            icon_url: None,
        },
    ];
    let refresher = FeedRefresher::new().expect("refresher");
    let report = refresher.refresh(&sources, &[], &HashMap::new()).await;
    assert_eq!(report.failures.len(), 2);
    assert!(
        report
            .failures
            .iter()
            .all(|failure| failure.category == BackendErrorCategory::Validation)
    );
    assert_eq!(report.articles, Vec::new());
}
