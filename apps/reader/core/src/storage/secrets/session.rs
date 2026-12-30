use std::collections::HashMap;
use std::sync::Mutex;

use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

#[derive(Default)]
pub struct SessionSecretStore {
    secrets: Mutex<HashMap<SecretKey, Vec<u8>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SecretKey {
    account: AccountRef,
    key: String,
}

impl SecretKey {
    fn new(account: &AccountRef, key: &str) -> Self {
        Self {
            account: account.clone(),
            key: key.to_string(),
        }
    }
}

impl SessionSecretStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for SessionSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        Ok(secrets.get(&SecretKey::new(account, key)).cloned())
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.insert(SecretKey::new(account, key), value.to_vec());
        Ok(())
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.remove(&SecretKey::new(account, key));
        Ok(())
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let mut secrets = self.secrets.lock().map_err(|_| StorageError::Unavailable)?;
        secrets.retain(|secret, _| &secret.account != account);
        Ok(())
    }

    fn delete_persisted_all(&self, _account: &AccountRef) -> Result<(), StorageError> {
        Ok(())
    }

    fn supports_persistent_storage(&self) -> bool {
        false
    }

    fn persists_writes(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
