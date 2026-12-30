use std::sync::{Arc, Mutex};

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
    Unavailable { store: Option<Arc<CredentialStore>> },
    Persistent(Arc<KeyringSecretStore>),
}

enum PlatformAccess {
    Unsupported,
    Unavailable,
    Persistent(Arc<KeyringSecretStore>),
}

enum PersistedCleanup {
    Opened(Arc<KeyringSecretStore>),
    Raw(Arc<CredentialStore>),
}

struct FallbackSecretStore {
    session: SessionSecretStore,
    platform: Mutex<PlatformState>,
    open_platform_store: Box<dyn Fn() -> PlatformStoreAvailability + Send + Sync>,
    modifiers: EntryModifiers,
}

impl FallbackSecretStore {
    fn lock_platform(&self) -> Result<std::sync::MutexGuard<'_, PlatformState>, StorageError> {
        self.platform.lock().map_err(|_| StorageError::Unavailable)
    }

    fn access(&self) -> Result<PlatformAccess, StorageError> {
        let mut state = self.lock_platform()?;
        let existing = match &*state {
            PlatformState::Unsupported => return Ok(PlatformAccess::Unsupported),
            PlatformState::Persistent(store) => {
                return Ok(PlatformAccess::Persistent(Arc::clone(store)));
            }
            PlatformState::Unavailable { store } => store.clone(),
        };
        let store = match existing {
            Some(store) => store,
            None => match (self.open_platform_store)() {
                PlatformStoreAvailability::Available(store) => store,
                PlatformStoreAvailability::Unavailable => {
                    return Ok(PlatformAccess::Unavailable);
                }
                PlatformStoreAvailability::Unsupported => {
                    *state = PlatformState::Unsupported;
                    return Ok(PlatformAccess::Unsupported);
                }
            },
        };
        let modifiers = modifier_refs(&self.modifiers);
        if let Ok(opened) = KeyringSecretStore::open_with_modifiers(store.clone(), &modifiers) {
            let opened = Arc::new(opened);
            *state = PlatformState::Persistent(Arc::clone(&opened));
            Ok(PlatformAccess::Persistent(opened))
        } else {
            *state = PlatformState::Unavailable { store: Some(store) };
            Ok(PlatformAccess::Unavailable)
        }
    }

    fn clear_persisted(&self, account: &AccountRef) -> Result<(), StorageError> {
        let target = {
            let mut state = self.lock_platform()?;
            let (target, mark_unsupported) = match &*state {
                PlatformState::Unsupported => (None, false),
                PlatformState::Persistent(store) => {
                    (Some(PersistedCleanup::Opened(Arc::clone(store))), false)
                }
                PlatformState::Unavailable { store: Some(store) } => {
                    (Some(PersistedCleanup::Raw(Arc::clone(store))), false)
                }
                PlatformState::Unavailable { store: None } => match (self.open_platform_store)() {
                    PlatformStoreAvailability::Available(store) => {
                        (Some(PersistedCleanup::Raw(store)), false)
                    }
                    PlatformStoreAvailability::Unavailable => {
                        return Err(StorageError::Unavailable);
                    }
                    PlatformStoreAvailability::Unsupported => (None, true),
                },
            };
            if mark_unsupported {
                *state = PlatformState::Unsupported;
            }
            target
        };
        match target {
            None => Ok(()),
            Some(PersistedCleanup::Opened(store)) => store.delete_persisted_all(account),
            Some(PersistedCleanup::Raw(store)) => {
                KeyringSecretStore::new(store, self.modifiers.clone()).delete_all(account)
            }
        }
    }
}

fn modifier_refs(modifiers: &EntryModifiers) -> Vec<(&str, &str)> {
    modifiers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

impl SecretStore for FallbackSecretStore {
    fn read(&self, account: &AccountRef, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        if let Some(value) = self.session.read(account, key)? {
            return Ok(Some(value));
        }
        match self.access()? {
            PlatformAccess::Unsupported => Ok(None),
            PlatformAccess::Unavailable => Err(StorageError::Unavailable),
            PlatformAccess::Persistent(store) => store.read(account, key),
        }
    }

    fn write(&self, account: &AccountRef, key: &str, value: &[u8]) -> Result<(), StorageError> {
        match self.access()? {
            PlatformAccess::Unsupported | PlatformAccess::Unavailable => {
                self.session.write(account, key, value)
            }
            PlatformAccess::Persistent(store) => {
                store.write(account, key, value)?;
                self.session.write(account, key, value)
            }
        }
    }

    fn delete(&self, account: &AccountRef, key: &str) -> Result<(), StorageError> {
        let session_result = self.session.delete(account, key);
        let persisted_result = match self.access()? {
            PlatformAccess::Unsupported | PlatformAccess::Unavailable => Ok(()),
            PlatformAccess::Persistent(store) => store.delete(account, key),
        };
        session_result?;
        persisted_result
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

    fn supports_persistent_storage(&self) -> bool {
        self.platform
            .lock()
            .map_or(true, |state| !matches!(&*state, PlatformState::Unsupported))
    }

    fn persists_writes(&self) -> bool {
        self.platform
            .lock()
            .is_ok_and(|state| matches!(&*state, PlatformState::Persistent(_)))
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
            PlatformState::Unavailable { store: Some(store) }
        }
        PlatformStoreAvailability::Unavailable => PlatformState::Unavailable { store: None },
        PlatformStoreAvailability::Unsupported => PlatformState::Unsupported,
    };
    Arc::new(FallbackSecretStore {
        session: SessionSecretStore::new(),
        platform: Mutex::new(platform),
        open_platform_store: Box::new(open_platform_store),
        modifiers: owned_modifiers(modifiers),
    })
}

#[cfg(test)]
mod tests;
