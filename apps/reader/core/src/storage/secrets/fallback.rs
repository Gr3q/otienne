use std::sync::Arc;

use keyring_core::CredentialStore;

use super::keyring::{EntryModifiers, KeyringSecretStore, owned_modifiers};
use super::session::SessionSecretStore;
use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

struct FallbackSecretStore {
    session: SessionSecretStore,
    initial_platform_store: Option<Arc<CredentialStore>>,
    open_platform_store: Box<dyn Fn() -> Option<Arc<CredentialStore>> + Send + Sync>,
    modifiers: EntryModifiers,
}

impl SecretStore for FallbackSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        match self.session.read(account, key)? {
            Some(value) => Ok(Some(value)),
            None => Err(StorageError::Unavailable),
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
        let mut platform_cleared = false;
        if let Some(store) = self.initial_platform_store.clone() {
            platform_cleared = KeyringSecretStore::new(store, self.modifiers.clone())
                .delete_all(account)
                .is_ok();
        }
        if !platform_cleared && let Some(store) = (self.open_platform_store)() {
            platform_cleared = KeyringSecretStore::new(store, self.modifiers.clone())
                .delete_all(account)
                .is_ok();
        }
        session_result?;
        if platform_cleared {
            Ok(())
        } else {
            Err(StorageError::Unavailable)
        }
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
        initial_platform_store,
        open_platform_store: Box::new(open_platform_store),
        modifiers: owned_modifiers(modifiers),
    })
}

#[cfg(test)]
mod tests;
