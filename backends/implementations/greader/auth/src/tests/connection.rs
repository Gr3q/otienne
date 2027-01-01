use super::*;

#[tokio::test]
async fn unsupported_backend_profile_is_rejected() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let error = provider
        .describe_connection(BackendConnectionDraft {
            profile: "other".to_string(),
            server_address: Some(model.base_url.clone()),
        })
        .await
        .expect_err("unsupported profile");
    assert_eq!(error.category, AuthErrorCategory::Unsupported);
}

#[tokio::test]
async fn stale_option_is_reported() {
    let model = FakeGreader::start().await;
    let mut provider = provider();
    let connection = provider
        .describe_connection(draft(&model))
        .await
        .expect("describe");
    let stale = OptionId("missing".to_string());
    let error = provider
        .begin_auth(&connection.id, &stale)
        .await
        .expect_err("stale");
    assert_eq!(error.category, AuthErrorCategory::AuthOptionsChanged);
}

#[test]
fn server_addresses_map_to_the_greader_api_endpoint() {
    assert_eq!(
        address_candidates("https://reader.example/").expect("root"),
        vec![candidate(
            "https://reader.example",
            "https://reader.example/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("https://reader.example/i/").expect("FreshRSS web address"),
        vec![candidate(
            "https://reader.example/i",
            "https://reader.example/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("https://example.org/freshrss/i").expect("FreshRSS subdirectory"),
        vec![candidate(
            "https://example.org/freshrss/i",
            "https://example.org/freshrss/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("https://reader.example/api/greader.php").expect("explicit endpoint"),
        vec![candidate(
            "https://reader.example/api/greader.php",
            "https://reader.example/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("http://reader.example/i").expect("explicit HTTP"),
        vec![candidate(
            "http://reader.example/i",
            "http://reader.example/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("reader.example/freshrss/i").expect("scheme optional"),
        vec![candidate(
            "https://reader.example/freshrss/i",
            "https://reader.example/freshrss/api/greader.php"
        )]
    );
    assert_eq!(
        address_candidates("reader.example/reader?x=1")
            .expect_err("query rejected")
            .category,
        AuthErrorCategory::Unreachable
    );
    assert_eq!(
        address_candidates("ftp://reader.example")
            .expect_err("unsupported scheme")
            .category,
        AuthErrorCategory::Unreachable
    );
}

#[tokio::test]
async fn schemeless_address_requires_explicit_http() {
    let model = FakeGreader::start().await;
    let address = model
        .base_url
        .strip_prefix("http://")
        .expect("HTTP fake base");
    let mut provider = provider();
    let error = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some(address.to_string()),
        })
        .await
        .expect_err("scheme-less address uses HTTPS");
    assert_eq!(error.category, AuthErrorCategory::Unreachable);

    let connection = provider
        .describe_connection(BackendConnectionDraft {
            profile: BACKEND_PROFILE.to_string(),
            server_address: Some(model.base_url.clone()),
        })
        .await
        .expect("explicit HTTP");
    assert_eq!(connection.display_address, model.base_url);
    assert_eq!(
        connection.id.0,
        format!("{BACKEND_KIND}:{}/api/greader.php", model.base_url)
    );

    let option_id = connection.auth_options[0].id.clone();
    let AuthStep::CredentialsRequired { attempt_id, .. } = provider
        .begin_auth(&connection.id, &option_id)
        .await
        .expect("begin")
    else {
        panic!("expected credentials required");
    };
    assert!(matches!(
        provider
            .submit_credentials(&attempt_id, &credential_values("alice", "secret"))
            .await,
        Ok(AuthStep::Completed { .. })
    ));
}
