use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{AccountRef, ConnectionId, SavedAccount, UserIdentity};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn temporary_directory() -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    std::env::temp_dir().join(format!(
        "otium-storage-test-{}-{nanos}-{sequence}",
        std::process::id()
    ))
}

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
