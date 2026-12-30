use crate::{AccountRef, ConnectionId, SavedAccount, UserIdentity};

pub(crate) fn account(user_id: &str) -> AccountRef {
    AccountRef {
        connection_id: ConnectionId("greader:https://reader.example".to_string()),
        user_id: user_id.to_string(),
    }
}

pub(crate) fn saved_account(user_id: &str) -> SavedAccount {
    SavedAccount {
        account: account(user_id),
        service_id: "freshrss-greader".to_string(),
        backend_kind: "greader".to_string(),
        display_address: "https://reader.example".to_string(),
        identity: UserIdentity {
            user_id: user_id.to_string(),
            display_name: Some(user_id.to_string()),
            username: Some(user_id.to_string()),
            avatar: None,
        },
        has_stored_access: false,
    }
}
