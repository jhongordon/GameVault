CREATE TABLE games (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL
                    CHECK (length(trim(title)) BETWEEN 1 AND 300),
    platform        TEXT
                    CHECK (platform IS NULL OR length(trim(platform)) > 0),
    edition         TEXT
                    CHECK (edition IS NULL OR length(trim(edition)) > 0),
    developer       TEXT
                    CHECK (developer IS NULL OR length(trim(developer)) > 0),
    publisher       TEXT
                    CHECK (publisher IS NULL OR length(trim(publisher)) > 0),
    release_date    TEXT
                    CHECK (
                      release_date IS NULL
                      OR (
                        length(release_date) = 10
                        AND date(release_date) = release_date
                      )
                    ),
    description     TEXT,
    cover_image_url TEXT,
    created_at      TEXT NOT NULL
                    CHECK (
                      strftime('%Y-%m-%dT%H:%M:%SZ', created_at) IS NOT NULL
                      AND strftime('%Y-%m-%dT%H:%M:%SZ', created_at) = created_at
                    ),
    updated_at      TEXT NOT NULL
                    CHECK (
                      strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) IS NOT NULL
                      AND strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) = updated_at
                    )
);

CREATE TABLE library_entries (
    id               INTEGER PRIMARY KEY,
    game_id          INTEGER NOT NULL UNIQUE
                     REFERENCES games(id) ON DELETE RESTRICT,
    is_wishlisted    INTEGER NOT NULL DEFAULT 0
                     CHECK (is_wishlisted IN (0, 1)),
    ownership_status TEXT NOT NULL DEFAULT 'unknown'
                     CHECK (ownership_status IN (
                       'unknown', 'owned', 'not_owned'
                     )),
    status           TEXT NOT NULL DEFAULT 'backlog'
                     CHECK (status IN (
                       'backlog', 'playing', 'on_hold', 'completed', 'dropped'
                     )),
    rating           INTEGER
                     CHECK (
                       rating IS NULL
                       OR (
                         typeof(rating) = 'integer'
                         AND rating BETWEEN 1 AND 10
                       )
                     ),
    notes            TEXT,
    added_at         TEXT NOT NULL
                     CHECK (
                       strftime('%Y-%m-%dT%H:%M:%SZ', added_at) IS NOT NULL
                       AND strftime('%Y-%m-%dT%H:%M:%SZ', added_at) = added_at
                     ),
    updated_at       TEXT NOT NULL
                     CHECK (
                       strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) IS NOT NULL
                       AND strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) = updated_at
                     )
);

CREATE TABLE play_sessions (
    id               INTEGER PRIMARY KEY,
    library_entry_id INTEGER NOT NULL
                     REFERENCES library_entries(id) ON DELETE CASCADE,
    started_at       TEXT NOT NULL
                     CHECK (
                       strftime('%Y-%m-%dT%H:%M:%SZ', started_at) IS NOT NULL
                       AND strftime('%Y-%m-%dT%H:%M:%SZ', started_at) = started_at
                     ),
    ended_at         TEXT
                     CHECK (
                       ended_at IS NULL
                       OR (
                         strftime('%Y-%m-%dT%H:%M:%SZ', ended_at) IS NOT NULL
                         AND strftime('%Y-%m-%dT%H:%M:%SZ', ended_at) = ended_at
                         AND julianday(ended_at) >= julianday(started_at)
                       )
                     ),
    duration_seconds INTEGER
                     CHECK (
                       duration_seconds IS NULL
                       OR (
                         typeof(duration_seconds) = 'integer'
                         AND duration_seconds >= 0
                       )
                     ),
    duration_source  TEXT NOT NULL DEFAULT 'tracked'
                     CHECK (duration_source IN ('tracked', 'manual')),
    notes            TEXT,
    created_at       TEXT NOT NULL
                     CHECK (
                       strftime('%Y-%m-%dT%H:%M:%SZ', created_at) IS NOT NULL
                       AND strftime('%Y-%m-%dT%H:%M:%SZ', created_at) = created_at
                     ),
    updated_at       TEXT NOT NULL
                     CHECK (
                       strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) IS NOT NULL
                       AND strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) = updated_at
                     ),
    CHECK (
      (
        ended_at IS NULL
        AND duration_seconds IS NULL
        AND duration_source = 'tracked'
      )
      OR
      (
        ended_at IS NOT NULL
        AND duration_seconds IS NOT NULL
        AND duration_source IN ('tracked', 'manual')
      )
    )
);

CREATE TABLE collections (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL COLLATE NOCASE UNIQUE
                CHECK (length(trim(name)) BETWEEN 1 AND 100),
    description TEXT,
    created_at  TEXT NOT NULL
                CHECK (
                  strftime('%Y-%m-%dT%H:%M:%SZ', created_at) IS NOT NULL
                  AND strftime('%Y-%m-%dT%H:%M:%SZ', created_at) = created_at
                ),
    updated_at  TEXT NOT NULL
                CHECK (
                  strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) IS NOT NULL
                  AND strftime('%Y-%m-%dT%H:%M:%SZ', updated_at) = updated_at
                )
);

CREATE TABLE collection_games (
    collection_id INTEGER NOT NULL
                  REFERENCES collections(id) ON DELETE CASCADE,
    game_id       INTEGER NOT NULL
                  REFERENCES games(id) ON DELETE CASCADE,
    added_at      TEXT NOT NULL
                  CHECK (
                    strftime('%Y-%m-%dT%H:%M:%SZ', added_at) IS NOT NULL
                    AND strftime('%Y-%m-%dT%H:%M:%SZ', added_at) = added_at
                  ),
    PRIMARY KEY (collection_id, game_id)
);

CREATE TABLE external_ids (
    provider    TEXT NOT NULL
                CHECK (length(trim(provider)) BETWEEN 1 AND 50),
    external_id TEXT NOT NULL
                CHECK (length(trim(external_id)) BETWEEN 1 AND 200),
    game_id     INTEGER NOT NULL
                REFERENCES games(id) ON DELETE CASCADE,
    created_at  TEXT NOT NULL
                CHECK (
                  strftime('%Y-%m-%dT%H:%M:%SZ', created_at) IS NOT NULL
                  AND strftime('%Y-%m-%dT%H:%M:%SZ', created_at) = created_at
                ),
    PRIMARY KEY (provider, external_id)
);

CREATE INDEX idx_games_title
    ON games(title COLLATE NOCASE);

CREATE INDEX idx_library_entries_status_added
    ON library_entries(status, added_at DESC);

CREATE INDEX idx_library_entries_wishlist
    ON library_entries(added_at DESC)
    WHERE is_wishlisted = 1;

CREATE INDEX idx_play_sessions_entry_started
    ON play_sessions(library_entry_id, started_at DESC);

CREATE UNIQUE INDEX idx_play_sessions_one_open
    ON play_sessions((ended_at IS NULL))
    WHERE ended_at IS NULL;

CREATE INDEX idx_collection_games_game
    ON collection_games(game_id, collection_id);

CREATE INDEX idx_external_ids_game
    ON external_ids(game_id);
