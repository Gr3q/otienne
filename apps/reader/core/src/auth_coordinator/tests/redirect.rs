use super::*;

#[tokio::test]
async fn mismatched_redirect_callback_keeps_attempt_available_for_next_callback() {
    let state = Arc::new(Mutex::new(FakeState {
        redirect: true,
        ..FakeState::default()
    }));
    let provider = fake_provider_with_state("freshrss", "freshrss:https://reader.example", state);
    let mut coordinator = AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
        .expect("coordinator");
    let connection = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "freshrss-extension".to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect("describe");
    let AuthStep::RedirectRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        ..
    } = coordinator
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: "dev.calmcolumn.reader://auth/callback?code=code&state=wrong".to_string(),
            },
        )
        .await
        .expect("ignored callback")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);
    let AuthStep::Completed { session } = coordinator
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: "dev.calmcolumn.reader://auth/callback?code=code&state=expected".to_string(),
            },
        )
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "maya");
}

#[tokio::test]
async fn discard_pending_redirect_clears_provider_attempt_before_restore() {
    let state = Arc::new(Mutex::new(FakeState {
        redirect: true,
        ..FakeState::default()
    }));
    let provider = fake_provider_with_state("freshrss", "freshrss:https://reader.example", {
        Arc::clone(&state)
    });
    let mut coordinator = AuthCoordinator::new(vec![provider], Arc::new(MemoryAppStorage::new()))
        .expect("coordinator");
    let connection = coordinator
        .describe_connection(ConnectionDraft {
            service_id: "freshrss-extension".to_string(),
            server_address: Some("https://reader.example".to_string()),
        })
        .await
        .expect("describe");
    let AuthStep::RedirectRequired { attempt_id, .. } = coordinator
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };

    let restarted_provider = fake_provider_with_state(
        "freshrss",
        "freshrss:https://reader.example",
        Arc::clone(&state),
    );
    let mut restarted =
        AuthCoordinator::new(vec![restarted_provider], Arc::new(MemoryAppStorage::new()))
            .expect("restarted coordinator");
    restarted
        .discard_pending_redirect(&attempt_id, &connection)
        .await
        .expect("discard");
    assert!(state.lock().expect("fake state").redirect_attempt.is_none());
}
