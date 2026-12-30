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
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use super::super::keyring::KeyringSecretStore;
    use super::*;
    use crate::storage::secrets::test_support::{
        RecordingModifierStore, fail_probe_entry, mock_keyring_store,
    };
    use crate::storage::test_support::account;

    #[test]
    fn unavailable_platform_store_falls_back_to_session_only() {
        let (_raw, typed) = mock_keyring_store();
        fail_probe_entry(&typed);
        let Err(error) = KeyringSecretStore::open(typed.clone()) else {
            panic!("probe should fail");
        };
        assert_eq!(error, StorageError::Unavailable);

        fail_probe_entry(&typed);
        let secrets = secret_store_or_session(Some(typed.clone()));
        let maya = account("maya");
        secrets
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback write");
        assert_eq!(
            secrets
                .read(&maya, "credentials")
                .expect("session fallback read"),
            Some(b"session-only".to_vec())
        );

        fail_probe_entry(&typed);
        let reopened = secret_store_or_session(Some(typed));
        assert_eq!(
            reopened
                .read(&maya, "credentials")
                .expect_err("reopened read"),
            StorageError::Unavailable
        );
    }

    #[test]
    fn fallback_store_serves_current_session_secrets_without_platform_store() {
        let fallback = secret_store_or_session_with(|| None);
        let maya = account("maya");
        fallback
            .write(&maya, "credentials", b"session-secret")
            .expect("session write");
        assert_eq!(
            fallback.read(&maya, "credentials").expect("session read"),
            Some(b"session-secret".to_vec())
        );
        assert_eq!(
            fallback
                .delete_all(&maya)
                .expect_err("platform cleanup unavailable"),
            StorageError::Unavailable
        );
        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("session cleared"),
            StorageError::Unavailable
        );
    }

    #[test]
    fn fallback_store_clears_earlier_platform_secrets_on_delete_all() {
        let (_raw, typed) = mock_keyring_store();
        let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
        let maya = account("maya");
        let sam = account("sam");
        platform
            .write(&maya, "credentials", b"maya-credentials")
            .expect("maya credentials");
        platform
            .write(&maya, "session", b"maya-session")
            .expect("maya session");
        platform
            .write(&sam, "credentials", b"sam-credentials")
            .expect("sam credentials");

        fail_probe_entry(&typed);
        let fallback = secret_store_or_session(Some(typed));
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        fallback.delete_all(&maya).expect("fallback delete all");

        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("fallback credentials"),
            StorageError::Unavailable
        );
        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
        assert_eq!(
            platform.read(&sam, "credentials").expect("sam credentials"),
            Some(b"sam-credentials".to_vec())
        );
    }

    #[test]
    fn fallback_store_uses_configured_modifiers_for_platform_cleanup() {
        let inner = keyring_core::mock::Store::new().expect("mock keyring store");
        let recording = Arc::new(RecordingModifierStore {
            inner,
            expected_modifiers: vec![(
                "access-policy".to_string(),
                "when-unlocked-this-device-only".to_string(),
            )],
            builds: AtomicU64::new(0),
        });
        let store: Arc<CredentialStore> = recording;
        let modifiers = [("access-policy", "when-unlocked-this-device-only")];
        let platform =
            KeyringSecretStore::open_with_modifiers(store.clone(), &modifiers).expect("open");
        let maya = account("maya");
        platform
            .write(&maya, "credentials", b"credentials")
            .expect("write credentials");
        platform
            .write(&maya, "session", b"session")
            .expect("write session");

        let available = Arc::new(AtomicBool::new(false));
        let gate = Arc::clone(&available);
        let cleanup_store = store;
        let fallback = secret_store_or_session_with_modifiers(
            move || {
                if gate.load(Ordering::SeqCst) {
                    Some(cleanup_store.clone())
                } else {
                    None
                }
            },
            &modifiers,
        );
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        available.store(true, Ordering::SeqCst);
        fallback.delete_all(&maya).expect("fallback cleanup");

        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
    }

    #[test]
    fn fallback_store_retries_platform_store_for_cleanup() {
        let (_raw, typed) = mock_keyring_store();
        let platform = KeyringSecretStore::open(typed.clone()).expect("open platform store");
        let maya = account("maya");
        platform
            .write(&maya, "credentials", b"maya-credentials")
            .expect("maya credentials");
        platform
            .write(&maya, "session", b"maya-session")
            .expect("maya session");

        let available = Arc::new(AtomicBool::new(false));
        let cleanup_store = typed;
        let gate = Arc::clone(&available);
        let fallback = secret_store_or_session_with(move || {
            if gate.load(Ordering::SeqCst) {
                Some(cleanup_store.clone())
            } else {
                None
            }
        });
        fallback
            .write(&maya, "credentials", b"session-only")
            .expect("session fallback");
        available.store(true, Ordering::SeqCst);
        fallback.delete_all(&maya).expect("fallback cleanup");

        assert_eq!(
            fallback
                .read(&maya, "credentials")
                .expect_err("fallback credentials"),
            StorageError::Unavailable
        );
        assert_eq!(
            platform
                .read(&maya, "credentials")
                .expect("platform credentials"),
            None
        );
        assert_eq!(
            platform.read(&maya, "session").expect("platform session"),
            None
        );
    }
}
