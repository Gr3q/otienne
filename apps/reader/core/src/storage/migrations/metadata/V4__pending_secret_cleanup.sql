CREATE TABLE pending_secret_cleanup (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    backend_kind TEXT NOT NULL,
    PRIMARY KEY (connection_id, user_id)
) STRICT;
