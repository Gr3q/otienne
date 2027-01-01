use super::*;

#[tokio::test]
async fn coordinator_switches_local_users_and_isolates_preferences() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let mut coordinator = coordinator_at(root);

    let alice = connect(&mut coordinator, "alice").await;
    assert_eq!(alice.identity.username.as_deref(), Some("alice"));
    assert_ne!(alice.identity.user_id, "alice");
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("alice preference");

    let bob = connect(&mut coordinator, "bob").await;
    assert_eq!(bob.identity.username.as_deref(), Some("bob"));
    assert_ne!(bob.identity.user_id, alice.identity.user_id);
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("bob preferences")
            .values
            .len(),
        0
    );
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(false))
        .expect("bob preference");
    assert_eq!(coordinator.snapshot().accounts.len(), 2);

    let selection = coordinator
        .select_account(&account_ref(&alice))
        .await
        .expect("select alice");
    let AccountSelection::Active {
        session: selected,
        validation,
    } = selection
    else {
        panic!("expected active alice");
    };
    assert_eq!(selected.identity.username.as_deref(), Some("alice"));
    assert_eq!(selected.identity.user_id, alice.identity.user_id);
    assert_eq!(validation, ValidationStatus::Validated);
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("alice preferences")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn coordinator_sign_out_keeps_local_data_and_restart_restores_active_local_user() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let mut coordinator = coordinator_at(root);

    let alice = connect(&mut coordinator, "alice").await;
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(true))
        .expect("alice preference");

    let outcome = coordinator.sign_out(&alice).await.expect("sign out alice");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(coordinator.snapshot().active_session.is_none());
    assert_eq!(
        coordinator
            .select_account(&account_ref(&alice))
            .await
            .expect("select signed-out alice"),
        AccountSelection::SignInRequired
    );

    let alice_again = connect(&mut coordinator, "alice").await;
    assert_eq!(account_ref(&alice_again), account_ref(&alice));
    assert_eq!(
        coordinator
            .load_preferences()
            .expect("alice preferences restored")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );

    drop(coordinator);
    let mut restarted = coordinator_at(root);
    restarted.restore_active_account().await;
    let snapshot = restarted.snapshot();
    assert_eq!(
        snapshot
            .active_session
            .as_ref()
            .and_then(|session| session.identity.username.as_deref()),
        Some("alice")
    );
    assert_eq!(
        restarted
            .load_preferences()
            .expect("alice preferences after restart")
            .values
            .get("show_read.feed"),
        Some(&serde_json::json!(true))
    );
}

#[tokio::test]
async fn coordinator_removing_local_account_clears_its_data_and_session() {
    let directory = tempdir().expect("temporary directory");
    let root = directory.path();
    let storage = storage_at(root);
    let mut coordinator = coordinator_at(root);

    let _alice = connect(&mut coordinator, "alice").await;
    let bob = connect(&mut coordinator, "bob").await;
    let bob_account = account_ref(&bob);
    coordinator
        .set_preference("show_read.feed", &serde_json::json!(false))
        .expect("bob preference");
    assert_eq!(coordinator.snapshot().accounts.len(), 2);

    coordinator
        .forget_account(&bob_account)
        .await
        .expect("remove bob");
    let snapshot = coordinator.snapshot();
    assert_eq!(snapshot.accounts.len(), 1);
    assert_eq!(
        snapshot.accounts[0].identity.username.as_deref(),
        Some("alice")
    );
    assert_eq!(
        storage
            .load_preferences(&bob_account)
            .expect("bob data removed")
            .values
            .len(),
        0
    );

    let mut provider = provider_at(root);
    assert!(
        provider
            .restore_session(&bob_account)
            .await
            .expect("restore removed local account")
            .is_none()
    );

    let recreated = connect(&mut coordinator, "bob").await;
    assert_eq!(recreated.identity.username.as_deref(), Some("bob"));
    assert_ne!(recreated.identity.user_id, bob_account.user_id);
}
