-- RideCircle initial schema (SQLite, WAL).
-- Timestamps are ISO-8601 UTC strings, sortable and human-readable.

CREATE TABLE IF NOT EXISTS users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    email         TEXT NOT NULL UNIQUE COLLATE NOCASE,
    display_name  TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'rider' CHECK (role IN ('rider', 'admin')),
    bio           TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS sessions (
    token      TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    expires_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id);

CREATE TABLE IF NOT EXISTS rides (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    captain_id   INTEGER NOT NULL REFERENCES users(id),
    title        TEXT NOT NULL,
    description  TEXT NOT NULL DEFAULT '',
    distance_km  REAL NOT NULL DEFAULT 0,
    duration_min INTEGER NOT NULL DEFAULT 0,
    starts_at    TEXT NOT NULL,
    invite_code  TEXT NOT NULL UNIQUE,
    status       TEXT NOT NULL DEFAULT 'planning'
                 CHECK (status IN ('planning', 'scheduled', 'live', 'completed', 'cancelled')),
    is_public    INTEGER NOT NULL DEFAULT 1,
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX IF NOT EXISTS idx_rides_status_starts ON rides(status, starts_at);
CREATE INDEX IF NOT EXISTS idx_rides_captain ON rides(captain_id);

CREATE TABLE IF NOT EXISTS ride_members (
    ride_id   INTEGER NOT NULL REFERENCES rides(id) ON DELETE CASCADE,
    user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role      TEXT NOT NULL DEFAULT 'rider' CHECK (role IN ('captain', 'rider', 'sweep', 'pillion')),
    joined_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (ride_id, user_id)
);
CREATE INDEX IF NOT EXISTS idx_members_user ON ride_members(user_id);

CREATE TABLE IF NOT EXISTS ride_stops (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    ride_id INTEGER NOT NULL REFERENCES rides(id) ON DELETE CASCADE,
    seq     INTEGER NOT NULL,
    name    TEXT NOT NULL,
    lat     REAL NOT NULL,
    lng     REAL NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_stops_ride ON ride_stops(ride_id, seq);

CREATE TABLE IF NOT EXISTS chat_messages (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    ride_id    INTEGER NOT NULL REFERENCES rides(id) ON DELETE CASCADE,
    user_id    INTEGER NOT NULL REFERENCES users(id),
    body       TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX IF NOT EXISTS idx_chat_ride ON chat_messages(ride_id, id);

CREATE TABLE IF NOT EXISTS pings (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    ride_id    INTEGER NOT NULL REFERENCES rides(id) ON DELETE CASCADE,
    user_id    INTEGER NOT NULL REFERENCES users(id),
    kind       TEXT NOT NULL CHECK (kind IN ('stop', 'fuel', 'hazard', 'slow', 'regroup')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX IF NOT EXISTS idx_pings_ride ON pings(ride_id, id);

CREATE TABLE IF NOT EXISTS sos_alerts (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    ride_id    INTEGER NOT NULL REFERENCES rides(id) ON DELETE CASCADE,
    user_id    INTEGER NOT NULL REFERENCES users(id),
    note       TEXT NOT NULL DEFAULT '',
    lat        REAL,
    lng        REAL,
    resolved   INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    resolved_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_sos_ride ON sos_alerts(ride_id);
CREATE INDEX IF NOT EXISTS idx_sos_open ON sos_alerts(resolved);

CREATE TABLE IF NOT EXISTS clubs (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS club_members (
    club_id INTEGER NOT NULL REFERENCES clubs(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (club_id, user_id)
);

CREATE TABLE IF NOT EXISTS bikes (
    user_id      INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    nickname     TEXT NOT NULL DEFAULT '',
    make_model   TEXT NOT NULL DEFAULT '',
    odometer_km  INTEGER NOT NULL DEFAULT 0,
    plate        TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS checklist_items (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    label      TEXT NOT NULL,
    done       INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX IF NOT EXISTS idx_checklist_user ON checklist_items(user_id);
