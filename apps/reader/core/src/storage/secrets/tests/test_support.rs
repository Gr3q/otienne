use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use keyring_core::api::CredentialStoreApi;
use keyring_core::{CredentialStore, Entry};

use crate::storage::secrets::keyring::{KEYRING_PROBE_SERVICE, KEYRING_PROBE_USER};

pub(in crate::storage::secrets) fn mock_keyring_store()
-> (Arc<keyring_core::mock::Store>, Arc<CredentialStore>) {
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let typed: Arc<CredentialStore> = raw.clone();
    (raw, typed)
}

pub(in crate::storage::secrets) struct RecordingModifierStore {
    pub(in crate::storage::secrets) inner: Arc<keyring_core::mock::Store>,
    pub(in crate::storage::secrets) expected_modifiers: Vec<(String, String)>,
    pub(in crate::storage::secrets) builds: AtomicU64,
}

impl CredentialStoreApi for RecordingModifierStore {
    fn vendor(&self) -> String {
        "recording".to_string()
    }

    fn id(&self) -> String {
        "recording".to_string()
    }

    fn build(
        &self,
        service: &str,
        user: &str,
        modifiers: Option<&HashMap<&str, &str>>,
    ) -> keyring_core::Result<Entry> {
        let matches = modifiers.is_some_and(|modifiers| {
            modifiers.len() == self.expected_modifiers.len()
                && self.expected_modifiers.iter().all(|(name, value)| {
                    modifiers
                        .get(name.as_str())
                        .is_some_and(|actual| *actual == value.as_str())
                })
        });
        if !matches {
            return Err(keyring_core::Error::Invalid(
                "modifiers".to_string(),
                "expected configured entry modifiers".to_string(),
            ));
        }
        self.builds.fetch_add(1, Ordering::SeqCst);
        self.inner.build(service, user, None)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub(in crate::storage::secrets) fn fail_probe_entry(store: &Arc<CredentialStore>) {
    let entry =
        Entry::new_in_store(store, KEYRING_PROBE_SERVICE, KEYRING_PROBE_USER).expect("probe entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}

pub(in crate::storage::secrets) fn fail_probe_entry_with_modifiers(
    store: &Arc<CredentialStore>,
    modifiers: &[(&str, &str)],
) {
    let modifiers: HashMap<&str, &str> = modifiers.iter().copied().collect();
    let entry = Entry::new_in_store_with_modifiers(
        store,
        KEYRING_PROBE_SERVICE,
        KEYRING_PROBE_USER,
        &modifiers,
    )
    .expect("probe entry");
    let cred = entry
        .as_any()
        .downcast_ref::<keyring_core::mock::Cred>()
        .expect("mock credential");
    cred.set_error(keyring_core::Error::NoStorageAccess(Box::new(
        std::io::Error::other("store unavailable"),
    )));
}
