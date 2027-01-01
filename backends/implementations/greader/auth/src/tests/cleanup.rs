use super::*;

#[tokio::test]
async fn fallback_launch_sign_out_and_forget_clear_earlier_os_store_secrets() {
    let model = FakeGreader::start().await;
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let mut first = provider_with_secrets(Arc::clone(&persistent));
    let session = sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    assert!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("persistent credentials")
            .is_some()
    );
    assert!(
        persistent
            .read(&account, SESSION_SECRET_KEY)
            .expect("persistent session")
            .is_some()
    );

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = provider_with_secrets(Arc::clone(&fallback));

    let fallback_session = sign_in(&mut second, &model).await;
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials")
            .is_some()
    );
    assert!(!fallback.persists_writes());
    available.store(true, Ordering::SeqCst);
    second
        .sign_out(&fallback_session)
        .await
        .expect("sign out fallback session");
    assert_eq!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials cleared"),
        None
    );
    assert_eq!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared persistent credentials"),
        None
    );
    assert_eq!(
        persistent
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared persistent session"),
        None
    );

    let _session = sign_in(&mut first, &model).await;
    assert!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("new persistent credentials")
            .is_some()
    );
    second
        .forget_account(&account)
        .await
        .expect("forget account from fallback launch");
    assert_eq!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared credentials"),
        None
    );
    assert_eq!(
        persistent
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared session"),
        None
    );
}

#[tokio::test]
async fn pending_cleanup_preserves_active_fallback_session() {
    let model = FakeGreader::start().await;
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let mut first = provider_with_secrets(Arc::clone(&persistent));
    let old_session = sign_in(&mut first, &model).await;
    let account = account_ref(&old_session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = provider_with_secrets(Arc::clone(&fallback));
    let active_session = sign_in(&mut second, &model).await;
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("fallback credentials")
            .is_some()
    );
    assert!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old persistent credentials")
            .is_some()
    );

    available.store(true, Ordering::SeqCst);
    second
        .clear_pending_secret_cleanup(&account)
        .await
        .expect("persistent cleanup");
    assert_eq!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared persistent credentials"),
        None
    );
    assert_eq!(
        persistent
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared persistent session"),
        None
    );
    assert!(
        fallback
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("preserved fallback credentials")
            .is_some()
    );
    assert!(
        fallback
            .read(&account, SESSION_SECRET_KEY)
            .expect("preserved fallback session")
            .is_some()
    );
    let validated = second
        .validate_session(&active_session)
        .await
        .expect("active fallback session preserved");
    assert_eq!(validated.session_ref, active_session.session_ref);
}

#[tokio::test]
async fn corrupt_stored_secret_requires_sign_in_on_launch_and_selection() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);
    corrupt_account_secret(&store, &account);

    let mut second =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("launch coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared corrupt secret"),
        None
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        0
    );
    drop(second);

    let mut third =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("sign-in coordinator");
    let _session = coordinator_sign_in(&mut third, &model).await;
    assert_eq!(model.login_count(), 2);
    corrupt_account_secret(&store, &account);
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("selection coordinator");
    assert_eq!(
        fourth
            .select_account(&account)
            .await
            .expect("select corrupt account"),
        AccountSelection::SignInRequired
    );
    assert!(fourth.snapshot().active_session.is_none());
    assert!(!fourth.snapshot().accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared corrupt session"),
        None
    );
}

#[tokio::test]
async fn corrupt_saved_credentials_on_rejected_session_requires_sign_in() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);
    model.expire();
    secrets
        .write(&account, CREDENTIALS_SECRET_KEY, b"corrupt credentials")
        .expect("corrupt credentials");

    let mut second =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("second coordinator");
    second.restore_active_account().await;
    assert_eq!(second.snapshot().active_session, Some(session.clone()));
    let error = second
        .validate_session(&session)
        .await
        .expect_err("rejected session with damaged credentials");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("credentials"),
        None
    );
    assert_eq!(
        secrets.read(&account, SESSION_SECRET_KEY).expect("session"),
        None
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    assert_eq!(model.login_count(), 2);
    assert_eq!(session.identity.user_id, "alice");
}

#[tokio::test]
async fn removing_account_while_os_store_unavailable_retries_cleanup_later() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store.clone()));
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback coordinator");
    second
        .forget_account(&account)
        .await
        .expect("remove account offline");
    assert_eq!(second.snapshot().accounts.len(), 0);
    assert!(second.snapshot().active_session.is_none());
    assert_eq!(storage.load_accounts().expect("stored accounts").len(), 0);
    assert_eq!(storage.load_active_account().expect("active"), None);
    let pending = storage
        .load_pending_secret_cleanups()
        .expect("pending cleanups");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].account, account);
    assert_eq!(pending[0].backend_kind, "greader");
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("leftover credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("leftover session")
            .is_some()
    );
    drop(second);

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store));
    let mut third = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback retry coordinator");
    third.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("still leftover credentials")
            .is_some()
    );
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("persistent cleanup coordinator");
    fourth.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanups")
            .len(),
        0
    );
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared credentials"),
        None
    );
    assert_eq!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared session"),
        None
    );
    assert_eq!(fourth.snapshot().accounts.len(), 0);
    assert!(fourth.snapshot().active_session.is_none());
    fourth.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("idempotent cleanup")
            .len(),
        0
    );
}

#[tokio::test]
async fn pending_cleanup_survives_fallback_sign_in_and_clears_old_secrets_on_recovery() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("cleanup coordinator");
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials")
            .is_some()
    );
    drop(second);

    let fallback = gated_platform_store(&available, store.clone());
    let mut third = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback coordinator");
    let new_session = coordinator_sign_in(&mut third, &model).await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup preserved")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials remain")
            .is_some()
    );
    let validated = third
        .validate_session(&new_session)
        .await
        .expect("session-only session");
    assert_eq!(validated.identity.user_id, "alice");
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("recovered coordinator");
    fourth.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup cleared")
            .len(),
        0
    );
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials cleared"),
        None
    );
    assert_eq!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("old session cleared"),
        None
    );
    assert!(fourth.snapshot().active_session.is_none());
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
}

#[tokio::test]
async fn persistent_sign_in_resolves_pending_cleanup_without_deleting_new_access() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    fail_probe(&store);
    fail_account_entry(&store, &account);
    let fallback = secret_store_or_session(Some(store.clone()));
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("cleanup coordinator");
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    drop(second);

    let mut third =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("persistent coordinator");
    let new_session = coordinator_sign_in(&mut third, &model).await;
    assert_ne!(new_session.session_ref, session.session_ref);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("new credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("new session")
            .is_some()
    );
    drop(third);

    let mut fourth =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("restart coordinator");
    fourth.restore_active_account().await;
    assert_eq!(fourth.snapshot().active_session, Some(new_session));
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("new credentials kept")
            .is_some()
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no pending cleanup")
            .len(),
        0
    );
}

#[tokio::test]
async fn supported_platform_open_failure_preserves_access_and_retries_cleanup() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let secrets = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    drop(first);

    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("open-failure coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(snapshot.accounts[0].has_stored_access);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    let error = second
        .select_account(&account)
        .await
        .expect_err("open failure preserves access");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("stored credentials")
            .is_some()
    );

    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup")
            .len(),
        1
    );
    second.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("still pending")
            .len(),
        1
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("old credentials remain")
            .is_some()
    );

    available.store(true, Ordering::SeqCst);
    second.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleanup resolved")
            .len(),
        0
    );
    assert_eq!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("cleared credentials"),
        None
    );
    assert_eq!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("cleared session"),
        None
    );
}
