use super::super::keyring::KeyringSecretStore;
use super::*;
use crate::storage::secrets::tests::test_support::{
    RecordingModifierStore, fail_probe_entry, fail_probe_entry_with_modifiers, mock_keyring_store,
};
use crate::storage::tests::test_support::account;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
fn fail_account_entry(store: &Arc<CredentialStore>, account: &AccountRef) {
    let identifier = format!(
        "{}:{}|{}",
        account.connection_id.0.len(),
        account.connection_id.0,
        account.user_id
    );
    let entry = keyring_core::Entry::new_in_store(store, "dev.calmcolumn.reader", &identifier)
        .expect("account entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}

mod availability;
mod cleanup;
mod recovery;
