use std::sync::atomic::AtomicU64;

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

    fail_probe_entry(&typed);
    let secrets = secret_store_or_session(Some(typed.clone()));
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

    fail_probe_entry(&typed);
    let reopened = secret_store_or_session(Some(typed));
    assert_eq!(
        reopened
            .read(&maya, "credentials")
            .expect_err("reopened missing read"),
        StorageError::Unavailable
    );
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
    let fallback = secret_store_or_session(Some(typed));
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
    fallback.delete_all(&maya).expect("fallback delete all");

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

    let fallback = secret_store_or_session_with_modifiers(move || Some(store.clone()), &modifiers);
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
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
    fallback
        .write(&maya, "credentials", b"session-only")
        .expect("session fallback");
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
}
