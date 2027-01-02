CREATE TABLE preferences (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
) STRICT;

CREATE TABLE feed_snapshot (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    snapshot_json TEXT NOT NULL
) STRICT;

CREATE TABLE source_fetch_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    states_json TEXT NOT NULL
) STRICT;

CREATE TABLE adapter_state (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
) STRICT;
