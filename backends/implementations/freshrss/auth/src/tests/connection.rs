use super::*;

#[tokio::test]
async fn client_auth_protocol_mismatch_is_unsupported() {
    let model = FakeFreshRss::start("form", false).await;
    model.set_protocol(2);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("protocol mismatch");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);
}

#[tokio::test]
async fn form_connection_uses_freshrss_browser_redirect() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    assert_eq!(provider.backend_kind(), BACKEND_KIND);
    assert_eq!(
        connection.id.0,
        format!("{BACKEND_KIND}:{}", model.base_url)
    );
    assert_eq!(connection.display_address, model.base_url);
    assert_eq!(connection.auth_options.len(), 1);
    let option = &connection.auth_options[0];
    assert_eq!(option.kind, AuthOptionKind::Redirect);
    assert_eq!(option.id.0, WEB_OPTION_ID);

    let AuthStep::RedirectRequired {
        attempt_id,
        handoff,
    } = provider
        .begin_auth(&connection.id, &option.id)
        .await
        .expect("begin form redirect")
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
    let callback = format!("{REDIRECT_URI}?code=web-code&state={state}");
    let AuthStep::Completed { session } = provider
        .submit_redirect_result(&attempt_id, RedirectResult::Callback { url: callback })
        .await
        .expect("callback")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "alice");
}

#[tokio::test]
async fn none_auth_completes_without_input() {
    let model = FakeFreshRss::start("none", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe none");
    assert_eq!(connection.auth_options[0].kind, AuthOptionKind::None);
    let AuthStep::Completed { session } = provider
        .begin_auth(&connection.id, &connection.auth_options[0].id)
        .await
        .expect("begin none")
    else {
        panic!("expected completed");
    };
    assert_eq!(session.identity.user_id, "admin");
    assert!(provider.validate_session(&session).await.is_ok());
}

#[tokio::test]
async fn connection_validation_rejects_missing_urls_profiles_and_extensions() {
    let model = FakeFreshRss::start("unknown", false).await;
    let (mut provider, _) = provider();
    assert_eq!(
        provider
            .describe_connection(BackendConnectionDraft {
                profile: "other".to_string(),
                server_address: Some(model.base_url.clone()),
            })
            .await
            .expect_err("profile")
            .category,
        AuthErrorCategory::Unsupported
    );
    assert_eq!(
        provider
            .describe_connection(BackendConnectionDraft {
                profile: BACKEND_PROFILE.to_string(),
                server_address: None,
            })
            .await
            .expect_err("missing address")
            .category,
        AuthErrorCategory::Unreachable
    );
    assert_eq!(
        provider
            .describe_connection(draft(&model))
            .await
            .expect_err("unknown auth type")
            .category,
        AuthErrorCategory::Unsupported
    );
}

#[tokio::test]
async fn normalized_connection_address_accepts_freshrss_i_paths() {
    let model = FakeFreshRss::start("form", false).await;
    let (mut provider, _) = provider();
    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some(format!("{}/i", model.base_url)),
        })
        .await
        .expect("describe i path");
    assert_eq!(
        connection.id.0,
        format!("{BACKEND_KIND}:{}", model.base_url)
    );
    assert_eq!(connection.display_address, format!("{}/i", model.base_url));
}

#[tokio::test]
async fn disabled_freshrss_api_maps_to_unauthorized() {
    let model = FakeFreshRss::start("form", false).await;
    model.set_api_disabled(true);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("disabled api");
    assert_eq!(error.category, AuthErrorCategory::Unauthorized);
}

#[tokio::test]
async fn generic_service_unavailable_during_probe_maps_to_network_failure() {
    let model = FakeFreshRss::start("form", false).await;
    model.set_maintenance(true);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("maintenance");
    assert_eq!(error.category, AuthErrorCategory::NetworkFailure);
}

#[tokio::test]
async fn missing_calmcolumn_extension_maps_to_missing_service_extension() {
    let model = FakeFreshRss::start("none", false).await;
    model.set_calmcolumn_present(false);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("missing calmcolumn extension");
    assert_eq!(error.category, AuthErrorCategory::MissingServiceExtension);
}

#[tokio::test]
async fn missing_client_auth_extension_maps_to_missing_auth_extension() {
    let model = FakeFreshRss::start("none", false).await;
    model.set_client_auth_present(false);
    let (mut provider, _) = provider();
    let error = provider
        .describe_connection(draft(&model))
        .await
        .expect_err("missing client auth extension");
    assert_eq!(error.category, AuthErrorCategory::MissingAuthExtension);
}
