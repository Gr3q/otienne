use std::time::Duration;

use calmcolumn_reader_core::{AuthErrorCategory, RedirectResult};
use tokio::time::Instant;

use super::CALLBACK_URL;
use crate::redirect::{CallbackArrival, RedirectCallbacks, RedirectFailureInfo, parse_handoff_url};

const ATTEMPT_ONE: &str = "attempt-1";
const ATTEMPT_TWO: &str = "attempt-2";
const WAIT_BOUND: Duration = Duration::from_secs(1);
const SETTLE: Duration = Duration::from_millis(10);
const PENDING_CHECK: Duration = Duration::from_millis(20);

#[tokio::test]
async fn waiting_receives_delayed_callback() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let deadline = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("deadline");
    let waiter_callbacks = callbacks.clone();
    let waiter = tokio::spawn(async move {
        waiter_callbacks
            .wait_for_callback(generation, ATTEMPT_ONE, deadline)
            .await
    });

    tokio::time::sleep(SETTLE).await;
    callbacks.store_callback(CALLBACK_URL);

    let result = tokio::time::timeout(WAIT_BOUND, waiter)
        .await
        .expect("wait completes")
        .expect("join");
    assert_eq!(
        result,
        RedirectResult::Callback {
            url: CALLBACK_URL.to_string(),
        }
    );
}

#[tokio::test]
async fn stored_callback_is_delivered_before_waiting() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let deadline = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("deadline");
    callbacks.store_callback(CALLBACK_URL);

    let result = callbacks
        .wait_for_callback(generation, ATTEMPT_ONE, deadline)
        .await;
    assert_eq!(
        result,
        RedirectResult::Callback {
            url: CALLBACK_URL.to_string(),
        }
    );
}

#[tokio::test]
async fn cancelling_attempt_wakes_matching_wait_only() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let deadline = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("deadline");
    let waiter_callbacks = callbacks.clone();
    let first_waiter = tokio::spawn(async move {
        waiter_callbacks
            .wait_for_callback(generation, ATTEMPT_ONE, deadline)
            .await
    });
    tokio::time::sleep(SETTLE).await;

    assert!(callbacks.cancel_attempt(ATTEMPT_ONE));
    let first_result = tokio::time::timeout(WAIT_BOUND, first_waiter)
        .await
        .expect("cancelled wait completes promptly")
        .expect("join");
    assert_eq!(first_result, RedirectResult::Cancelled);

    callbacks.begin_attempt(ATTEMPT_TWO);
    let next_generation = callbacks.current_generation();
    let next_deadline = callbacks
        .ensure_deadline(next_generation, ATTEMPT_TWO)
        .expect("next deadline");
    let next_callbacks = callbacks.clone();
    let mut next_waiter = tokio::spawn(async move {
        next_callbacks
            .wait_for_callback(next_generation, ATTEMPT_TWO, next_deadline)
            .await
    });
    tokio::time::sleep(SETTLE).await;

    assert!(!callbacks.cancel_attempt(ATTEMPT_ONE));
    assert!(!callbacks.cancel_attempt("attempt-other"));
    assert!(
        tokio::time::timeout(PENDING_CHECK, &mut next_waiter)
            .await
            .is_err()
    );

    callbacks.store_callback(CALLBACK_URL);
    let next_result = tokio::time::timeout(WAIT_BOUND, next_waiter)
        .await
        .expect("callback wait completes")
        .expect("join");
    assert_eq!(
        next_result,
        RedirectResult::Callback {
            url: CALLBACK_URL.to_string(),
        }
    );
}

#[tokio::test]
async fn waiting_times_out_at_deadline() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let deadline = Instant::now() + Duration::from_millis(20);

    let result = callbacks
        .wait_for_callback(generation, ATTEMPT_ONE, deadline)
        .await;
    assert_eq!(
        result,
        RedirectResult::Failed {
            category: AuthErrorCategory::MfaTimeout,
        }
    );
}

#[tokio::test]
async fn reset_invalidates_generation_and_clears_stored_callback() {
    let callbacks = RedirectCallbacks::new();
    callbacks.store_callback(CALLBACK_URL);
    callbacks.reset();
    assert_eq!(callbacks.take_callback(), None);

    callbacks.begin_attempt(ATTEMPT_ONE);
    let old_generation = callbacks.current_generation();
    let old_deadline = callbacks
        .ensure_deadline(old_generation, ATTEMPT_ONE)
        .expect("deadline");
    let waiter_callbacks = callbacks.clone();
    let waiter = tokio::spawn(async move {
        waiter_callbacks
            .wait_for_callback(old_generation, ATTEMPT_ONE, old_deadline)
            .await
    });
    tokio::time::sleep(SETTLE).await;

    callbacks.reset();

    assert_ne!(callbacks.current_generation(), old_generation);
    assert!(
        callbacks
            .ensure_deadline(old_generation, ATTEMPT_ONE)
            .is_none()
    );
    let result = tokio::time::timeout(WAIT_BOUND, waiter)
        .await
        .expect("reset wakes old wait")
        .expect("join");
    assert_eq!(result, RedirectResult::Cancelled);
}

#[test]
fn reopening_current_attempt_preserves_deadline_and_generation() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let deadline = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("deadline");

    assert!(callbacks.is_current_attempt(ATTEMPT_ONE));
    assert_eq!(callbacks.current_generation(), generation);
    assert_eq!(
        callbacks.ensure_deadline(generation, ATTEMPT_ONE),
        Some(deadline)
    );
}

#[test]
fn reopening_rejects_stale_or_non_current_attempts() {
    let callbacks = RedirectCallbacks::new();
    assert!(!callbacks.is_current_attempt(ATTEMPT_ONE));

    callbacks.begin_attempt(ATTEMPT_ONE);
    assert!(callbacks.is_current_attempt(ATTEMPT_ONE));
    assert!(!callbacks.is_current_attempt(ATTEMPT_TWO));

    callbacks.begin_attempt(ATTEMPT_TWO);
    assert!(!callbacks.is_current_attempt(ATTEMPT_ONE));
    assert!(callbacks.is_current_attempt(ATTEMPT_TWO));

    callbacks.cancel_attempt(ATTEMPT_TWO);
    assert!(!callbacks.is_current_attempt(ATTEMPT_TWO));
    assert!(!callbacks.is_current_attempt(ATTEMPT_ONE));

    callbacks.begin_attempt(ATTEMPT_ONE);
    callbacks.reset();
    assert!(!callbacks.is_current_attempt(ATTEMPT_ONE));
}

#[test]
fn handoff_urls_require_http_or_https() {
    assert!(parse_handoff_url("https://reader.example/login?state=1").is_ok());
    assert!(parse_handoff_url("http://reader.example/login?state=1").is_ok());
    assert!(parse_handoff_url("dev.calmcolumn.reader://auth/callback?code=1").is_err());
    assert!(parse_handoff_url("javascript:alert(1)").is_err());
    assert!(parse_handoff_url("not a url").is_err());
}

#[test]
fn deadline_is_scoped_to_attempt_and_generation() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let generation = callbacks.current_generation();
    let first = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("first deadline");
    let same = callbacks
        .ensure_deadline(generation, ATTEMPT_ONE)
        .expect("same deadline");
    assert_eq!(first, same);

    assert!(callbacks.ensure_deadline(generation, ATTEMPT_TWO).is_none());
    assert!(
        callbacks
            .ensure_deadline(generation.wrapping_add(1), ATTEMPT_ONE)
            .is_none()
    );

    callbacks.finish_attempt(generation, ATTEMPT_ONE);
    callbacks.begin_attempt(ATTEMPT_TWO);
    let next_generation = callbacks.current_generation();
    assert!(
        callbacks
            .ensure_deadline(next_generation, ATTEMPT_TWO)
            .is_some()
    );
}

#[test]
fn stale_attempt_commands_cannot_claim_state_after_a_new_attempt_starts() {
    let callbacks = RedirectCallbacks::new();
    callbacks.begin_attempt(ATTEMPT_ONE);
    let old_generation = callbacks.current_generation();

    callbacks.reset();
    callbacks.begin_attempt(ATTEMPT_TWO);
    let new_generation = callbacks.current_generation();

    assert!(
        callbacks
            .ensure_deadline(new_generation, ATTEMPT_ONE)
            .is_none()
    );
    assert!(
        callbacks
            .ensure_deadline(old_generation, ATTEMPT_TWO)
            .is_none()
    );
    assert!(
        callbacks
            .ensure_deadline(new_generation, ATTEMPT_TWO)
            .is_some()
    );
}

#[test]
fn callback_with_pending_attempt_is_delivered_instead_of_reported_as_failure() {
    let callbacks = RedirectCallbacks::new();

    assert_eq!(
        callbacks.receive_callback(CALLBACK_URL, true, true),
        CallbackArrival::Pending
    );
    assert_eq!(callbacks.take_callback().as_deref(), Some(CALLBACK_URL));
    assert_eq!(callbacks.take_external_failure(), None);
}

#[test]
fn callback_after_in_app_cancellation_is_ignored_silently() {
    let callbacks = RedirectCallbacks::new();

    assert_eq!(
        callbacks.receive_callback(CALLBACK_URL, false, true),
        CallbackArrival::IgnoredCancelled
    );
    assert_eq!(callbacks.take_callback(), None);
    assert_eq!(callbacks.take_external_failure(), None);
}

#[test]
fn callback_without_pending_attempt_reports_failure_without_retaining_url() {
    let callbacks = RedirectCallbacks::new();

    assert_eq!(
        callbacks.receive_callback(CALLBACK_URL, false, false),
        CallbackArrival::ExternalFailure
    );
    assert_eq!(callbacks.take_callback(), None);
    assert_eq!(
        callbacks.take_external_failure(),
        Some(RedirectFailureInfo::missing_attempt())
    );
    assert_eq!(callbacks.take_external_failure(), None);
}

#[test]
fn invalid_callback_is_ignored_without_reported_failure() {
    let callbacks = RedirectCallbacks::new();

    assert_eq!(
        callbacks.receive_callback("https://reader.example/auth/callback", false, false),
        CallbackArrival::Ignored
    );
    assert_eq!(callbacks.take_callback(), None);
    assert_eq!(callbacks.take_external_failure(), None);
}

#[test]
fn reset_and_cancellation_clear_reported_redirect_failure() {
    let callbacks = RedirectCallbacks::new();

    callbacks.receive_callback(CALLBACK_URL, false, false);
    callbacks.reset();
    assert_eq!(callbacks.take_external_failure(), None);

    callbacks.receive_callback(CALLBACK_URL, false, false);
    assert!(callbacks.cancel_attempt("attempt-1"));
    assert_eq!(callbacks.take_external_failure(), None);
}

#[test]
fn pending_restore_failure_metadata_is_preserved_until_consumed() {
    let callbacks = RedirectCallbacks::new();
    let failure = RedirectFailureInfo {
        connection: None,
        option_id: Some("freshrss-oidc".to_string()),
    };

    callbacks.record_external_failure(failure.clone());
    assert_eq!(callbacks.take_external_failure(), Some(failure));
}
