use super::*;

#[tokio::test]
async fn unknown_service_representation_is_rejected_before_the_backend_is_called() {
    let mut coordinator = coordinator();
    let error = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "unknown-service".to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect_err("unsupported service");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);
    assert_eq!(coordinator.snapshot().accounts.len(), 0);
}

#[tokio::test]
async fn sign_in_saves_account_and_sign_out_keeps_it_credential_less() {
    let mut coordinator = coordinator();
    let session = sign_in(&mut coordinator, "maya").await;
    assert_eq!(coordinator.snapshot().accounts.len(), 1);
    assert_eq!(coordinator.snapshot().active_session, Some(session.clone()));

    let outcome = coordinator.sign_out(&session).await.expect("sign out");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    let snapshot = coordinator.snapshot();
    assert!(snapshot.active_session.is_none());
    assert_eq!(snapshot.accounts.len(), 1);
    assert!(!snapshot.accounts[0].has_stored_access);
    assert_eq!(snapshot.accounts[0].identity.user_id, "maya");
    assert_eq!(snapshot.accounts[0].service_id, "freshrss-greader");
    assert_eq!(snapshot.accounts[0].backend_kind, "greader");
}

#[tokio::test]
async fn none_option_activates_the_session_when_auth_begins() {
    let state = Arc::new(Mutex::new(FakeState {
        begin_completed_user: Some("local".to_string()),
        ..FakeState::default()
    }));
    let provider = fake_provider_with_state("greader", CONNECTION_ID, state);
    let mut coordinator = AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
        .expect("coordinator");
    let connection = coordinator
        .describe_connection(draft())
        .await
        .expect("describe");
    let step = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin");
    assert!(matches!(step, AuthStep::Completed { .. }));
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(snapshot.accounts[0].identity.user_id, "local");
    assert!(snapshot.active_session.is_some());
}

#[tokio::test]
async fn cancel_is_idempotent_after_the_attempt_is_gone() {
    let mut coordinator = coordinator();
    let connection = coordinator
        .describe_connection(draft())
        .await
        .expect("describe");
    let AuthStep::CredentialsRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin")
    else {
        panic!("expected credentials");
    };
    assert!(matches!(
        coordinator.cancel_auth(&attempt_id).await,
        Ok(AuthStep::Cancelled { .. })
    ));
    assert!(matches!(
        coordinator.cancel_auth(&attempt_id).await,
        Ok(AuthStep::Cancelled { .. })
    ));
}

#[tokio::test]
async fn routes_accounts_and_sessions_to_the_provider_for_their_backend_kind() {
    let storage: Arc<dyn AppStorage> = Arc::new(MemoryAppStorage::new());
    let mut greader_saved = test_saved_account(
        CONNECTION_ID,
        "maya",
        "freshrss-greader",
        "greader",
        "https://reader.example",
    );
    greader_saved.has_stored_access = true;
    let mut local_saved = test_saved_account(
        "local:device",
        "local-user",
        "local",
        "local",
        "This device",
    );
    local_saved.has_stored_access = true;
    let greader_account = greader_saved.account.clone();
    let local_account = local_saved.account.clone();
    storage
        .save_accounts(&[greader_saved, local_saved])
        .expect("save accounts");

    let (greader_provider, greader_state) = fake_provider("greader", CONNECTION_ID);
    let (local_provider, local_state) = fake_provider("local", "local:device");
    let greader_session = test_session(CONNECTION_ID, "maya");
    let local_session = test_session("local:device", "local-user");
    {
        let mut state = greader_state.lock().expect("greader state");
        state
            .credentials
            .insert(greader_account.clone(), credentials("maya"));
        state
            .sessions
            .insert(greader_session.session_ref.0.clone(), greader_session);
        let mut state = local_state.lock().expect("local state");
        state
            .credentials
            .insert(local_account.clone(), BTreeMap::new());
        state
            .sessions
            .insert(local_session.session_ref.0.clone(), local_session.clone());
    }

    let mut coordinator =
        AuthCoordinator::new(vec![greader_provider, local_provider], storage).expect("coordinator");
    assert_eq!(
        coordinator
            .select_account(&local_account)
            .await
            .expect("select local"),
        AccountSelection::Active {
            session: local_session.clone(),
            validation: ValidationStatus::Validated,
        }
    );
    coordinator
        .sign_out(&local_session)
        .await
        .expect("sign out local");
    assert!(
        greader_state
            .lock()
            .expect("greader state")
            .credentials
            .contains_key(&greader_account)
    );
    assert!(
        !local_state
            .lock()
            .expect("local state")
            .credentials
            .contains_key(&local_account)
    );
}

#[tokio::test]
async fn preferences_require_an_active_session() {
    let mut coordinator = coordinator();
    let error = coordinator
        .load_preferences()
        .expect_err("signed out preferences");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);
    let error = coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect_err("signed out preference write");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);

    let session = sign_in(&mut coordinator, "maya").await;
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("active preference");
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("active preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(session.identity.user_id, "maya");
}
