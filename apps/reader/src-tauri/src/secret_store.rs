use std::sync::Arc;

use keyring_core::CredentialStore;
use otium_reader_core::{SecretStore, secret_store_or_session_with_modifiers};

#[cfg(target_os = "android")]
use crate::android;

#[cfg(target_os = "ios")]
const ENTRY_MODIFIERS: &[(&str, &str)] = &[("access-policy", "when-unlocked-this-device-only")];
#[cfg(not(target_os = "ios"))]
const ENTRY_MODIFIERS: &[(&str, &str)] = &[];

pub fn open() -> Arc<dyn SecretStore> {
    secret_store_or_session_with_modifiers(platform_store, ENTRY_MODIFIERS)
}

#[cfg(target_os = "android")]
fn platform_store() -> Option<Arc<CredentialStore>> {
    android::keyring_store()
}

#[cfg(target_os = "ios")]
fn platform_store() -> Option<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = apple_native_keyring_store::protected::Store::new().ok()?;
    Some(store)
}

#[cfg(target_os = "linux")]
fn platform_store() -> Option<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = zbus_secret_service_keyring_store::Store::new().ok()?;
    Some(store)
}

#[cfg(target_os = "macos")]
fn platform_store() -> Option<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = apple_native_keyring_store::keychain::Store::new().ok()?;
    Some(store)
}

#[cfg(target_os = "windows")]
fn platform_store() -> Option<Arc<CredentialStore>> {
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new().ok()?;
    Some(store)
}

#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
)))]
fn platform_store() -> Option<Arc<CredentialStore>> {
    None
}
