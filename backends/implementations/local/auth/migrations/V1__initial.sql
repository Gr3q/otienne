CREATE TABLE local_users (
    user_id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE
) STRICT;

CREATE TABLE local_sessions (
    user_id TEXT PRIMARY KEY REFERENCES local_users(user_id) ON DELETE CASCADE,
    session_ref TEXT NOT NULL UNIQUE
) STRICT;
