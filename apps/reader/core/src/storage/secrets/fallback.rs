use std::sync::Arc;

use keyring_core::CredentialStore;

use super::keyring::{EntryModifiers, KeyringSecretStore, owned_modifiers};
use super::session::SessionSecretStore;
use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

struct FallbackSecretStore {
    session: SessionSecretStore,
    platform_store: Option<Arc<CredentialStore>>,
    modifiers: EntryModifiers,
}

impl SecretStore for FallbackSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        match self.session.read(account, key)? {
            Some(value) => Ok(Some(value)),
            None if self.platform_store.is_some() => Err(StorageError::Unavailable),
            None => Ok(None),
        }
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        self.session.write(account, key, value)
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        self.session.delete(account, key)
    }

    fn delete_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        let session_result = self.session.delete_all(account);
        let platform_result = match &self.platform_store {
            Some(store) => {
                KeyringSecretStore::new(store.clone(), self.modifiers.clone()).delete_all(account)
            }
            None => Ok(()),
        };
        session_result?;
        platform_result
    }
}

#[must_use]
pub fn secret_store_or_session(
    platform_store: Option<Arc<CredentialStore>>,
) -> Arc<dyn SecretStore> {
    secret_store_or_session_with(move || platform_store.clone())
}

#[must_use]
pub fn secret_store_or_session_with<F>(open_platform_store: F) -> Arc<dyn SecretStore>
where
    F: Fn() -> Option<Arc<CredentialStore>> + Send + Sync + 'static,
{
    secret_store_or_session_with_modifiers(open_platform_store, &[])
}

#[must_use]
pub fn secret_store_or_session_with_modifiers<F>(
    open_platform_store: F,
    modifiers: &[(&str, &str)],
) -> Arc<dyn SecretStore>
where
    F: Fn() -> Option<Arc<CredentialStore>> + Send + Sync + 'static,
{
    let initial_platform_store = open_platform_store();
    if let Some(store) = initial_platform_store.clone()
        && let Ok(secrets) = KeyringSecretStore::open_with_modifiers(store, modifiers)
    {
        return Arc::new(secrets);
    }
    Arc::new(FallbackSecretStore {
        session: SessionSecretStore::new(),
        platform_store: initial_platform_store,
        modifiers: owned_modifiers(modifiers),
    })
}

#[cfg(test)]
mod tests;
