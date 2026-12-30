use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::super::keyring::KeyringSecretStore;
use super::*;
use crate::storage::secrets::test_support::{
    RecordingModifierStore, fail_probe_entry, fail_probe_entry_with_modifiers, mock_keyring_store,
};
use crate::storage::test_support::account;

fn fail_account_entry(store: &Arc<CredentialStore>, account: &AccountRef) {
    let identifier = format!(
        "{}:{}|{}",
        account.connection_id.0.len(),
        account.connection_id.0,
        account.user_id
    );
    let entry = keyring_core::Entry::new_in_store(store, "dev.otium.reader", &identifier)
        .expect("account entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}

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
fn fallback_store_clears_earlier_platform_secrets_on_delete_all() {
    let (_raw, typed) = mock_keyring_store();
    let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
    let maya = account("maya");
    let sam = account("sam");
    platform
        .write(&maya, "credentials", b"maya-credentials")
        .expect("maya credentials");
    platform
        .write(&maya, "session", b"maya-session")
        .expect("maya session");
    platform
        .write(&sam, "credentials", b"sam-credentials")
        .expect("sam credentials");

    fail_probe_entry(&typed);
    let fallback = secret_store_or_session(Some(typed.clone()));
    fail_probe_entry(&typed);
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
    assert!(!fallback.persists_writes());
    fallback.delete_all(&maya).expect("fallback delete all");
    fail_probe_entry(&typed);

    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect_err("configured fallback credentials"),
        StorageError::Unavailable
    );
    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        None
    );
    assert_eq!(
        platform.read(&maya, "session").expect("platform session"),
        None
    );
    assert_eq!(
        platform.read(&sam, "credentials").expect("sam credentials"),
        Some(b"sam-credentials".to_vec())
    );
}

#[test]
fn fallback_store_uses_configured_modifiers_for_platform_cleanup() {
    let inner = keyring_core::mock::Store::new().expect("mock keyring store");
    let recording = Arc::new(RecordingModifierStore {
        inner,
        expected_modifiers: vec![(
            "access-policy".to_string(),
            "when-unlocked-this-device-only".to_string(),
        )],
        builds: AtomicU64::new(0),
    });
    let store: Arc<CredentialStore> = recording;
    let modifiers = [("access-policy", "when-unlocked-this-device-only")];
    let platform =
        KeyringSecretStore::open_with_modifiers(store.clone(), &modifiers).expect("open");
    let maya = account("maya");
    platform
        .write(&maya, "credentials", b"credentials")
        .expect("write credentials");
    platform
        .write(&maya, "session", b"session")
        .expect("write session");
    fail_probe_entry_with_modifiers(&store, &modifiers);

    let open_store = store.clone();
    let fallback =
        secret_store_or_session_with_modifiers(move || Some(open_store.clone()), &modifiers);
    fail_probe_entry_with_modifiers(&store, &modifiers);
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
    assert!(!fallback.persists_writes());
    fallback.delete_all(&maya).expect("fallback cleanup");

    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        None
    );
    assert_eq!(
        platform.read(&maya, "session").expect("platform session"),
        None
    );
}

#[test]
fn fallback_store_retries_platform_cleanup_when_store_becomes_available() {
    let (_raw, typed) = mock_keyring_store();
    let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
    let maya = account("maya");
    platform
        .write(&maya, "credentials", b"maya-credentials")
        .expect("maya credentials");
    platform
        .write(&maya, "session", b"maya-session")
        .expect("maya session");
    fail_probe_entry(&typed);

    let fallback = secret_store_or_session(Some(typed.clone()));
    fail_probe_entry(&typed);
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
    assert!(!fallback.persists_writes());
    fail_account_entry(&typed, &maya);
    assert_eq!(
        fallback
            .delete_all(&maya)
            .expect_err("platform cleanup unavailable"),
        StorageError::Unavailable
    );
    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        Some(b"maya-credentials".to_vec())
    );

    fallback
        .delete_all(&maya)
        .expect("retried fallback cleanup");
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect("cleared fallback credentials"),
        None
    );
    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        None
    );
    assert_eq!(
        platform.read(&maya, "session").expect("platform session"),
        None
    );
}

#[test]
fn unavailable_platform_open_preserves_access_and_retries_cleanup_when_available() {
    let (_raw, typed) = mock_keyring_store();
    let platform = KeyringSecretStore::open(typed.clone()).expect("open platform");
    assert!(platform.persists_writes());
    let maya = account("maya");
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
    assert_eq!(
        fallback
            .read(&maya, "credentials")
            .expect_err("missing configured access"),
        StorageError::Unavailable
    );
    fallback
        .write(&maya, "session", b"new-session")
        .expect("session write");
    assert_eq!(
        fallback.read(&maya, "session").expect("session read"),
        Some(b"new-session".to_vec())
    );
    assert_eq!(
        fallback
            .delete_persisted_all(&maya)
            .expect_err("persistent cleanup unavailable"),
        StorageError::Unavailable
    );
    assert_eq!(
        fallback.delete_all(&maya).expect_err("cleanup unavailable"),
        StorageError::Unavailable
    );
    assert_eq!(
        fallback
            .read(&maya, "session")
            .expect_err("session cleared"),
        StorageError::Unavailable
    );
    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        Some(b"old-credentials".to_vec())
    );

    fallback
        .write(&maya, "session", b"new-session")
        .expect("session write");
    available.store(true, Ordering::SeqCst);
    fallback
        .delete_persisted_all(&maya)
        .expect("recovered persistent cleanup");
    assert_eq!(
        fallback.read(&maya, "session").expect("session preserved"),
        Some(b"new-session".to_vec())
    );
    assert_eq!(
        platform
            .read(&maya, "credentials")
            .expect("platform credentials"),
        None
    );
    assert_eq!(
        platform.read(&maya, "session").expect("platform session"),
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
