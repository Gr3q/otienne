use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use keyring_core::{CredentialStore, Entry};

use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

const KEYRING_SERVICE: &str = "dev.calmcolumn.reader";
pub(super) const KEYRING_PROBE_SERVICE: &str = "dev.calmcolumn.reader.probe";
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
        let value = b"calmcolumn-secret-store-probe";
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

    fn delete_persisted_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.delete_all(account)
    }

    fn supports_persistent_storage(&self) -> bool {
        true
    }

    fn persists_writes(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests;
