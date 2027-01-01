use super::CALLBACK_URL;
use crate::redirect::{RedirectCallbacks, is_auth_callback};

#[test]
fn auth_callback_filter_matches_scheme_host_and_path() {
    assert!(is_auth_callback(CALLBACK_URL));
    assert!(!is_auth_callback(
        "https://reader.example/auth/callback?code=code-1"
    ));
    assert!(!is_auth_callback(
        "dev.calmcolumn.reader://other/callback?code=code-1"
    ));
    assert!(!is_auth_callback(
        "dev.calmcolumn.reader://auth/other?code=code-1"
    ));
    assert!(!is_auth_callback("not a url"));
}

#[test]
fn stored_callbacks_ignore_non_auth_urls() {
    let callbacks = RedirectCallbacks::new();

    callbacks.store_callback("https://reader.example/not-a-callback");
    assert_eq!(callbacks.take_callback(), None);

    callbacks.store_callback(CALLBACK_URL);
    assert_eq!(callbacks.take_callback().as_deref(), Some(CALLBACK_URL));
}
