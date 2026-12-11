BEGIN IMMEDIATE;

CREATE TABLE workspace_organisation (
    workspace_id TEXT PRIMARY KEY REFERENCES workspace(id) ON DELETE CASCADE,
    description TEXT NOT NULL DEFAULT '',
    icon TEXT NOT NULL DEFAULT 'folder',
    pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0,1)),
    last_opened_at_ms INTEGER,
    last_section TEXT NOT NULL DEFAULT 'overview',
    revision INTEGER NOT NULL DEFAULT 1 CHECK (revision > 0)
) STRICT;

CREATE TABLE library_item (
    workspace_id TEXT NOT NULL REFERENCES workspace(id) ON DELETE RESTRICT,
    id TEXT NOT NULL CHECK (length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    format TEXT NOT NULL CHECK (format IN ('txt','md')),
    origin TEXT NOT NULL CHECK (origin IN ('created','imported','copied')),
    source_name TEXT,
    source_task TEXT,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    opened_at_ms INTEGER,
    favorite INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0,1)),
    trashed_at_ms INTEGER,
    revision INTEGER NOT NULL DEFAULT 1 CHECK (revision > 0),
    current_version TEXT NOT NULL,
    indexed_revision INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(workspace_id,id),
    UNIQUE(id)
) STRICT;

CREATE TABLE library_version (
    workspace_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    id TEXT NOT NULL CHECK (length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    name TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    byte_count INTEGER NOT NULL CHECK (byte_count BETWEEN 0 AND 1048576),
    sha256 TEXT,
    created_at_ms INTEGER NOT NULL,
    reason TEXT NOT NULL,
    edit_group TEXT NOT NULL,
    PRIMARY KEY(workspace_id,item_id,id),
    UNIQUE(id),
    UNIQUE(workspace_id,item_id,sequence),
    FOREIGN KEY(workspace_id,item_id) REFERENCES library_item(workspace_id,id) ON DELETE CASCADE
) STRICT;

CREATE TABLE library_collection (
    workspace_id TEXT NOT NULL REFERENCES workspace(id) ON DELETE RESTRICT,
    id TEXT NOT NULL CHECK (length(id)=32 AND id NOT GLOB '*[^0-9a-f]*'),
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 64),
    name_key TEXT NOT NULL,
    parent_id TEXT,
    PRIMARY KEY(workspace_id,id),
    FOREIGN KEY(workspace_id,parent_id) REFERENCES library_collection(workspace_id,id) ON DELETE CASCADE
) STRICT;
CREATE UNIQUE INDEX library_collection_name ON library_collection(workspace_id,coalesce(parent_id,''),name_key);

CREATE TABLE library_membership (
    workspace_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,
    PRIMARY KEY(workspace_id,item_id,collection_id),
    FOREIGN KEY(workspace_id,item_id) REFERENCES library_item(workspace_id,id) ON DELETE CASCADE,
    FOREIGN KEY(workspace_id,collection_id) REFERENCES library_collection(workspace_id,id) ON DELETE CASCADE
) STRICT;

CREATE VIRTUAL TABLE library_search USING fts5(workspace_id UNINDEXED,item_id UNINDEXED,name,body,tokenize='unicode61');
CREATE INDEX library_item_scope ON library_item(workspace_id,trashed_at_ms,updated_at_ms DESC);

CREATE TABLE library_draft (
    workspace_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    revision INTEGER NOT NULL,
    name TEXT NOT NULL,
    body TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY(workspace_id,item_id),
    FOREIGN KEY(workspace_id,item_id) REFERENCES library_item(workspace_id,id) ON DELETE CASCADE
) STRICT;

INSERT INTO workspace_organisation(workspace_id) SELECT id FROM workspace;
INSERT INTO library_item(workspace_id,id,name,format,origin,source_name,created_at_ms,updated_at_ms,current_version)
SELECT workspace_id,id,name,'txt','imported',name,created_at_ms,created_at_ms,id FROM meeting_artifact;
INSERT INTO library_version(workspace_id,item_id,id,sequence,name,relative_path,byte_count,created_at_ms,reason,edit_group)
SELECT workspace_id,id,id,1,name,'meeting-artifacts/'||id||'.txt',byte_count,created_at_ms,'Imported meeting text',id FROM meeting_artifact;
INSERT INTO library_search(workspace_id,item_id,name,body)
SELECT workspace_id,id,name,'' FROM meeting_artifact;

PRAGMA user_version = 3;
COMMIT;
