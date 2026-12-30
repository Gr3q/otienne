use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use keyring_core::{CredentialStore, Entry};

use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

const KEYRING_SERVICE: &str = "dev.otium.reader";
pub(super) const KEYRING_PROBE_SERVICE: &str = "dev.otium.reader.probe";
pub(super) const KEYRING_PROBE_USER: &str = "capability";

pub(super) type EntryModifiers = Vec<(String, String)>;

pub(super) fn owned_modifiers(modifiers: &[(&str, &str)]) -> EntryModifiers {
    modifiers
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect()
}

pub struct KeyringSecretStore {
    store: Arc<CredentialStore>,
    lock: Mutex<()>,
    modifiers: EntryModifiers,
}

impl KeyringSecretStore {
    pub(super) fn new(store: Arc<CredentialStore>, modifiers: EntryModifiers) -> Self {
        Self {
            store,
            lock: Mutex::new(()),
            modifiers,
        }
    }

    /// Opens a persistent keyring-backed secret store after verifying it can write, read, and delete.
    ///
    /// # Errors
    ///
    /// Returns an error when the credential store is unavailable or fails the capability probe.
    pub fn open(store: Arc<CredentialStore>) -> Result<Self, StorageError> {
        Self::open_with_modifiers(store, &[])
    }

    /// Opens a persistent keyring-backed secret store with per-entry store modifiers.
    ///
    /// # Errors
    ///
    /// Returns an error when the credential store is unavailable or fails the capability probe.
    pub fn open_with_modifiers(
        store: Arc<CredentialStore>,
        modifiers: &[(&str, &str)],
    ) -> Result<Self, StorageError> {
        let secrets = Self::new(store, owned_modifiers(modifiers));
        secrets.probe()?;
        Ok(secrets)
    }

    fn probe(&self) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let value = b"otium-secret-store-probe";
        let entry = self.entry(KEYRING_PROBE_SERVICE, KEYRING_PROBE_USER)?;
        entry
            .set_secret(value)
            .map_err(|error| map_keyring_error(&error))?;
        let read = entry.get_secret();
        let deleted = entry.delete_credential();
        match (read, deleted) {
            (Ok(read), Ok(())) if read == value => Ok(()),
            (Ok(_), Ok(())) => Err(StorageError::InvalidData),
            (Err(error), _) | (_, Err(error)) => Err(map_keyring_error(&error)),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, ()>, StorageError> {
        self.lock.lock().map_err(|_| StorageError::Unavailable)
    }

    fn entry(&self, service: &str, user: &str) -> Result<Entry, StorageError> {
        if self.modifiers.is_empty() {
            Entry::new_in_store(&self.store, service, user)
                .map_err(|error| map_keyring_error(&error))
        } else {
            let modifiers: HashMap<&str, &str> = self
                .modifiers
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            Entry::new_in_store_with_modifiers(&self.store, service, user, &modifiers)
                .map_err(|error| map_keyring_error(&error))
        }
    }

    fn account_entry(&self, account: &AccountRef) -> Result<Entry, StorageError> {
        self.entry(KEYRING_SERVICE, &account_identifier(account))
    }

    fn read_map(&self, account: &AccountRef) -> Result<Option<SecretMap>, StorageError> {
        let entry = self.account_entry(account)?;
        match entry.get_secret() {
            Ok(bytes) => {
                let encoded: BTreeMap<String, String> =
                    serde_json::from_slice(&bytes).map_err(|_| StorageError::InvalidData)?;
                encoded
                    .into_iter()
                    .map(|(key, value)| {
                        BASE64
                            .decode(value)
                            .map(|value| (key, value))
                            .map_err(|_| StorageError::InvalidData)
                    })
                    .collect::<Result<_, _>>()
                    .map(Some)
            }
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(error) => Err(map_keyring_error(&error)),
        }
    }

    fn write_map(&self, account: &AccountRef, map: &SecretMap) -> Result<(), StorageError> {
        let entry = self.account_entry(account)?;
        let encoded: BTreeMap<&str, String> = map
            .iter()
            .map(|(key, value)| (key.as_str(), BASE64.encode(value)))
            .collect();
        let bytes = serde_json::to_vec(&encoded).map_err(|_| StorageError::InvalidData)?;
        entry
            .set_secret(&bytes)
            .map_err(|error| map_keyring_error(&error))
    }
}

type SecretMap = BTreeMap<String, Vec<u8>>;

fn account_identifier(account: &AccountRef) -> String {
    format!(
        "{}:{}|{}",
        account.connection_id.0.len(),
        account.connection_id.0,
        account.user_id
    )
}

fn map_keyring_error(error: &keyring_core::Error) -> StorageError {
    match error {
        keyring_core::Error::BadDataFormat(..)
        | keyring_core::Error::BadEncoding(_)
        | keyring_core::Error::BadStoreFormat(_) => StorageError::InvalidData,
        _ => StorageError::Unavailable,
    }
}

impl SecretStore for KeyringSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let _guard = self.lock()?;
        Ok(self
            .read_map(account)?
            .and_then(|map| map.get(key).cloned()))
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let mut map = self.read_map(account)?.unwrap_or_default();
        map.insert(key.to_string(), value.to_vec());
        self.write_map(account, &map)
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let Some(mut map) = self.read_map(account)? else {
            return Ok(());
        };
        if map.remove(key).is_none() {
            return Ok(());
        }
        if map.is_empty() {
            let entry = self.account_entry(account)?;
            match entry.delete_credential() {
                Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
                Err(error) => Err(map_keyring_error(&error)),
            }
        } else {
            self.write_map(account, &map)
        }
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let _guard = self.lock()?;
        let entry = self.account_entry(account)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring_error(&error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::*;
    use crate::storage::secrets::test_support::{RecordingModifierStore, mock_keyring_store};
    use crate::storage::test_support::account;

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
        let secrets = KeyringSecretStore::open_with_modifiers(store, &modifiers)
            .expect("open with modifiers");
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
}
