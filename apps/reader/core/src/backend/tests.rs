use super::*;

fn article(id: &str, published_at: &str, state: ArticleState) -> ArticleSummary {
    ArticleSummary {
        article_id: id.to_string(),
        source_id: "source-1".to_string(),
        title: id.to_string(),
        published_at: published_at.to_string(),
        excerpt: None,
        original_url: None,
        state,
    }
}

fn state(reading_state: ReadingState) -> ArticleState {
    ArticleState {
        reading_state,
        read_later: false,
        starred: false,
        dismissed: false,
    }
}

#[test]
fn list_feed_page_filters_and_pages_newest_first() {
    let mut read_later = state(ReadingState::Unread);
    read_later.read_later = true;
    let mut dismissed = state(ReadingState::Unread);
    dismissed.dismissed = true;
    let snapshot = FeedSnapshot {
        sources: Vec::new(),
        articles: vec![
            article("a", "2026-01-01T00:00:00Z", state(ReadingState::Read)),
            article("b", "2026-01-03T00:00:00Z", state(ReadingState::Unread)),
            article("c", "2026-01-02T00:00:00Z", read_later),
            article("d", "2026-01-04T00:00:00Z", dismissed),
        ],
    };
    let first = list_feed_page(
        &snapshot,
        &FeedQuery {
            show_read: false,
            cursor: None,
            limit: Some(1),
        },
    )
    .expect("first page");
    assert_eq!(first.items.len(), 1);
    assert_eq!(first.items[0].article_id, "b");
    assert!(first.next_cursor.is_none());

    let with_read = list_feed_page(
        &snapshot,
        &FeedQuery {
            show_read: true,
            cursor: None,
            limit: Some(1),
        },
    )
    .expect("first page with read");
    assert_eq!(with_read.items[0].article_id, "b");
    let cursor = with_read.next_cursor.expect("next cursor");
    let second = list_feed_page(
        &snapshot,
        &FeedQuery {
            show_read: true,
            cursor: Some(cursor),
            limit: Some(5),
        },
    )
    .expect("second page");
    assert_eq!(second.items[0].article_id, "a");
}

#[test]
fn list_feed_page_rejects_malformed_cursor() {
    let error = list_feed_page(
        &FeedSnapshot::default(),
        &FeedQuery {
            show_read: false,
            cursor: Some("not-a-cursor".to_string()),
            limit: None,
        },
    )
    .expect_err("invalid cursor");
    assert_eq!(error.category, BackendErrorCategory::Validation);
}
