use calmcolumn_greader_runtime::models::{Alternate, Item, Origin, Summary};

use super::*;
use calmcolumn_reader_core::EXCERPT_CHARS;

#[test]
fn greader_item_maps_to_opaque_article_with_state() {
    let item = Item {
        origin: Origin {
            stream_id: "feed/1".to_string(),
            title: "Field Notes".to_string(),
            html_url: None,
        },
        updated: None,
        id: "tag:google.com,2005:reader/item/abc".to_string(),
        categories: vec![
            "user/-/state/com.google/read".to_string(),
            "user/-/state/com.google/starred".to_string(),
        ],
        author: None,
        alternate: vec![Alternate {
            href: "https://example.com/post".to_string(),
        }],
        timestamp_usec: None,
        crawl_time_msec: None,
        published: Some(1_700_000_000),
        title: Some("A title".to_string()),
        content: Some(Summary {
            content: "<p>Hello <strong>world</strong></p>".to_string(),
            direction: None,
        }),
        enclosure: None,
    };
    let article = article_from_item(&item, "source-id");
    assert_eq!(article.article_id, opaque_id("article", &item.id));
    assert_ne!(article.article_id, item.id);
    assert_eq!(article.source_id, "source-id");
    assert_eq!(article.state.reading_state, ReadingState::Read);
    assert!(article.state.starred);
    assert!(!article.state.dismissed);
    assert_eq!(article.excerpt.as_deref(), Some("Hello world"));
    assert_eq!(
        article.original_url.as_deref(),
        Some("https://example.com/post")
    );
    assert_eq!(article.published_at, "2023-11-14T22:13:20Z");
}

#[test]
fn greader_excerpt_collapses_whitespace_and_truncates() {
    let html = format!("<p>{}</p>", "word ".repeat(100));
    let excerpt = plain_excerpt(&html);
    assert!(excerpt.ends_with('…'));
    assert!(excerpt.chars().count() <= EXCERPT_CHARS);
}

#[test]
fn greader_excerpt_keeps_link_labels_without_decorations_or_image_alt_text() {
    let html = "<p>Article URL: <a href=\"https://example.com/post\">https://example.com/post</a></p><p>Comments URL: <a href=\"https://example.com/comments\">Comments</a></p><figure><img src=\"x.png\" alt=\"ignored caption\"></figure><p>Next paragraph</p>";
    let excerpt = plain_excerpt(html);
    assert_eq!(
        excerpt,
        "Article URL: https://example.com/post Comments URL: Comments Next paragraph"
    );
}

#[test]
fn greader_title_decodes_freshrss_fullwidth_punctuation() {
    assert_eq!(
        decode_greader_title("Where’s Your Ed At ＆ Friends"),
        "Where's Your Ed At & Friends"
    );
    assert_eq!(decode_greader_title("C++： A ／ B？"), "C++： A / B?");
}

fn snapshot_source(id: &str) -> calmcolumn_reader_core::Source {
    calmcolumn_reader_core::Source {
        source_id: id.to_string(),
        title: id.to_string(),
        site_url: None,
        feed_url: None,
        icon_url: None,
    }
}

fn snapshot_article(id: &str, source_id: &str, state: ArticleState) -> ArticleSummary {
    ArticleSummary {
        article_id: id.to_string(),
        source_id: source_id.to_string(),
        title: id.to_string(),
        published_at: "2026-01-02T00:00:00Z".to_string(),
        excerpt: None,
        original_url: None,
        state,
    }
}

#[test]
fn greader_snapshot_deduplicates_repeated_article_ids() {
    let article = snapshot_article(
        "repeat",
        "source-1",
        ArticleState {
            reading_state: ReadingState::Unread,
            read_later: false,
            starred: false,
            dismissed: false,
        },
    );
    let deduped = dedupe_articles(vec![
        article.clone(),
        snapshot_article("unique", "source-1", article.state.clone()),
        article,
    ]);

    assert_eq!(
        deduped
            .iter()
            .map(|article| article.article_id.as_str())
            .collect::<Vec<_>>(),
        vec!["repeat", "unique"]
    );
}

#[test]
fn greader_refresh_keeps_omitted_articles_and_preserves_local_state() {
    use calmcolumn_reader_core::{ArticleState, FeedSnapshot, ReadingState};

    let previous = FeedSnapshot {
        sources: vec![
            snapshot_source("source-1"),
            snapshot_source("source-removed"),
        ],
        articles: vec![
            snapshot_article(
                "existing",
                "source-1",
                ArticleState {
                    reading_state: ReadingState::InProgress,
                    read_later: true,
                    starred: false,
                    dismissed: true,
                },
            ),
            snapshot_article(
                "omitted",
                "source-1",
                ArticleState {
                    reading_state: ReadingState::Read,
                    read_later: true,
                    starred: false,
                    dismissed: false,
                },
            ),
            snapshot_article(
                "removed-source",
                "source-removed",
                ArticleState {
                    reading_state: ReadingState::Unread,
                    read_later: false,
                    starred: false,
                    dismissed: false,
                },
            ),
        ],
    };
    let fetched = FeedSnapshot {
        sources: vec![snapshot_source("source-1")],
        articles: vec![
            snapshot_article(
                "existing",
                "source-1",
                ArticleState {
                    reading_state: ReadingState::Unread,
                    read_later: false,
                    starred: true,
                    dismissed: false,
                },
            ),
            snapshot_article(
                "new",
                "source-1",
                ArticleState {
                    reading_state: ReadingState::Unread,
                    read_later: false,
                    starred: false,
                    dismissed: false,
                },
            ),
        ],
    };

    let merged = merge_snapshots(&previous, fetched);

    assert_eq!(merged.sources.len(), 1);
    assert_eq!(merged.articles.len(), 3);
    let existing = merged
        .articles
        .iter()
        .find(|article| article.article_id == "existing")
        .expect("existing");
    assert_eq!(existing.state.reading_state, ReadingState::InProgress);
    assert!(existing.state.read_later);
    assert!(existing.state.dismissed);
    assert!(existing.state.starred);
    assert!(
        merged
            .articles
            .iter()
            .any(|article| article.article_id == "omitted")
    );
    assert!(
        !merged
            .articles
            .iter()
            .any(|article| article.article_id == "removed-source")
    );
}
