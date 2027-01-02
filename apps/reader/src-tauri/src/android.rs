use std::sync::{Arc, OnceLock};

use android_native_keyring_store::by_store::store::StoreConfig;
use android_native_keyring_store::{AndroidContext, Store};
use jni::EnvUnowned;
use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::JObject;
use keyring_core::CredentialStore;

static ANDROID_CONTEXT: OnceLock<Option<AndroidContext>> = OnceLock::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_calmcolumn_reader_MainActivity_initPlatformTls<'caller>(
    mut env: EnvUnowned<'caller>,
    _activity: JObject<'caller>,
    context: JObject<'caller>,
) {
    env.with_env(|env| rustls_platform_verifier::android::init_with_env(env, context))
        .resolve::<ThrowRuntimeExAndDefault>();
}

// android-native-keyring-store 2.0.0 uses jni 0.21; keep that bridge separate from
// the shell's jni 0.22 TLS bridge so both JNI ABIs can coexist.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_calmcolumn_reader_MainActivity_initPlatformSecretStorage<
    'caller,
>(
    mut env: jni_021::JNIEnv<'caller>,
    _activity: jni_021::objects::JObject<'caller>,
    context: jni_021::objects::JObject<'caller>,
) {
    let captured = AndroidContext::new(&mut env, &context).ok();
    let _ = ANDROID_CONTEXT.set(captured);
}

pub fn keyring_store() -> Option<Arc<CredentialStore>> {
    let context = ANDROID_CONTEXT.get()?.clone()?;
    let store: Arc<CredentialStore> =
        Store::new_with_context(context, StoreConfig::default()).ok()?;
    Some(store)
}
