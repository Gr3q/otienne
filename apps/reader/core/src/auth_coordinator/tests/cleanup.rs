use super::*;

#[tokio::test]
async fn forgetting_account_removes_local_state_and_queues_cleanup_when_provider_fails() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&maya);
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("preference");
    state.lock().expect("fake state").failures.forget_account = true;

    let outcome = coordinator
        .forget_account(&account)
        .await
        .expect("local removal completes");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 0);
    assert!(snapshot.active_session.is_none());
    assert_eq!(
        storage
            .load_preferences(&account)
            .expect("removed preferences")
            .values
            .len(),
        0
    );
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup"),
        vec![PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        }]
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(!fake.sessions.contains_key(&maya.session_ref.0));
    }

    state.lock().expect("fake state").failures.forget_account = false;
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanup")
            .len(),
        0
    );
    assert_eq!(reopened.snapshot().accounts.len(), 0);
    {
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
    reopened.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("idempotent cleanup")
            .len(),
        0
    );
    let fake = state.lock().expect("fake state");
    assert_eq!(fake.remove_account_calls, 2);
    assert_eq!(fake.clear_pending_cleanup_calls, 0);
}

#[tokio::test]
async fn sign_out_queues_cleanup_retry_when_provider_cleanup_fails() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    state.lock().expect("fake state").failures.sign_out = true;

    let outcome = coordinator
        .sign_out(&session)
        .await
        .expect("local sign-out completes");
    assert_eq!(
        outcome.remote,
        RemoteSignOut::Failed {
            category: AuthErrorCategory::Internal
        }
    );
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup"),
        vec![PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        }]
    );
    assert!(
        state
            .lock()
            .expect("fake state")
            .credentials
            .contains_key(&account)
    );

    state.lock().expect("fake state").failures.sign_out = false;
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanup")
            .len(),
        0
    );
    assert!(
        !state
            .lock()
            .expect("fake state")
            .credentials
            .contains_key(&account)
    );
    assert_eq!(reopened.snapshot().accounts.len(), 1);
    assert!(!reopened.snapshot().accounts[0].has_stored_access);
}

#[tokio::test]
async fn retry_pending_secret_cleanups_resolves_recovered_store_without_losing_entries() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let maya = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let sam = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "sam".to_string(),
    };
    storage
        .save_accounts(&[
            test_saved_account(
                CONNECTION_ID,
                "maya",
                "freshrss-greader",
                "greader",
                "https://reader.example",
            ),
            test_saved_account(
                CONNECTION_ID,
                "sam",
                "freshrss-greader",
                "greader",
                "https://reader.example",
            ),
        ])
        .expect("saved accounts");
    for account in [&maya, &sam] {
        storage
            .save_pending_secret_cleanup(&PendingSecretCleanup {
                account: account.clone(),
                backend_kind: "greader".to_string(),
            })
            .expect("pending cleanup");
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials(&account.user_id));
        let session = test_session(CONNECTION_ID, &account.user_id);
        fake.sessions.insert(session.session_ref.0.clone(), session);
    }
    state.lock().expect("fake state").failures.forget_account = true;
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));

    coordinator.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanups")
            .len(),
        2
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&maya));
        assert!(fake.credentials.contains_key(&sam));
        assert!(fake.sessions.contains_key("session-maya"));
        assert!(fake.sessions.contains_key("session-sam"));
    }

    state.lock().expect("fake state").failures.forget_account = false;
    coordinator.retry_pending_secret_cleanups().await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("cleared pending cleanups")
            .len(),
        0
    );
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&maya));
    assert!(!fake.credentials.contains_key(&sam));
    assert!(fake.sessions.contains_key("session-maya"));
    assert!(fake.sessions.contains_key("session-sam"));
}

#[tokio::test]
async fn sign_in_preserves_pending_cleanup_without_persistent_storage() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    storage
        .save_pending_secret_cleanup(&PendingSecretCleanup {
            account: account.clone(),
            backend_kind: "greader".to_string(),
        })
        .expect("pending cleanup");
    state.lock().expect("fake state").persistent_secret_storage = false;

    let _ = sign_in(&mut coordinator, "maya").await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup preserved")
            .len(),
        1
    );

    state.lock().expect("fake state").persistent_secret_storage = true;
    let _ = sign_in(&mut coordinator, "maya").await;
    assert_eq!(
        storage
            .load_pending_secret_cleanups()
            .expect("pending cleanup resolved")
            .len(),
        0
    );
}
