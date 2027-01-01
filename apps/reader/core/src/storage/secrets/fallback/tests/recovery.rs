use super::*;

#[test]
fn fallback_read_recovers_persistent_access_and_preserves_session_secrets() {
    let (_raw, typed) = mock_keyring_store();
    let platform = KeyringSecretStore::open(typed.clone()).expect("open platform");
    let maya = account("maya");
    let sam = account("sam");
    platform
        .write(&maya, "credentials", b"old-credentials")
        .expect("old credentials");
    platform
        .write(&maya, "session", b"old-session")
        .expect("old session");

    let available = Arc::new(AtomicBool::new(false));
    let gate = Arc::clone(&available);
    let open_store = typed.clone();
    let fallback = secret_store_with_platform(
        move || {
            if gate.load(Ordering::SeqCst) {
                PlatformStoreAvailability::Available(open_store.clone())
            } else {
                PlatformStoreAvailability::Unavailable
            }
        },
        &[],
    );
    assert!(fallback.supports_persistent_storage());
    assert!(!fallback.persists_writes());
    fallback
        .write(&sam, "credentials", b"session-credentials")
        .expect("session fallback write");

    available.store(true, Ordering::SeqCst);
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("recovered persistent read"),
        Some(b"old-credentials".to_vec())
    );
    assert!(fallback.persists_writes());
    assert_eq!(
        fallback
            .read(&sam, "credentials")
            .expect("session secret preserved"),
        Some(b"session-credentials".to_vec())
    );
    fallback
        .delete_persisted_all(&maya)
        .expect("persistent cleanup");
    assert_eq!(
        fallback
            .read(&sam, "credentials")
            .expect("session secret kept after persistent cleanup"),
        Some(b"session-credentials".to_vec())
    );
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("persistent secret cleared"),
        None
    );
}

#[test]
fn fallback_write_recovers_persistent_writes_after_store_returns() {
    let (_raw, typed) = mock_keyring_store();
    let available = Arc::new(AtomicBool::new(false));
    let gate = Arc::clone(&available);
    let open_store = typed.clone();
    let fallback = secret_store_with_platform(
        move || {
            if gate.load(Ordering::SeqCst) {
                PlatformStoreAvailability::Available(open_store.clone())
            } else {
                PlatformStoreAvailability::Unavailable
            }
        },
        &[],
    );
    let maya = account("maya");
    fallback
        .write(&maya, "credentials", b"session-credentials")
        .expect("session fallback write");
    assert!(!fallback.persists_writes());
    assert_eq!(
        KeyringSecretStore::open(typed.clone())
            .expect("open platform")
            .read(&maya, "credentials")
            .expect("missing persisted credentials"),
        None
    );

    available.store(true, Ordering::SeqCst);
    fallback
        .write(&maya, "session", b"new-session")
        .expect("recovered persistent write");
    assert!(fallback.persists_writes());
    assert_eq!(
        KeyringSecretStore::open(typed)
            .expect("open platform")
            .read(&maya, "session")
            .expect("persisted session"),
        Some(b"new-session".to_vec())
    );
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("session credentials kept"),
        Some(b"session-credentials".to_vec())
    );
}
