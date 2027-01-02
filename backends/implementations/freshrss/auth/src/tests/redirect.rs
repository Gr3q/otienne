use super::*;

#[tokio::test]
async fn oidc_redirects_directly_to_identity_provider_and_exchanges_code() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe oidc");
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, OIDC_OPTION_ID);
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin oidc")
    else {
        panic!("expected redirect required");
    };
    let handoff_url = Url::parse(&handoff.url).expect("handoff url");
    assert_eq!(handoff_url.path(), "/idp/authorize");
    let query: BTreeMap<String, String> = handoff_url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    assert_eq!(query.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(
        query.get("client_id").map(String::as_str),
        Some("calmcolumn-client")
    );
    assert_eq!(
        query.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    assert_eq!(
        query.get("scope").map(String::as_str),
        Some("openid profile")
    );
    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    let state = query.get("state").expect("state");
    let nonce = query.get("nonce").expect("nonce");
    let challenge = query.get("code_challenge").expect("challenge");
    let callback = format!("{REDIRECT_URI}?code=oidc-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    let exchange = model.last_oidc_exchange();
    assert_eq!(
        exchange.get("grant_type").map(String::as_str),
        Some(GRANT_OIDC)
    );
    assert_eq!(
        exchange.get("client_id").map(String::as_str),
        Some(CLIENT_ID)
    );
    assert_eq!(
        exchange.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    assert_eq!(
        exchange.get("nonce").map(String::as_str),
        Some(nonce.as_str())
    );
    let verifier = exchange.get("code_verifier").expect("verifier");
    assert_eq!(&code_challenge(verifier), challenge);
}

#[tokio::test]
async fn web_redirect_uses_freshrss_authorize_and_exchanges_code() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe web redirect");
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, WEB_OPTION_ID);
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin web redirect")
    else {
        panic!("expected redirect required");
    };
    let handoff_url = Url::parse(&handoff.url).expect("handoff url");
    assert_eq!(handoff_url.path(), "/i/");
    let query: BTreeMap<String, String> = handoff_url
        .query_pairs()
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    assert_eq!(query.get("c").map(String::as_str), Some("ClientAuth"));
    assert_eq!(query.get("a").map(String::as_str), Some("authorize"));
    assert_eq!(query.get("response_type").map(String::as_str), Some("code"));
    assert_eq!(query.get("client_id").map(String::as_str), Some(CLIENT_ID));
    assert_eq!(
        query.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    let state = query.get("state").expect("state");
    let challenge = query.get("code_challenge").expect("challenge");
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    let exchange = model.last_code_exchange();
    assert_eq!(
        exchange.get("grant_type").map(String::as_str),
        Some(GRANT_AUTHORIZATION_CODE)
    );
    assert_eq!(
        exchange.get("client_id").map(String::as_str),
        Some(CLIENT_ID)
    );
    assert_eq!(
        exchange.get("redirect_uri").map(String::as_str),
        Some(REDIRECT_URI)
    );
    let verifier = exchange.get("code_verifier").expect("verifier");
    assert_eq!(&code_challenge(verifier), challenge);
}

#[tokio::test]
async fn redirect_rejects_wrong_state_and_maps_denied_and_cancelled() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        ..
    } = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=oidc-code&state=wrong"),
            },
        )
        .await
        .expect("wrong state ignored")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let AuthStep::Cancelled { .. } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Cancelled)
        .await
        .expect("cancel")
    else {
        panic!("expected cancelled");
    };

    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Failed {
                category: AuthErrorCategory::Unreachable,
            },
        )
        .await
        .expect_err("failed handoff");
    assert_eq!(error.category, AuthErrorCategory::Unreachable);
}

#[tokio::test]
async fn expired_in_memory_redirect_attempt_is_rejected() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let callback = format!("{REDIRECT_URI}?code=oidc-code&state={state}");
    provider
        .attempts
        .get_mut(&attempt_id)
        .expect("attempt")
        .created = now_nanos().saturating_sub(PENDING_REDIRECT_TTL_NANOS + 1);
    let error = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect_err("expired attempt");
    assert_eq!(error.category, AuthErrorCategory::MfaTimeout);
    assert!(!provider.attempts.contains_key(&attempt_id));
}

#[tokio::test]
async fn new_redirect_replaces_previous_in_memory_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id: first_attempt,
        handoff: first_handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("first begin")
    else {
        panic!("expected redirect");
    };
    let first_state = Url::parse(&first_handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let AuthStep::RedirectRequired {
        attempt_id: second_attempt,
        handoff: second_handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("second begin")
    else {
        panic!("expected redirect");
    };
    let second_state = Url::parse(&second_handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let stale_callback = format!("{REDIRECT_URI}?code=web-code&state={first_state}");
    let error = provider
        .submit_redirect_result(
            &first_attempt,
            RedirectResult::Callback {
                url: stale_callback,
            },
        )
        .await
        .expect_err("replaced attempt");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
    let valid_callback = format!("{REDIRECT_URI}?code=web-code&state={second_state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(
            &second_attempt,
            RedirectResult::Callback {
                url: valid_callback,
            },
        )
        .await
        .expect("second callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
}

#[tokio::test]
async fn redirect_attempt_resumes_after_provider_restart() {
    let model = FakeFreshRss::start("http_auth", true).await;
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let callback = format!("{REDIRECT_URI}?code=oidc-code&state={state}");

    let mut restarted = provider_with_secrets(secrets);
    let restored = restarted
        .restore_redirect_attempt(&attempt_id)
        .await
        .expect("restore")
        .expect("restored attempt");
    assert!(matches!(
        restored,
        AuthStep::RedirectRequired { attempt_id: ref id, .. } if *id == attempt_id
    ));
    let AuthStep::Completed { session } = restarted
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("submit callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
    assert!(
        restarted
            .restore_redirect_attempt(&attempt_id)
            .await
            .expect("restore after completion")
            .is_none()
    );
}

#[tokio::test]
async fn cancel_clears_pending_redirect_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let secrets: Arc<dyn SecretStore> = Arc::new(SessionSecretStore::new());
    let mut provider = provider_with_secrets(Arc::clone(&secrets));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    provider.cancel_auth(&attempt_id).await.expect("cancel");
    let mut restarted = provider_with_secrets(secrets);
    assert!(
        restarted
            .restore_redirect_attempt(&attempt_id)
            .await
            .expect("restore after cancel")
            .is_none()
    );
}

#[tokio::test]
async fn callback_errors_and_mismatched_states_keep_pending_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let handoff_url = handoff.url.clone();
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    for callback in [
        format!("{REDIRECT_URI}?error=access_denied&state=wrong"),
        format!("{REDIRECT_URI}?error=access_denied"),
        format!("{REDIRECT_URI}?code=web-code&state=wrong"),
    ] {
        let AuthStep::RedirectRequired {
            attempt_id: pending,
            handoff,
        } = provider
            .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
            .await
            .expect("ignored callback")
        else {
            panic!("expected pending redirect");
        };
        assert_eq!(pending, attempt_id);
        assert_eq!(handoff.url, handoff_url);
    }
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");

    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?error=access_denied&state={state}"),
            },
        )
        .await
        .expect_err("matching error");
    assert_eq!(error.category, AuthErrorCategory::Denied);
    let error = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=web-code&state={state}"),
            },
        )
        .await
        .expect_err("consumed attempt");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
}

#[tokio::test]
async fn pending_redirect_cleanup_is_queued_and_retried() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let storage = Arc::new(FakeAppStorage::default());
    let storage_trait: Arc<dyn AppStorage> = storage.clone();
    let mut provider = provider_with_storage(secrets, storage_trait);
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let pending = pending_account();
    store.set_fail_deletes(true);
    let AuthStep::Cancelled { .. } = provider.cancel_auth(&attempt_id).await.expect("cancel")
    else {
        panic!("expected cancelled");
    };
    assert_eq!(
        storage.cleanups(),
        vec![PendingSecretCleanup {
            account: pending.clone(),
            backend_kind: BACKEND_KIND.to_string(),
        }]
    );
    assert!(
        store
            .inner
            .read(&pending, PENDING_REDIRECT_KEY)
            .expect("read pending")
            .is_some()
    );

    store.set_fail_deletes(false);
    let outcome = provider
        .remove_account(&pending)
        .await
        .expect("retry cleanup");
    assert_eq!(outcome.remote, RemoteSignOut::NotSupported);
    assert!(
        store
            .inner
            .read(&pending, PENDING_REDIRECT_KEY)
            .expect("read pending")
            .is_none()
    );
    assert_eq!(storage.cleanups(), vec![]);
}

#[tokio::test]
async fn stale_callback_during_secret_read_failure_keeps_pending_attempt() {
    let model = FakeFreshRss::start("http_auth", false).await;
    let store = Arc::new(ToggleSecretStore::new());
    let secrets: Arc<dyn SecretStore> = store.clone();
    let mut provider = provider_with_storage(secrets, Arc::new(FakeAppStorage::default()));
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected redirect");
    };
    let handoff_url = handoff.url.clone();
    let state = Url::parse(&handoff.url)
        .expect("handoff url")
        .query_pairs()
        .find_map(|(key, value)| (key == "state").then(|| value.into_owned()))
        .expect("state");
    store.set_fail_reads(true);
    let AuthStep::RedirectRequired {
        attempt_id: pending,
        handoff,
    } = provider
        .submit_redirect_result(
            &attempt_id,
            RedirectResult::Callback {
                url: format!("{REDIRECT_URI}?code=web-code&state=wrong"),
            },
        )
        .await
        .expect("ignored stale callback")
    else {
        panic!("expected pending redirect");
    };
    assert_eq!(pending, attempt_id);
    assert_eq!(handoff.url, handoff_url);
    store.set_fail_reads(false);
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("valid callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
}
