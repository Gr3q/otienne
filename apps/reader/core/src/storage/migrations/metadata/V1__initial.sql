CREATE TABLE accounts (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    local_id TEXT NOT NULL UNIQUE,
    service_id TEXT NOT NULL,
    backend_kind TEXT NOT NULL,
    display_address TEXT NOT NULL,
    identity_json TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    has_stored_access INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (connection_id, user_id)
) STRICT;

CREATE TABLE active_account (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    PRIMARY KEY (connection_id, user_id)
) STRICT;

CREATE TABLE pending_secret_cleanup (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    backend_kind TEXT NOT NULL,
    PRIMARY KEY (connection_id, user_id)
) STRICT;
