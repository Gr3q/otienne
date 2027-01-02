use std::sync::Arc;

use calmcolumn_reader_core::{PlatformStoreAvailability, SecretStore, secret_store_with_platform};
#[cfg(any(
    target_os = "ios",
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
))]
use keyring_core::CredentialStore;

#[cfg(target_os = "android")]
use crate::android;

#[cfg(target_os = "ios")]
const ENTRY_MODIFIERS: &[(&str, &str)] = &[("access-policy", "when-unlocked-this-device-only")];
#[cfg(not(target_os = "ios"))]
const ENTRY_MODIFIERS: &[(&str, &str)] = &[];

pub fn open() -> Arc<dyn SecretStore> {
    secret_store_with_platform(platform_store, ENTRY_MODIFIERS)
}

#[cfg(target_os = "android")]
fn platform_store() -> PlatformStoreAvailability {
    android::keyring_store().map_or(
        PlatformStoreAvailability::Unavailable,
        PlatformStoreAvailability::Available,
    )
}

#[cfg(target_os = "ios")]
fn platform_store() -> PlatformStoreAvailability {
    match apple_native_keyring_store::protected::Store::new() {
        Ok(store) => {
            let store: Arc<CredentialStore> = store;
            PlatformStoreAvailability::Available(store)
        }
        Err(_) => PlatformStoreAvailability::Unavailable,
    }
}

#[cfg(target_os = "linux")]
fn platform_store() -> PlatformStoreAvailability {
    match zbus_secret_service_keyring_store::Store::new() {
        Ok(store) => {
            let store: Arc<CredentialStore> = store;
            PlatformStoreAvailability::Available(store)
        }
        Err(_) => PlatformStoreAvailability::Unavailable,
    }
}

#[cfg(target_os = "macos")]
fn platform_store() -> PlatformStoreAvailability {
    match apple_native_keyring_store::keychain::Store::new() {
        Ok(store) => {
            let store: Arc<CredentialStore> = store;
            PlatformStoreAvailability::Available(store)
        }
        Err(_) => PlatformStoreAvailability::Unavailable,
    }
}

#[cfg(target_os = "windows")]
fn platform_store() -> PlatformStoreAvailability {
    match windows_native_keyring_store::Store::new() {
        Ok(store) => {
            let store: Arc<CredentialStore> = store;
            PlatformStoreAvailability::Available(store)
        }
        Err(_) => PlatformStoreAvailability::Unavailable,
    }
}

#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
)))]
fn platform_store() -> PlatformStoreAvailability {
    PlatformStoreAvailability::Unsupported
}
