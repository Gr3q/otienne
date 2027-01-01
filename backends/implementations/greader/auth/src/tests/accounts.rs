use super::*;

#[tokio::test]
async fn coordinator_restores_active_account_with_persistent_store_across_restart() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let secrets = persistent_secrets();
    let mut first = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&secrets))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    drop(first);

    let mut second = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&secrets))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("second coordinator");
    assert!(second.snapshot().active_session.is_none());
    second.restore_active_account().await;
    assert_eq!(second.snapshot().active_session, Some(session.clone()));
    let validated = second
        .validate_session(&session)
        .await
        .expect("validate restored session");
    assert_eq!(validated.identity.user_id, "alice");
    assert_eq!(model.login_count(), 1);

    second.sign_out(&session).await.expect("sign out");
    drop(second);
    let mut third = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&secrets))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("third coordinator");
    third.restore_active_account().await;
    assert!(third.snapshot().active_session.is_none());
}

#[tokio::test]
async fn selecting_account_activates_stored_session_when_validation_server_unavailable() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let secrets = persistent_secrets();
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let mut first =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    assert_eq!(model.login_count(), 1);
    drop(first);

    model.set_validation_failure(true);
    let mut second =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage.clone())
            .expect("second coordinator");
    assert!(second.snapshot().active_session.is_none());
    assert_eq!(
        second
            .select_account(&account)
            .await
            .expect("select offline"),
        AccountSelection::Active {
            session: session.clone(),
            validation: ValidationStatus::Deferred,
        }
    );
    assert_eq!(second.snapshot().active_session, Some(session.clone()));
    assert_eq!(
        storage
            .load_active_account()
            .expect("persisted active account"),
        Some(account.clone())
    );
    assert!(
        second
            .snapshot()
            .accounts
            .iter()
            .all(|saved| saved.has_stored_access)
    );
    assert_eq!(model.login_count(), 1);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("stored credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("stored session")
            .is_some()
    );

    model.set_validation_failure(false);
    let validated = second
        .validate_session(&session)
        .await
        .expect("online validation");
    assert_eq!(validated.identity.user_id, "alice");
    assert_eq!(model.login_count(), 1);
}

#[tokio::test]
async fn unavailable_os_store_on_launch_and_selection_preserves_stored_access() {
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
        .expect("fallback coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(snapshot.accounts[0].has_stored_access);
    assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("stored credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("stored session")
            .is_some()
    );

    let error = second
        .select_account(&account)
        .await
        .expect_err("transient store error");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert!(second.snapshot().active_session.is_none());
    assert!(second.snapshot().accounts[0].has_stored_access);
    assert!(
        secrets
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("preserved credentials")
            .is_some()
    );
    assert!(
        secrets
            .read(&account, SESSION_SECRET_KEY)
            .expect("preserved session")
            .is_some()
    );
    assert_eq!(model.login_count(), 1);
    drop(second);

    let mut third = AuthCoordinator::new(vec![boxed_provider(Arc::clone(&secrets))], storage)
        .expect("persistent coordinator");
    third.restore_active_account().await;
    assert_eq!(third.snapshot().active_session, Some(session));
    assert_eq!(model.login_count(), 1);
}

#[tokio::test]
async fn session_only_fallback_sign_in_and_use_still_works() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let fallback = secret_store_or_session_with(|| None);
    let mut coordinator = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("fallback coordinator");
    let session = coordinator_sign_in(&mut coordinator, &model).await;
    assert_eq!(coordinator.snapshot().active_session, Some(session.clone()));
    assert!(coordinator.snapshot().accounts[0].has_stored_access);
    let validated = coordinator
        .validate_session(&session)
        .await
        .expect("validate session-only session");
    assert_eq!(validated.identity.user_id, "alice");
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("set preference");
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("load preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(model.login_count(), 1);
}

#[tokio::test]
async fn session_only_restart_requires_sign_in_and_completes_cleanup() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let fallback = secret_store_or_session_with(|| None);
    let mut first = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");
    drop(first);

    let fallback = secret_store_or_session_with(|| None);
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("restart coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("resolved pending cleanup")
            .len(),
        0
    );
    assert_eq!(
        second
            .select_account(&account)
            .await
            .expect("select account"),
        AccountSelection::SignInRequired
    );
    assert!(second.snapshot().active_session.is_none());
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued cleanup")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    let outcome = second.sign_out(&session).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(!second.snapshot().accounts[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued sign-out cleanup")
            .len(),
        0
    );

    let session = coordinator_sign_in(&mut second, &model).await;
    let outcome = second
        .forget_account(&account_ref(&session))
        .await
        .expect("remove account");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert_eq!(second.snapshot().accounts.len(), 0);
    assert_eq!(storage.load_accounts().expect("stored accounts").len(), 0);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("no queued removal cleanup")
            .len(),
        0
    );
}

#[tokio::test]
async fn session_only_restart_marks_all_saved_accounts_sign_in_required() {
    let model_one = FakeGreader::start().await;
    let model_two = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let fallback = secret_store_or_session_with(|| None);
    let mut first = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("first coordinator");
    let first_session = coordinator_sign_in(&mut first, &model_one).await;
    let second_session = coordinator_sign_in(&mut first, &model_two).await;
    let first_account = account_ref(&first_session);
    let second_account = account_ref(&second_session);
    assert_ne!(first_account, second_account);
    assert_eq!(first.snapshot().accounts.len(), 2);
    storage
        .set_preference(&first_account, "show_read.feed", &serde_json::json!(true))
        .expect("first preference");
    storage
        .set_preference(&second_account, "show_read.feed", &serde_json::json!(false))
        .expect("second preference");
    drop(first);

    let fallback = secret_store_or_session_with(|| None);
    let mut second = AuthCoordinator::new(vec![boxed_provider(fallback)], storage.clone())
        .expect("restart coordinator");
    second.restore_active_account().await;
    let snapshot = second.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 2);
    assert!(
        snapshot
            .accounts
            .iter()
            .all(|saved| !saved.has_stored_access)
    );
    let stored = storage.load_accounts().expect("stored accounts");
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|saved| !saved.has_stored_access));
    assert_eq!(
        storage
            .load_preferences(&first_account)
            .expect("first preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        storage
            .load_preferences(&second_account)
            .expect("second preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(false))
    );
    assert_eq!(
        second
            .select_account(&first_account)
            .await
            .expect("select inactive account"),
        AccountSelection::SignInRequired
    );
    assert_eq!(
        second
            .select_account(&second_account)
            .await
            .expect("select active account"),
        AccountSelection::SignInRequired
    );
    assert!(second.snapshot().active_session.is_none());
}

#[tokio::test]
async fn unavailable_platform_store_recovers_for_selection_without_restart() {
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
        .expect("fallback coordinator");
    second.restore_active_account().await;
    assert!(second.snapshot().active_session.is_none());
    assert!(second.snapshot().accounts[0].has_stored_access);
    let error = second
        .select_account(&account)
        .await
        .expect_err("unavailable store selection");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    assert!(second.snapshot().accounts[0].has_stored_access);

    available.store(true, Ordering::SeqCst);
    assert_eq!(
        second
            .select_account(&account)
            .await
            .expect("recovered selection"),
        AccountSelection::Active {
            session: session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    assert_eq!(second.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn unavailable_platform_store_recovers_for_sign_in_without_restart() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let storage = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let available = Arc::new(AtomicBool::new(false));
    let fallback = gated_platform_store(&available, store.clone());
    let mut coordinator =
        AuthCoordinator::new(vec![boxed_provider(Arc::clone(&fallback))], storage.clone())
            .expect("fallback coordinator");
    let first_session = coordinator_sign_in(&mut coordinator, &model).await;
    let account = account_ref(&first_session);
    assert!(!fallback.persists_writes());
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");

    available.store(true, Ordering::SeqCst);
    let second_session = coordinator_sign_in(&mut coordinator, &model).await;
    assert!(fallback.persists_writes());
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
    let platform = KeyringSecretStore::open(store.clone()).expect("open platform store");
    assert!(
        platform
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("persistent credentials")
            .is_some()
    );
    assert!(
        platform
            .read(&account, SESSION_SECRET_KEY)
            .expect("persistent session")
            .is_some()
    );
    drop(coordinator);

    let persistent = Arc::new(KeyringSecretStore::open(store).expect("open platform store"))
        as Arc<dyn SecretStore>;
    let mut restarted = AuthCoordinator::new(vec![boxed_provider(persistent)], storage.clone())
        .expect("restart coordinator");
    restarted.restore_active_account().await;
    assert_eq!(restarted.snapshot().active_session, Some(second_session));
}

#[tokio::test]
async fn selecting_sign_in_needed_account_does_not_restore_stale_os_store_session() {
    let model = FakeGreader::start().await;
    let root = tempdir().expect("temporary directory");
    let raw = keyring_core::mock::Store::new().expect("mock keyring store");
    let store: Arc<keyring_core::CredentialStore> = raw;
    let persistent = Arc::new(KeyringSecretStore::open(store.clone()).expect("open platform store"))
        as Arc<dyn SecretStore>;

    let mut first = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&persistent))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("first coordinator");
    let session = coordinator_sign_in(&mut first, &model).await;
    let account = account_ref(&session);
    assert_eq!(model.login_count(), 1);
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
    drop(first);

    fail_probe(&store);
    let fallback = secret_store_or_session(Some(store.clone()));
    let mut second = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&fallback))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("fallback coordinator");
    second.restore_active_account().await;
    let fallback_session = coordinator_sign_in(&mut second, &model).await;
    assert_eq!(model.login_count(), 2);
    fail_account_entry(&store, &account);
    second
        .sign_out(&fallback_session)
        .await
        .expect("sign out fallback session");
    assert!(
        second
            .snapshot()
            .accounts
            .iter()
            .all(|saved| !saved.has_stored_access)
    );
    assert!(
        persistent
            .read(&account, CREDENTIALS_SECRET_KEY)
            .expect("leftover credentials")
            .is_some()
    );
    assert!(
        persistent
            .read(&account, SESSION_SECRET_KEY)
            .expect("leftover session")
            .is_some()
    );
    drop(second);

    let mut third = AuthCoordinator::new(
        vec![boxed_provider(Arc::clone(&persistent))],
        Arc::new(SqliteAppStorage::new(root.path().to_path_buf())) as Arc<dyn AppStorage>,
    )
    .expect("third coordinator");
    assert!(
        third
            .snapshot()
            .accounts
            .iter()
            .all(|saved| !saved.has_stored_access)
    );
    assert_eq!(
        third
            .select_account(&account)
            .await
            .expect("select sign-in-needed account"),
        AccountSelection::SignInRequired
    );
    assert!(third.snapshot().active_session.is_none());
    assert_eq!(model.login_count(), 2);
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
