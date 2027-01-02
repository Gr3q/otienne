use super::*;
use crate::storage::tests::test_support::account;

#[test]
fn session_secret_store_scopes_secrets_by_account_and_key() {
    let secrets = SessionSecretStore::new();
    let maya = account("maya");
    let sam = account("sam");

    secrets
        .write(&maya, "credentials", b"maya-secret")
        .expect("maya");
    secrets
        .write(&sam, "credentials", b"sam-secret")
        .expect("sam");
    assert_eq!(
        secrets.read(&maya, "credentials").expect("maya read"),
        Some(b"maya-secret".to_vec())
    );
    secrets.delete_all(&maya).expect("delete maya");
    assert_eq!(secrets.read(&maya, "credentials").expect("maya gone"), None);
    assert_eq!(
        secrets.read(&sam, "credentials").expect("sam kept"),
        Some(b"sam-secret".to_vec())
    );
}
