CREATE TABLE accounts (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    local_id TEXT NOT NULL UNIQUE,
    service_id TEXT NOT NULL,
    backend_kind TEXT NOT NULL,
    display_address TEXT NOT NULL,
    identity_json TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (connection_id, user_id)
) STRICT;
