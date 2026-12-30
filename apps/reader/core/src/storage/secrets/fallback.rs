use std::sync::Arc;

use keyring_core::CredentialStore;

use super::keyring::{EntryModifiers, KeyringSecretStore, owned_modifiers};
use super::session::SessionSecretStore;
use crate::AccountRef;
use crate::storage::{SecretStore, StorageError};

pub enum PlatformStoreAvailability {
    Unsupported,
    Unavailable,
    Available(Arc<CredentialStore>),
}

enum PlatformState {
    Unsupported,
    Unavailable,
    Store(Arc<CredentialStore>),
}

struct FallbackSecretStore {
    session: SessionSecretStore,
    platform: PlatformState,
    open_platform_store: Box<dyn Fn() -> PlatformStoreAvailability + Send + Sync>,
    modifiers: EntryModifiers,
}

impl FallbackSecretStore {
    fn clear_persisted(&self, account: &AccountRef) -> Result<(), StorageError> {
        match &self.platform {
            PlatformState::Unsupported => Ok(()),
            PlatformState::Store(store) => {
                KeyringSecretStore::new(store.clone(), self.modifiers.clone()).delete_all(account)
            }
            PlatformState::Unavailable => match (self.open_platform_store)() {
                PlatformStoreAvailability::Available(store) => {
                    KeyringSecretStore::new(store, self.modifiers.clone()).delete_all(account)
                }
                PlatformStoreAvailability::Unavailable => Err(StorageError::Unavailable),
                PlatformStoreAvailability::Unsupported => Ok(()),
            },
        }
    }
}

impl SecretStore for FallbackSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        match self.session.read(account, key)? {
            Some(value) => Ok(Some(value)),
            None => match &self.platform {
                PlatformState::Unsupported => Ok(None),
                PlatformState::Unavailable | PlatformState::Store(_) => {
                    Err(StorageError::Unavailable)
                }
            },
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
        let persisted_result = self.clear_persisted(account);
        session_result?;
        persisted_result
    }

    fn delete_persisted_all(&self, account: &AccountRef) -> Result<(), StorageError> {
        self.clear_persisted(account)
    }

    fn persists_writes(&self) -> bool {
        false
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
    secret_store_with_platform(
        move || match open_platform_store() {
            Some(store) => PlatformStoreAvailability::Available(store),
            None => PlatformStoreAvailability::Unsupported,
        },
        modifiers,
    )
}

#[must_use]
pub fn secret_store_with_platform<F>(
    open_platform_store: F,
    modifiers: &[(&str, &str)],
) -> Arc<dyn SecretStore>
where
    F: Fn() -> PlatformStoreAvailability + Send + Sync + 'static,
{
    let initial = open_platform_store();
    let platform = match initial {
        PlatformStoreAvailability::Available(store) => {
            if let Ok(secrets) = KeyringSecretStore::open_with_modifiers(store.clone(), modifiers) {
                return Arc::new(secrets);
            }
            PlatformState::Store(store)
        }
        PlatformStoreAvailability::Unavailable => PlatformState::Unavailable,
        PlatformStoreAvailability::Unsupported => PlatformState::Unsupported,
    };
    Arc::new(FallbackSecretStore {
        session: SessionSecretStore::new(),
        platform,
        open_platform_store: Box::new(open_platform_store),
        modifiers: owned_modifiers(modifiers),
    })
}

#[cfg(test)]
mod tests;
