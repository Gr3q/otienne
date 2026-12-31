use otium_greader_runtime::models::{Alternate, Item, Origin, Summary};

use super::*;
use otium_reader_core::EXCERPT_CHARS;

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
