use std::fs;

use serde_json::json;
use tempfile::tempdir;

use super::{CALLBACK_URL, sample_connection};
use crate::redirect::{
    CancelledRedirectRecord, PendingRedirectInfo, PendingRedirectRecord, RedirectFailureInfo,
    cancelled_redirect_path, clear_cancelled_redirect, pending_redirect_path,
    read_cancelled_redirect, read_pending_redirect, remove_pending_redirect,
    write_cancelled_redirect, write_pending_redirect,
};

fn sample_record(attempt_id: &str) -> PendingRedirectRecord {
    PendingRedirectRecord {
        attempt_id: attempt_id.to_string(),
        connection: sample_connection(),
        option_id: "freshrss-oidc".to_string(),
    }
}

#[test]
fn pending_redirect_file_round_trips_camel_case_metadata() {
    let directory = tempdir().expect("tempdir");
    let path = pending_redirect_path(directory.path());
    let record = sample_record("attempt-1");

    write_pending_redirect(&path, &record).expect("write");
    assert_eq!(read_pending_redirect(&path).expect("read"), Some(record));

    let bytes = fs::read(&path).expect("bytes");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(
        value,
        json!({
            "attemptId": "attempt-1",
            "connection": {
                "id": "freshrss:https://reader.example",
                "serviceId": "freshrss-extension",
                "backendKind": "freshrss",
                "displayAddress": "https://reader.example",
                "authOptions": []
            },
            "optionId": "freshrss-oidc"
        })
    );
}

#[test]
fn pending_redirect_info_serializes_handoff_url_and_omits_absent_callback_url() {
    let handoff_url = "https://idp.example/authorize?state=state-1".to_string();
    let without_callback = PendingRedirectInfo {
        attempt_id: "attempt-1".to_string(),
        connection: sample_connection(),
        option_id: "freshrss-oidc".to_string(),
        handoff_url: handoff_url.clone(),
        callback_url: None,
    };
    let value = serde_json::to_value(&without_callback).expect("json");
    assert_eq!(
        value.get("handoffUrl"),
        Some(&serde_json::Value::String(handoff_url))
    );
    assert!(value.get("callbackUrl").is_none());

    let with_callback = PendingRedirectInfo {
        callback_url: Some(CALLBACK_URL.to_string()),
        ..without_callback
    };
    let value = serde_json::to_value(&with_callback).expect("json");
    assert_eq!(
        value.get("callbackUrl"),
        Some(&serde_json::Value::String(CALLBACK_URL.to_string()))
    );
}

#[test]
fn corrupt_pending_redirect_file_is_removed() {
    let directory = tempdir().expect("tempdir");
    let path = pending_redirect_path(directory.path());
    fs::write(&path, b"not-json").expect("write corrupt file");

    assert_eq!(read_pending_redirect(&path).expect("read"), None);
    assert!(!path.exists());
}

#[test]
fn removing_pending_redirect_only_removes_matching_attempt() {
    let directory = tempdir().expect("tempdir");
    let path = pending_redirect_path(directory.path());
    let record = sample_record("attempt-1");
    write_pending_redirect(&path, &record).expect("write");

    remove_pending_redirect(&path, Some("attempt-2")).expect("non-matching remove");
    assert_eq!(read_pending_redirect(&path).expect("read"), Some(record));

    remove_pending_redirect(&path, Some("attempt-1")).expect("matching remove");
    assert!(!path.exists());

    write_pending_redirect(&path, &sample_record("attempt-3")).expect("write");
    remove_pending_redirect(&path, None).expect("unconditional remove");
    assert!(!path.exists());
    remove_pending_redirect(&path, None).expect("missing remove is ok");
}

#[test]
fn cancelled_redirect_marker_round_trips_non_secret_attempt_metadata() {
    let directory = tempdir().expect("tempdir");
    let path = cancelled_redirect_path(directory.path());

    assert_eq!(read_cancelled_redirect(&path).expect("read absent"), None);

    write_cancelled_redirect(&path, "attempt-1").expect("write marker");
    assert_eq!(
        read_cancelled_redirect(&path).expect("read marker"),
        Some(CancelledRedirectRecord {
            attempt_id: "attempt-1".to_string(),
        })
    );

    let bytes = fs::read(&path).expect("bytes");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(value, json!({ "attemptId": "attempt-1" }));

    clear_cancelled_redirect(&path).expect("clear marker");
    assert_eq!(read_cancelled_redirect(&path).expect("read cleared"), None);
    clear_cancelled_redirect(&path).expect("clear absent marker");
}

#[test]
fn corrupt_cancelled_redirect_marker_is_removed() {
    let directory = tempdir().expect("tempdir");
    let path = cancelled_redirect_path(directory.path());
    fs::write(&path, b"not-json").expect("write corrupt marker");

    assert_eq!(read_cancelled_redirect(&path).expect("read corrupt"), None);
    assert!(!path.exists());
}

#[test]
fn redirect_failure_serializes_optional_retry_context() {
    let missing = RedirectFailureInfo::missing_attempt();
    assert_eq!(serde_json::to_value(&missing).expect("json"), json!({}));

    let record = sample_record("attempt-1");
    let with_context = RedirectFailureInfo::pending_attempt(&record);
    let value = serde_json::to_value(&with_context).expect("json");
    assert_eq!(
        value,
        json!({
            "connection": {
                "id": "freshrss:https://reader.example",
                "serviceId": "freshrss-extension",
                "backendKind": "freshrss",
                "displayAddress": "https://reader.example",
                "authOptions": []
            },
            "optionId": "freshrss-oidc"
        })
    );
}
