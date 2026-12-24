-- App documents such as settings and favorites, one JSON value per name.
CREATE TABLE documents (
    name       TEXT    PRIMARY KEY,
    value      TEXT    NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

-- Music libraries and the folders each one follows. Paths are logical, `/<disk id>/Music`.
CREATE TABLE libraries (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT    NOT NULL COLLATE NOCASE UNIQUE,
    created_at INTEGER NOT NULL
);

CREATE TABLE folders (
    library_id INTEGER NOT NULL REFERENCES libraries (id) ON DELETE CASCADE,
    path       TEXT    NOT NULL,
    PRIMARY KEY (library_id, path)
) WITHOUT ROWID;

-- `size` and `modified` tell a changed file from one already read. `manual` marks a file added on
-- its own, and `missing` one that cannot be reached at the moment.
CREATE TABLE tracks (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    library_id   INTEGER NOT NULL REFERENCES libraries (id) ON DELETE CASCADE,
    path         TEXT    NOT NULL,
    title        TEXT    NOT NULL,
    artist       TEXT,
    album        TEXT,
    album_artist TEXT,
    year         INTEGER,
    genre        TEXT,
    track_number INTEGER,
    disc_number  INTEGER,
    duration_ms  INTEGER NOT NULL DEFAULT 0,
    gain_db      REAL,
    has_cover    INTEGER NOT NULL DEFAULT 0 CHECK (has_cover IN (0, 1)),
    size         INTEGER NOT NULL DEFAULT 0,
    modified     INTEGER NOT NULL DEFAULT 0,
    manual       INTEGER NOT NULL DEFAULT 0 CHECK (manual IN (0, 1)),
    missing      INTEGER NOT NULL DEFAULT 0 CHECK (missing IN (0, 1)),
    added_at     INTEGER NOT NULL,
    UNIQUE (library_id, path)
);
