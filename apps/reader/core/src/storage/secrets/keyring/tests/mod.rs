use std::sync::atomic::Ordering;

use super::*;
use crate::storage::secrets::tests::test_support::{RecordingModifierStore, mock_keyring_store};
use crate::storage::tests::test_support::account;

#[test]
fn keyring_secret_store_scopes_and_deletes_account_secrets() {
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let typed: Arc<CredentialStore> = raw;
    let store = KeyringSecretStore::open(typed).expect("open keyring secrets");
    let maya = account("maya");
    let sam = account("sam");

    store
        .write(&maya, "credentials", b"maya-credentials")
        .expect("write maya credentials");
    store
        .write(&maya, "session", b"maya-session")
        .expect("write maya session");
    store
        .write(&sam, "credentials", b"sam-credentials")
        .expect("write sam credentials");

    assert_eq!(
        store.read(&maya, "credentials").expect("maya credentials"),
        Some(b"maya-credentials".to_vec())
    );
    assert_eq!(
        store.read(&maya, "session").expect("maya session"),
        Some(b"maya-session".to_vec())
    );
    assert_eq!(
        store.read(&sam, "credentials").expect("sam credentials"),
        Some(b"sam-credentials".to_vec())
    );
    assert_eq!(store.read(&maya, "missing").expect("missing"), None);
    store.delete(&maya, "missing").expect("delete missing");

    store
        .delete(&maya, "credentials")
        .expect("delete maya credentials");
    assert_eq!(
        store
            .read(&maya, "credentials")
            .expect("deleted credentials"),
        None
    );
    assert_eq!(
        store.read(&maya, "session").expect("kept session"),
        Some(b"maya-session".to_vec())
    );

    store.delete_all(&maya).expect("delete all maya");
    assert_eq!(store.read(&maya, "session").expect("deleted session"), None);
    assert_eq!(
        store.read(&sam, "credentials").expect("sam kept"),
        Some(b"sam-credentials".to_vec())
    );
}

#[test]
fn keyring_secret_store_maps_unavailable_store_errors() {
    let (_raw, typed) = mock_keyring_store();
    let store = KeyringSecretStore::open(typed.clone()).expect("open keyring secrets");
    let maya = account("maya");
    let entry = Entry::new_in_store(&typed, KEYRING_SERVICE, &account_identifier(&maya))
        .expect("account entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("locked"),
    )));

    assert_eq!(
        store
            .write(&maya, "credentials", b"value")
            .expect_err("unavailable write"),
        StorageError::Unavailable
    );
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("locked"),
    )));
    assert_eq!(
        store.delete_all(&maya).expect_err("unavailable delete"),
        StorageError::Unavailable
    );
}

#[test]
fn keyring_secret_store_reports_corrupt_secret_data() {
    let (_raw, typed) = mock_keyring_store();
    let store = KeyringSecretStore::open(typed.clone()).expect("open keyring secrets");
    let maya = account("maya");
    let entry = Entry::new_in_store(&typed, KEYRING_SERVICE, &account_identifier(&maya))
        .expect("account entry");
    entry
        .set_secret(b"not valid secret map")
        .expect("write corrupt secret");
    assert_eq!(
        store
            .read(&maya, "credentials")
            .expect_err("corrupt secret data"),
        StorageError::InvalidData
    );
}

#[test]
fn keyring_secret_store_applies_configured_modifiers_to_all_entry_operations() {
    let inner = keyring_core::mock::Store::new().expect("mock keyring store");
    let recording = Arc::new(RecordingModifierStore {
        inner,
        expected_modifiers: vec![(
            "access-policy".to_string(),
            "when-unlocked-this-device-only".to_string(),
        )],
        builds: std::sync::atomic::AtomicU64::new(0),
    });
    let store: Arc<CredentialStore> = recording.clone();
    let modifiers = [("access-policy", "when-unlocked-this-device-only")];
    let secrets =
        KeyringSecretStore::open_with_modifiers(store, &modifiers).expect("open with modifiers");
    let maya = account("maya");

    secrets
        .write(&maya, "credentials", b"value")
        .expect("write credentials");
    assert_eq!(
        secrets
            .read(&maya, "credentials")
            .expect("read credentials"),
        Some(b"value".to_vec())
    );
    secrets
        .delete(&maya, "credentials")
        .expect("delete credentials");
    assert_eq!(
        secrets
            .read(&maya, "credentials")
            .expect("deleted credentials"),
        None
    );
    secrets
        .write(&maya, "session", b"session")
        .expect("write session");
    secrets.delete_all(&maya).expect("delete all");
    assert_eq!(
        secrets.read(&maya, "session").expect("deleted session"),
        None
    );
    assert!(recording.builds.load(Ordering::SeqCst) > 0);
}
