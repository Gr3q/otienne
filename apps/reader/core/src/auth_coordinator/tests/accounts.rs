use super::*;

#[tokio::test]
async fn selecting_signed_out_account_requires_sign_in_and_stored_access_restores_after_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    coordinator.sign_out(&session).await.expect("sign out");

    assert_eq!(
        coordinator.select_account(&account).await.expect("select"),
        AccountSelection::SignInRequired
    );

    let restored = sign_in(&mut coordinator, "maya").await;
    drop(coordinator);
    let mut reopened = coordinator_with_shared_state(storage, state);
    assert_eq!(
        reopened.select_account(&account).await.expect("select"),
        AccountSelection::Active {
            session: restored,
            validation: ValidationStatus::Validated,
        }
    );
}

#[tokio::test]
async fn selecting_account_without_stored_access_clears_leftover_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    coordinator.sign_out(&session).await.expect("sign out");
    {
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials("maya"));
        fake.sessions.insert(session.session_ref.0.clone(), session);
    }

    assert_eq!(
        coordinator.select_account(&account).await.expect("select"),
        AccountSelection::SignInRequired
    );
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn active_account_without_stored_access_does_not_restore_leftover_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let account = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let mut saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    saved.has_stored_access = false;
    storage.save_accounts(&[saved]).expect("save accounts");
    storage
        .save_active_account(Some(&account))
        .expect("save active account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let leftover = test_session(CONNECTION_ID, "maya");
    {
        let mut fake = state.lock().expect("fake state");
        fake.credentials
            .insert(account.clone(), credentials("maya"));
        fake.sessions
            .insert(leftover.session_ref.0.clone(), leftover);
    }

    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    coordinator.restore_active_account().await;
    assert!(coordinator.snapshot().active_session.is_none());
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn accounts_and_stored_access_metadata_persist_across_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let mut first = coordinator_with(Arc::clone(&storage));
    let session = sign_in(&mut first, "maya").await;
    assert_eq!(storage.load_accounts().expect("stored accounts").len(), 1);

    let reopened = coordinator_with(Arc::clone(&storage));
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].account, account_ref(&session));
    assert!(snapshot.active_session.is_none());
    assert!(snapshot.accounts[0].has_stored_access);
}

#[tokio::test]
async fn forgetting_account_removes_it_and_does_not_touch_other_accounts() {
    let mut coordinator = coordinator();
    let maya = sign_in(&mut coordinator, "maya").await;
    let sam = sign_in(&mut coordinator, "sam").await;
    assert_eq!(coordinator.snapshot().accounts.len(), 2);
    coordinator
        .storage
        .set_preference(
            &account_ref(&maya),
            "show_read.feed",
            &serde_json::json!(true),
        )
        .expect("maya preference");
    coordinator
        .storage
        .set_preference(
            &account_ref(&sam),
            "show_read.feed",
            &serde_json::json!(true),
        )
        .expect("sam preference");

    coordinator
        .forget_account(&account_ref(&maya))
        .await
        .expect("forget");

    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].identity.user_id, "sam");
    assert_eq!(snapshot.active_session, Some(sam));
    assert!(
        coordinator
            .storage
            .load_preferences(&account_ref(&maya))
            .expect("maya preferences")
            .values
            .is_empty()
    );
    assert_eq!(
        coordinator
            .storage
            .load_preferences(&snapshot.accounts[0].account)
            .expect("sam preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn restores_persisted_active_account_locally_across_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    assert_eq!(
        storage.load_active_account().expect("saved active account"),
        Some(account.clone())
    );

    {
        let mut fake = state.lock().expect("fake state");
        fake.validate_error = Some(AuthErrorCategory::AccountUnavailable);
    }
    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert!(reopened.snapshot().active_session.is_none());
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.active_session, Some(session.clone()));
    assert!(
        snapshot
            .accounts
            .iter()
            .any(|saved| saved.account == account && saved.has_stored_access)
    );

    let error = reopened
        .validate_session(&session)
        .await
        .expect_err("network failure");
    assert_eq!(error.category, AuthErrorCategory::AccountUnavailable);
    assert_eq!(reopened.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn inactive_saved_account_keeps_stored_access_after_restart() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut first, "maya").await;
    let sam = sign_in(&mut first, "sam").await;
    assert_eq!(first.snapshot().accounts.len(), 2);
    assert!(
        first
            .snapshot()
            .accounts
            .iter()
            .all(|saved| saved.has_stored_access)
    );

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert!(
        reopened
            .snapshot()
            .accounts
            .iter()
            .all(|saved| saved.has_stored_access)
    );
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.active_session, Some(sam.clone()));
    let maya_saved = snapshot
        .accounts
        .iter()
        .find(|saved| saved.account == account_ref(&maya))
        .expect("inactive account");
    assert!(maya_saved.has_stored_access);
}

#[tokio::test]
async fn switching_accounts_persists_active_selection() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let maya = sign_in(&mut coordinator, "maya").await;
    let sam = sign_in(&mut coordinator, "sam").await;
    assert_eq!(
        storage.load_active_account().expect("sam active"),
        Some(account_ref(&sam))
    );

    assert_eq!(
        coordinator
            .select_account(&account_ref(&maya))
            .await
            .expect("select maya"),
        AccountSelection::Active {
            session: maya.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    assert_eq!(
        storage.load_active_account().expect("maya active"),
        Some(account_ref(&maya))
    );
}

#[tokio::test]
async fn selecting_account_offline_activates_locally_and_persists_selection() {
    for category in [
        AuthErrorCategory::Unreachable,
        AuthErrorCategory::NetworkFailure,
        AuthErrorCategory::AccountUnavailable,
        AuthErrorCategory::Internal,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let maya = sign_in(&mut first, "maya").await;
        let sam = sign_in(&mut first, "sam").await;
        drop(first);
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        state.lock().expect("fake state").validate_error = Some(category);

        assert_eq!(
            coordinator
                .select_account(&account_ref(&maya))
                .await
                .expect("select maya offline"),
            AccountSelection::Active {
                session: maya.clone(),
                validation: ValidationStatus::Deferred,
            }
        );
        assert_eq!(coordinator.snapshot().active_session, Some(maya.clone()));
        assert_eq!(
            storage.load_active_account().expect("maya active"),
            Some(account_ref(&maya))
        );
        assert!(
            coordinator
                .snapshot()
                .accounts
                .iter()
                .all(|saved| saved.has_stored_access)
        );
        {
            let fake = state.lock().expect("fake state");
            assert!(fake.credentials.contains_key(&account_ref(&maya)));
            assert!(fake.credentials.contains_key(&account_ref(&sam)));
            assert!(fake.sessions.contains_key(&maya.session_ref.0));
            assert!(fake.sessions.contains_key(&sam.session_ref.0));
        }

        assert_eq!(
            coordinator
                .select_account(&account_ref(&sam))
                .await
                .expect("select sam offline"),
            AccountSelection::Active {
                session: sam.clone(),
                validation: ValidationStatus::Deferred,
            }
        );
        assert_eq!(coordinator.snapshot().active_session, Some(sam.clone()));
        assert_eq!(
            storage.load_active_account().expect("sam active"),
            Some(account_ref(&sam))
        );

        state.lock().expect("fake state").validate_error = None;
        assert_eq!(
            coordinator
                .validate_session(&sam)
                .await
                .expect("online validation"),
            sam
        );
    }
}

#[tokio::test]
async fn selecting_account_rejects_mismatched_offline_restored_session() {
    let storage = Arc::new(MemoryAppStorage::new());
    let account = AccountRef {
        connection_id: ConnectionId(CONNECTION_ID.to_string()),
        user_id: "maya".to_string(),
    };
    let mut saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    saved.has_stored_access = true;
    storage.save_accounts(&[saved]).expect("save account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut mismatched = test_session(CONNECTION_ID, "maya");
    mismatched.identity.user_id = "sam".to_string();
    state
        .lock()
        .expect("fake state")
        .sessions
        .insert(mismatched.session_ref.0.clone(), mismatched);
    state.lock().expect("fake state").validate_error = Some(AuthErrorCategory::Unreachable);

    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    assert_eq!(
        coordinator
            .select_account(&account)
            .await
            .expect("select mismatched account"),
        AccountSelection::SignInRequired
    );
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(storage.load_active_account().expect("active account"), None);
    assert!(!coordinator.snapshot().accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
}

#[tokio::test]
async fn validating_session_with_auth_rejection_clears_active_and_stored_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;
    let account = account_ref(&session);
    state.lock().expect("fake state").validate_error = Some(AuthErrorCategory::SessionExpired);

    let error = coordinator
        .validate_session(&session)
        .await
        .expect_err("rejected session");
    assert_eq!(error.category, AuthErrorCategory::SessionExpired);
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(storage.load_active_account().expect("cleared active"), None);
    assert!(!snapshot.accounts[0].has_stored_access);
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert!(!fake.sessions.contains_key(&session.session_ref.0));
}

#[tokio::test]
async fn selecting_account_with_rejected_validation_requires_sign_in_and_clears_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        let mut coordinator =
            coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        state.lock().expect("fake state").validate_error = Some(category);

        assert_eq!(
            coordinator
                .select_account(&account)
                .await
                .expect("select rejected"),
            AccountSelection::SignInRequired
        );
        let snapshot = coordinator.snapshot();
        assert!(snapshot.active_session.is_none());
        assert_eq!(storage.load_active_account().expect("cleared active"), None);
        let saved = snapshot
            .accounts
            .iter()
            .find(|saved| saved.account == account)
            .expect("saved account");
        assert!(!saved.has_stored_access);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert!(!fake.sessions.contains_key(&session.session_ref.0));
    }
}

#[tokio::test]
async fn sign_out_and_remove_clear_persisted_active_account() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut coordinator, "maya").await;

    coordinator.sign_out(&session).await.expect("sign out");
    assert_eq!(storage.load_active_account().expect("cleared"), None);
    assert!(coordinator.snapshot().active_session.is_none());

    let session = sign_in(&mut coordinator, "maya").await;
    coordinator
        .forget_account(&account_ref(&session))
        .await
        .expect("forget");
    assert_eq!(storage.load_active_account().expect("cleared"), None);
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(coordinator.snapshot().accounts.len(), 0);
}

#[tokio::test]
async fn missing_stored_session_requires_sign_in_and_clears_provider_access() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    drop(first);
    state.lock().expect("fake state").sessions.clear();

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    let fake = state.lock().expect("fake state");
    assert!(!fake.credentials.contains_key(&account));
    assert_eq!(fake.sessions.len(), 0);
}

#[tokio::test]
async fn temporary_secret_store_error_on_launch_preserves_stored_access_and_secrets() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    drop(first);
    state.lock().expect("fake state").restore_error = Some(AuthErrorCategory::Internal);

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    reopened.restore_active_account().await;
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(snapshot.accounts[0].has_stored_access);
    assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    assert_eq!(
        storage.load_active_account().expect("active account"),
        Some(account.clone())
    );
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(fake.sessions.contains_key(&session.session_ref.0));
    }

    state.lock().expect("fake state").restore_error = None;
    reopened.restore_active_account().await;
    assert_eq!(reopened.snapshot().active_session, Some(session));
}

#[tokio::test]
async fn secret_store_error_during_selection_preserves_stored_access_and_secrets() {
    let storage = Arc::new(MemoryAppStorage::new());
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let session = sign_in(&mut first, "maya").await;
    let account = account_ref(&session);
    drop(first);
    state.lock().expect("fake state").restore_error = Some(AuthErrorCategory::Internal);

    let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    let error = reopened
        .select_account(&account)
        .await
        .expect_err("secret store error");
    assert_eq!(error.category, AuthErrorCategory::Internal);
    let snapshot = reopened.snapshot();
    assert!(snapshot.active_session.is_none());
    assert!(snapshot.accounts[0].has_stored_access);
    assert!(storage.load_accounts().expect("stored accounts")[0].has_stored_access);
    {
        let fake = state.lock().expect("fake state");
        assert!(fake.credentials.contains_key(&account));
        assert!(fake.sessions.contains_key(&session.session_ref.0));
    }

    state.lock().expect("fake state").restore_error = None;
    assert_eq!(
        reopened
            .select_account(&account)
            .await
            .expect("select retry"),
        AccountSelection::Active {
            session: session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
}

#[tokio::test]
async fn corrupt_stored_access_on_launch_requires_sign_in_and_clears_provider_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        state.lock().expect("fake state").restore_error = Some(category);

        let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        reopened.restore_active_account().await;
        let snapshot = reopened.snapshot();
        assert!(snapshot.active_session.is_none());
        assert!(!snapshot.accounts[0].has_stored_access);
        assert!(!storage.load_accounts().expect("stored accounts")[0].has_stored_access);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
}

#[tokio::test]
async fn corrupt_stored_access_during_selection_requires_sign_in_and_clears_provider_access() {
    for category in [
        AuthErrorCategory::SessionExpired,
        AuthErrorCategory::InvalidCredentials,
    ] {
        let storage = Arc::new(MemoryAppStorage::new());
        let state = Arc::new(Mutex::new(FakeState::default()));
        let mut first = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        let session = sign_in(&mut first, "maya").await;
        let account = account_ref(&session);
        drop(first);
        state.lock().expect("fake state").restore_error = Some(category);

        let mut reopened = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
        assert_eq!(
            reopened
                .select_account(&account)
                .await
                .expect("select corrupt"),
            AccountSelection::SignInRequired
        );
        assert!(reopened.snapshot().active_session.is_none());
        assert!(
            !reopened
                .snapshot()
                .accounts
                .iter()
                .find(|saved| saved.account == account)
                .expect("saved account")
                .has_stored_access
        );
        assert_eq!(storage.load_active_account().expect("active"), None);
        let fake = state.lock().expect("fake state");
        assert!(!fake.credentials.contains_key(&account));
        assert_eq!(fake.sessions.len(), 0);
    }
}

#[tokio::test]
async fn stale_persisted_active_account_is_ignored() {
    let storage = Arc::new(MemoryAppStorage::new());
    storage
        .save_active_account(Some(&AccountRef {
            connection_id: ConnectionId(CONNECTION_ID.to_string()),
            user_id: "missing".to_string(),
        }))
        .expect("stale active account");
    let state = Arc::new(Mutex::new(FakeState::default()));
    let mut coordinator = coordinator_with_shared_state(Arc::clone(&storage), Arc::clone(&state));
    coordinator.restore_active_account().await;
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(storage.load_active_account().expect("cleared"), None);
}
