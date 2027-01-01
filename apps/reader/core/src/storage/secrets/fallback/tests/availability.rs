use super::*;

#[test]
fn unavailable_configured_platform_store_falls_back_preserving_access() {
    let (_raw, typed) = mock_keyring_store();
    fail_probe_entry(&typed);
    let Err(error) = KeyringSecretStore::open(typed.clone()) else {
        panic!("probe should fail");
    };
    assert_eq!(error, StorageError::Unavailable);

    let available = Arc::new(AtomicBool::new(false));
    let gate = Arc::clone(&available);
    let open_store = typed.clone();
    let secrets = secret_store_with_platform(
        move || {
            if gate.load(Ordering::SeqCst) {
                PlatformStoreAvailability::Available(open_store.clone())
            } else {
                PlatformStoreAvailability::Unavailable
            }
        },
        &[],
    );
    assert!(!secrets.persists_writes());
    let maya = account("maya");
    secrets
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback write");
    assert_eq!(
        secrets
            .read(&maya, "credentials")
            .expect("session fallback read"),
        Some(b"session-only".to_vec())
    );

    let gate = Arc::clone(&available);
    let open_store = typed;
    let reopened = secret_store_with_platform(
        move || {
            if gate.load(Ordering::SeqCst) {
                PlatformStoreAvailability::Available(open_store.clone())
            } else {
                PlatformStoreAvailability::Unavailable
            }
        },
        &[],
    );
    assert_eq!(
        reopened
            .read(&maya, "credentials")
            .expect_err("reopened missing read"),
        StorageError::Unavailable
    );
}

#[test]
fn probe_failure_recovers_persistent_access_on_retry() {
    let (_raw, typed) = mock_keyring_store();
    let platform = KeyringSecretStore::open(typed.clone()).expect("open platform");
    let maya = account("maya");
    platform
        .write(&maya, "session", b"old-session")
        .expect("old session");

    fail_probe_entry(&typed);
    let fallback = secret_store_or_session(Some(typed.clone()));
    assert!(!fallback.persists_writes());
    fail_probe_entry(&typed);
    fallback
        .write(&maya, "credentials", b"session-credentials")
        .expect("session fallback write");
    assert!(!fallback.persists_writes());
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("session credentials"),
        Some(b"session-credentials".to_vec())
    );
    assert_eq!(
        fallback
            .read(&maya, "session")
            .expect("recovered persistent read"),
        Some(b"old-session".to_vec())
    );
    assert!(fallback.persists_writes());
}

#[test]
fn session_only_fallback_reports_missing_secrets_as_absent() {
    let fallback = secret_store_or_session_with(|| None);
    let maya = account("maya");
    assert_eq!(
        fallback.read(&maya, "credentials").expect("missing read"),
        None
    );
    fallback
        .write(&maya, "credentials", b"session-secret")
        .expect("session write");
    assert_eq!(
        fallback.read(&maya, "credentials").expect("session read"),
        Some(b"session-secret".to_vec())
    );
    fallback
        .delete_all(&maya)
        .expect("session cleanup completes");
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("session cleared"),
        None
    );
}

#[test]
fn unsupported_platform_stays_session_only_for_access_and_cleanup() {
    let (_raw, typed) = mock_keyring_store();
    let calls = Arc::new(AtomicU64::new(0));
    let observed_calls = Arc::clone(&calls);
    let fallback = secret_store_with_platform(
        move || {
            if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                PlatformStoreAvailability::Unsupported
            } else {
                PlatformStoreAvailability::Available(typed.clone())
            }
        },
        &[],
    );
    let maya = account("maya");
    assert!(!fallback.supports_persistent_storage());
    assert_eq!(
        fallback.read(&maya, "credentials").expect("missing access"),
        None
    );
    fallback
        .write(&maya, "credentials", b"session-secret")
        .expect("session write");
    fallback
        .delete_persisted_all(&maya)
        .expect("no persistent store to clear");
    assert_eq!(
        fallback.read(&maya, "credentials").expect("session kept"),
        Some(b"session-secret".to_vec())
    );
    fallback.delete_all(&maya).expect("session cleanup");
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("session cleared"),
        None
    );
    assert!(!fallback.persists_writes());
    assert_eq!(observed_calls.load(Ordering::SeqCst), 1);
}
