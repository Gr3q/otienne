use super::*;
use serde_json::json;

fn sample_identity() -> UserIdentity {
    UserIdentity {
        user_id: "maya".to_string(),
        display_name: Some("Maya".to_string()),
        username: Some("maya".to_string()),
        avatar: None,
    }
}

fn sample_session() -> Session {
    Session {
        session_ref: SessionRef("session-1".to_string()),
        connection_id: ConnectionId("connection-1".to_string()),
        identity: sample_identity(),
    }
}

#[test]
fn auth_wire_types_serialize_camel_case() {
    let connection = Connection {
        id: ConnectionId("connection-1".to_string()),
        service_id: "freshrss-greader".to_string(),
        backend_kind: "greader".to_string(),
        display_address: "https://reader.example".to_string(),
        auth_options: vec![AuthOption {
            id: OptionId("credentials".to_string()),
            kind: AuthOptionKind::Credentials,
            label: "Sign in".to_string(),
            help: None,
            credential_fields: vec![CredentialField {
                id: "api_password".to_string(),
                label: "API password".to_string(),
                help: None,
                secret: true,
            }],
        }],
    };
    assert_eq!(
        serde_json::to_value(&connection).expect("connection json"),
        json!({
            "id": "connection-1",
            "serviceId": "freshrss-greader",
            "backendKind": "greader",
            "displayAddress": "https://reader.example",
            "authOptions": [{
                "id": "credentials",
                "kind": "credentials",
                "label": "Sign in",
                "help": null,
                "credentialFields": [{
                    "id": "api_password",
                    "label": "API password",
                    "help": null,
                    "secret": true
                }]
            }]
        })
    );

    let session = sample_session();
    let snapshot = AuthSnapshot {
        accounts: vec![SavedAccount {
            account: AccountRef {
                connection_id: session.connection_id.clone(),
                user_id: "maya".to_string(),
            },
            service_id: "freshrss-greader".to_string(),
            backend_kind: "greader".to_string(),
            display_address: "https://reader.example".to_string(),
            identity: session.identity.clone(),
            has_stored_access: true,
        }],
        active_session: Some(session),
    };
    assert_eq!(
        serde_json::to_value(&snapshot).expect("snapshot json"),
        json!({
            "accounts": [{
                "account": {
                    "connectionId": "connection-1",
                    "userId": "maya"
                },
                "serviceId": "freshrss-greader",
                "backendKind": "greader",
                "displayAddress": "https://reader.example",
                "identity": {
                    "userId": "maya",
                    "displayName": "Maya",
                    "username": "maya",
                    "avatar": null
                },
                "hasStoredAccess": true
            }],
            "activeSession": {
                "sessionRef": "session-1",
                "connectionId": "connection-1",
                "identity": {
                    "userId": "maya",
                    "displayName": "Maya",
                    "username": "maya",
                    "avatar": null
                }
            }
        })
    );
}

#[test]
fn auth_wire_enums_and_steps_serialize_camel_case() {
    assert_eq!(
        serde_json::to_value(AuthStep::CredentialsRequired {
            attempt_id: AttemptId("attempt-1".to_string()),
            fields: Vec::new(),
        })
        .expect("step json"),
        json!({
            "step": "credentialsRequired",
            "attemptId": "attempt-1",
            "fields": []
        })
    );
    assert_eq!(
        serde_json::to_value(AccountSelection::SignInRequired).expect("selection json"),
        json!({ "result": "signInRequired" })
    );
    assert_eq!(
        serde_json::to_value(AccountSelection::Active {
            session: sample_session(),
            validation: ValidationStatus::Deferred,
        })
        .expect("active selection json"),
        json!({
            "result": "active",
            "session": {
                "sessionRef": "session-1",
                "connectionId": "connection-1",
                "identity": {
                    "userId": "maya",
                    "displayName": "Maya",
                    "username": "maya",
                    "avatar": null
                }
            },
            "validation": "deferred"
        })
    );
    assert_eq!(
        serde_json::to_value(RemoteSignOut::NotSupported).expect("sign out json"),
        json!({ "status": "notSupported" })
    );
    assert_eq!(
        serde_json::to_value(RemoteSignOut::Failed {
            category: AuthErrorCategory::NetworkFailure,
        })
        .expect("sign out error json"),
        json!({
            "status": "failed",
            "category": "networkFailure"
        })
    );
    assert_eq!(
        serde_json::to_value(AuthError::new(AuthErrorCategory::InvalidCredentials))
            .expect("auth error json"),
        json!({ "category": "invalidCredentials" })
    );
}

#[test]
fn legacy_snake_case_account_and_identity_deserialize() {
    let identity: UserIdentity = serde_json::from_value(json!({
        "user_id": "maya",
        "display_name": "Maya",
        "username": null,
        "avatar": null
    }))
    .expect("legacy identity");
    assert_eq!(identity.user_id, "maya");
    assert_eq!(identity.display_name.as_deref(), Some("Maya"));

    let account: AccountRef = serde_json::from_value(json!({
        "connection_id": "connection-1",
        "user_id": "maya"
    }))
    .expect("legacy account");
    assert_eq!(account.connection_id.0, "connection-1");
    assert_eq!(account.user_id, "maya");

    let session: Session = serde_json::from_value(json!({
        "session_ref": "session-1",
        "connection_id": "connection-1",
        "identity": {
            "user_id": "maya",
            "display_name": "Maya",
            "username": "maya",
            "avatar": null
        }
    }))
    .expect("legacy session");
    assert_eq!(session.session_ref.0, "session-1");
    assert_eq!(session.identity.user_id, "maya");
}
