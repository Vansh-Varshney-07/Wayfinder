-- Apply only when user_version is 0. The database owner must enable foreign keys.
BEGIN IMMEDIATE;

CREATE TABLE workspace (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 48),
    name_key TEXT NOT NULL CHECK (length(name_key) > 0),
    state TEXT NOT NULL DEFAULT 'active' CHECK (state IN ('active', 'archived')),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0)
) STRICT;

CREATE UNIQUE INDEX workspace_active_name ON workspace(name_key) WHERE state = 'active';

CREATE TABLE home_selection (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    workspace_id TEXT REFERENCES workspace(id) ON DELETE RESTRICT
) STRICT;

CREATE TRIGGER home_selection_requires_active_workspace
BEFORE UPDATE OF workspace_id ON home_selection
WHEN NEW.workspace_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM workspace WHERE id = NEW.workspace_id AND state = 'active')
BEGIN
    SELECT RAISE(ABORT, 'select an active workspace');
END;

CREATE TRIGGER archive_requires_selection_change
BEFORE UPDATE OF state ON workspace
WHEN NEW.state = 'archived'
  AND EXISTS (SELECT 1 FROM home_selection WHERE workspace_id = OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'change the Home selection before archiving');
END;

CREATE TABLE conversation (
    workspace_id TEXT NOT NULL REFERENCES workspace(id),
    id TEXT NOT NULL,
    title TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (workspace_id, id)
) STRICT;

CREATE TABLE chat_message (
    workspace_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL,
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
    body TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    PRIMARY KEY (workspace_id, conversation_id, sequence),
    FOREIGN KEY (workspace_id, conversation_id) REFERENCES conversation(workspace_id, id)
) STRICT;

CREATE TABLE chat_attachment (
    workspace_id TEXT NOT NULL,
    conversation_id TEXT NOT NULL,
    message_sequence INTEGER NOT NULL,
    id TEXT NOT NULL,
    display_name TEXT NOT NULL,
    resource_ref TEXT NOT NULL,
    PRIMARY KEY (workspace_id, conversation_id, message_sequence, id),
    FOREIGN KEY (workspace_id, conversation_id, message_sequence)
        REFERENCES chat_message(workspace_id, conversation_id, sequence)
) STRICT;

CREATE TABLE task (
    workspace_id TEXT NOT NULL REFERENCES workspace(id),
    id TEXT NOT NULL,
    conversation_id TEXT,
    title TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('queued', 'running', 'paused', 'needs_attention', 'completed', 'failed', 'cancelled')),
    stage TEXT,
    persistence_class TEXT NOT NULL CHECK (persistence_class IN ('temporary', 'durable')),
    revision INTEGER NOT NULL DEFAULT 0 CHECK (revision >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    finished_at_ms INTEGER CHECK (finished_at_ms >= created_at_ms),
    PRIMARY KEY (workspace_id, id),
    FOREIGN KEY (workspace_id, conversation_id) REFERENCES conversation(workspace_id, id)
) STRICT;

CREATE INDEX task_home_state ON task(workspace_id, state, created_at_ms DESC, id);

CREATE TABLE activity_event (
    workspace_id TEXT NOT NULL REFERENCES workspace(id),
    id TEXT NOT NULL,
    task_id TEXT,
    kind TEXT NOT NULL,
    redacted_summary TEXT NOT NULL,
    recorded_at_ms INTEGER NOT NULL CHECK (recorded_at_ms >= 0),
    PRIMARY KEY (workspace_id, id),
    FOREIGN KEY (workspace_id, task_id) REFERENCES task(workspace_id, id)
) STRICT;

CREATE INDEX activity_home_timeline ON activity_event(workspace_id, recorded_at_ms DESC, id);

INSERT INTO home_selection(singleton, workspace_id) VALUES (1, NULL);
PRAGMA user_version = 1;
COMMIT;
