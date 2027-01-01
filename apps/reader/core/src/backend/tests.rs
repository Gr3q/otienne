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
fn backend_error_serializes_optional_retry_after_metadata() {
    let without = BackendError::new(BackendErrorCategory::Unavailable);
    let without_value = serde_json::to_value(&without).expect("serialize backend error");
    assert_eq!(
        without_value,
        serde_json::json!({"category": "unavailable"})
    );

    let with = BackendError::new(BackendErrorCategory::RateLimited).with_retry_after(4);
    let with_value = serde_json::to_value(&with).expect("serialize retry metadata");
    assert_eq!(
        with_value,
        serde_json::json!({"category": "rateLimited", "retryAfterSeconds": 4})
    );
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
        ..FeedSnapshot::default()
    };
    let first = list_feed_page(
        &snapshot,
        &FeedQuery {
            show_read: false,
            cursor: None,
            limit: Some(1),
            ..FeedQuery::default()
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
            ..FeedQuery::default()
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
            ..FeedQuery::default()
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
            ..FeedQuery::default()
        },
    )
    .expect_err("invalid cursor");
    assert_eq!(error.category, BackendErrorCategory::Validation);
}

#[test]
fn list_feed_page_supports_reader_views_and_binds_cursors() {
    let in_progress = state(ReadingState::InProgress);
    let mut later_read = state(ReadingState::Read);
    later_read.read_later = true;
    let mut favourite = state(ReadingState::Unread);
    favourite.starred = true;
    let mut dismissed = state(ReadingState::Unread);
    dismissed.dismissed = true;
    let snapshot = FeedSnapshot {
        sources: Vec::new(),
        articles: vec![
            article("a", "2026-01-04T00:00:00Z", in_progress),
            article("b", "2026-01-03T00:00:00Z", later_read),
            article("c", "2026-01-02T00:00:00Z", favourite),
            article("d", "2026-01-01T00:00:00Z", dismissed),
        ],
        ..FeedSnapshot::default()
    };
    let later = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::LaterReadLater,
            show_read: false,
            ..FeedQuery::default()
        },
    )
    .expect("later read later");
    assert_eq!(later.items.len(), 0);
    let later_all = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::LaterReadLater,
            show_read: true,
            ..FeedQuery::default()
        },
    )
    .expect("later read later with read");
    assert_eq!(later_all.items[0].article_id, "b");
    let in_progress_view = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::LaterInProgress,
            ..FeedQuery::default()
        },
    )
    .expect("later in progress");
    assert_eq!(in_progress_view.items[0].article_id, "a");
    let favourites = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Favourites,
            ..FeedQuery::default()
        },
    )
    .expect("favourites");
    assert_eq!(favourites.items[0].article_id, "c");
    let dismissed_view = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Dismissed,
            ..FeedQuery::default()
        },
    )
    .expect("dismissed");
    assert_eq!(dismissed_view.items[0].article_id, "d");
    let source = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Source,
            source_id: Some("source-1".to_string()),
            ..FeedQuery::default()
        },
    )
    .expect("source");
    assert_eq!(source.items.len(), 2);
    let missing_source = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Source,
            ..FeedQuery::default()
        },
    )
    .expect_err("source id required");
    assert_eq!(missing_source.category, BackendErrorCategory::Validation);
}

#[test]
fn list_feed_page_binds_cursors_to_the_query() {
    let mut first = state(ReadingState::Unread);
    first.starred = true;
    let mut second = state(ReadingState::Read);
    second.starred = true;
    let snapshot = FeedSnapshot {
        sources: Vec::new(),
        articles: vec![
            article("a", "2026-01-02T00:00:00Z", first),
            article("b", "2026-01-01T00:00:00Z", second),
        ],
        ..FeedSnapshot::default()
    };
    let first_page = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Favourites,
            show_read: true,
            limit: Some(1),
            ..FeedQuery::default()
        },
    )
    .expect("favourites first page");
    let cursor = first_page.next_cursor.expect("favourites cursor");
    let mismatched = list_feed_page(
        &snapshot,
        &FeedQuery {
            view: FeedView::Favourites,
            show_read: false,
            cursor: Some(cursor),
            ..FeedQuery::default()
        },
    )
    .expect_err("cursor query mismatch");
    assert_eq!(mismatched.category, BackendErrorCategory::Validation);
}
