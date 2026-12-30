CREATE TABLE local_sessions (
    user_id TEXT PRIMARY KEY,
    username TEXT NOT NULL,
    session_ref TEXT NOT NULL UNIQUE
) STRICT;
