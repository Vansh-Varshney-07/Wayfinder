BEGIN IMMEDIATE;

CREATE TABLE meeting_artifact (
    workspace_id TEXT NOT NULL REFERENCES workspace(id) ON DELETE RESTRICT,
    id TEXT NOT NULL CHECK (length(id) = 32 AND id NOT GLOB '*[^0-9a-f]*'),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    byte_count INTEGER NOT NULL CHECK (byte_count BETWEEN 1 AND 1048576),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (workspace_id, id),
    UNIQUE (id)
) STRICT;

CREATE INDEX meeting_artifact_scope ON meeting_artifact(workspace_id, created_at_ms DESC);
PRAGMA user_version = 2;
COMMIT;
