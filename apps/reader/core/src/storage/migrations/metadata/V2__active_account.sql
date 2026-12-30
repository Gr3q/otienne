CREATE TABLE active_account (
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    PRIMARY KEY (connection_id, user_id)
) STRICT;
