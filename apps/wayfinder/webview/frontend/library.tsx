import { BackupDialog } from './backup';
import { createEffect, createMemo, createSignal, on, onCleanup, type JSX } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import { Icon } from './icons';
import type { Workspace } from './workspaces';
import './organisation.css';

export type LibraryItem = {
  id: string;
  workspace: string;
  workspace_name: string;
  name: string;
  format: string;
  origin: string;
  source_name: string | null;
  source_task: string | null;
  created: number;
  updated: number;
  opened: number | null;
  favorite: boolean;
  trashed: number | null;
  revision: number;
  version: string;
  bytes: number;
  excerpt: string;
  collections: string[];
};
type Collection = { id: string; workspace: string; name: string; parent: string | null; count: number };
type Listing = {
  items: LibraryItem[];
  collections: Collection[];
  total: number;
  indexing_pending: number;
  more: boolean;
};
type Document = { item: LibraryItem; text: string; warning: string | null };
type Version = {
  id: string;
  name: string;
  sequence: number;
  created: number;
  reason: string;
  bytes: number;
  current: boolean;
};
type Reply = {
  draft: Draft | null;
  listing: Listing | null;
  document: Document | null;
  versions: Version[];
  id: string | null;
  message: string | null;
};
type Draft = { name: string; text: string; revision: number };
export type DocumentRequest = { workspace: string; id: string; nonce: number };
const empty: Listing = { items: [], collections: [], total: 0, indexing_pending: 0, more: false };
const stamp = (n: number) => new Date(n).toLocaleString();
const api = (request: Record<string, unknown>) => invoke<Reply>('library_command', { request });
const draftKey = (w: string, id: string) => `wayfinder-library-draft:${w}:${id}`;

export function LibraryPage(props: {
  active: string | null;
  workspaces: Workspace[];
  requested: DocumentRequest | null;
  visible: boolean;
  changed: () => Promise<void>;
}) {
  const [scope, setScope] = createSignal(props.active || ''),
    [view, setView] = createSignal('all'),
    [collection, setCollection] = createSignal(''),
    [search, setSearch] = createSignal(''),
    [format, setFormat] = createSignal(''),
    [sort, setSort] = createSignal('updated');
  const [listing, setListing] = createSignal(empty),
    [doc, setDoc] = createSignal<Document | null>(null),
    [draft, setDraft] = createSignal<Draft | null>(null),
    [editing, setEditing] = createSignal(false),
    [status, setStatus] = createSignal(''),
    [error, setError] = createSignal(''),
    [busy, setBusy] = createSignal(false),
    [selected, setSelected] = createSignal<string[]>([]),
    [versions, setVersions] = createSignal<Version[] | null>(null);
  const [dialog, setDialog] = createSignal<
      'organize' | 'create' | 'collection' | 'transfer' | 'trash' | 'remove' | null
    >(null),
    [name, setName] = createSignal(''),
    [parent, setParent] = createSignal(''),
    [newFormat, setNewFormat] = createSignal('md'),
    [destination, setDestination] = createSignal(''),
    [moving, setMoving] = createSignal(false),
    [editingCollection, setEditingCollection] = createSignal<string | null>(null);
  let generation = 0,
    listVersion = 0,
    listAnchor: HTMLButtonElement | undefined;
  const session = crypto.randomUUID();
  const [saving, setSaving] = createSignal(false);
  const writable = createMemo(
    () =>
      !!scope() &&
      scope() === props.active &&
      props.workspaces.some((w) => w.id === scope() && w.state === 'active'),
  );
  const selection = createMemo(() =>
    listing().items.filter((item) => item.workspace === scope() && selected().includes(item.id)),
  );
  const [organizationResult, setOrganizationResult] = createSignal('');
  const [backup, setBackup] = createSignal<'save' | 'restore' | 'all' | null>(null);
  const filters = [scope, view, collection, search, format, sort];
  createEffect(
    on(filters, () => {
      setSelected([]);
      setBackup(null);
      setOrganizationResult('');
      setDialog(null);
    }),
  );
  const dirty = createMemo(
    () =>
      !!doc() &&
      !!draft() &&
      (draft()!.name !== doc()!.item.name || draft()!.text !== doc()!.text || !!doc()!.warning),
  );
  const latest = () => {
    const document = doc(),
      change = draft();
    return document && change ? { doc: document, draft: change } : null;
  };
  const query = createMemo(() => ({
    workspace: scope() || null,
    view: view(),
    collection: collection() || null,
    search: search(),
    format: format() || null,
    sort: sort(),
    offset: 0,
  }));
  async function load(append = false) {
    const version = ++listVersion;
    try {
      const reply = await api({
        action: 'list',
        query: { ...query(), offset: append ? listing().items.length : 0 },
      });
      if (version === listVersion && reply.listing)
        setListing((old) =>
          append ? { ...reply.listing!, items: [...old.items, ...reply.listing!.items] } : reply.listing!,
        );
    } catch (e) {
      if (version === listVersion) setError(String(e));
    }
  }
  createEffect(
    on(
      () => props.active,
      (active) => {
        generation++;
        listVersion++;
        setScope(active || '');
        setCollection('');
        setListing(empty);
        setDoc(null);
        setDraft(null);
        setVersions(null);
        setSelected([]);
        setBackup(null);
        setDialog(null);
        setError('');
        setStatus('');
      },
    ),
  );
  onCleanup(() => {
    generation++;
    listVersion++;
  });
  createEffect(
    on([() => props.visible, ...filters], () => {
      if (props.visible) void load();
    }),
  );
  createEffect(
    on(
      () => props.requested,
      () => {
        if (!props.requested) return;
        setScope(props.requested.workspace);
        setCollection('');
        void open(props.requested.workspace, props.requested.id);
      },
    ),
  );
  async function exportDocument(word: boolean) {
    if (!doc() || dirty() || busy()) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const saved = await invoke<boolean>('export_library', {
        workspace: doc()!.item.workspace,
        id: doc()!.item.id,
        revision: doc()!.item.revision,
        word,
      });
      if (saved) setStatus('Exported and verified');
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }
  async function run(request: Record<string, unknown>) {
    if (busy()) return null;
    const version = generation;
    setBusy(true);
    setError('');
    try {
      const reply = await api(request);
      if (version === generation) await load();
      await props.changed();
      // A late response must not open or replace a document in another workspace.
      return version === generation ? reply : null;
    } catch (e) {
      if (version === generation) setError(String(e));
      return null;
    } finally {
      setBusy(false);
    }
  }
  async function open(workspace: string, id: string) {
    const version = ++generation;
    setError('');
    setStatus('Opening…');
    setVersions(null);
    setEditing(false);
    try {
      const reply = await api({ action: 'open', workspace, id });
      if (version !== generation || !reply.document) return;
      const next = reply.document;
      setDoc(next);
      if (next.warning) setError(next.warning);
      let recovered: Draft | null = null;
      try {
        const raw = localStorage.getItem(draftKey(workspace, id));
        if (raw) recovered = JSON.parse(raw) as Draft;
      } catch {
        /* A blocked local draft store does not block verified reads. */
      }
      recovered = recovered || reply.draft;
      setDraft(recovered || { name: next.item.name, text: next.text, revision: next.item.revision });
      setStatus(recovered ? 'Recovered draft · review before saving' : 'Saved');
      if (recovered) setEditing(true);
      void load();
    } catch (e) {
      if (version === generation) {
        setError(String(e));
        setStatus('Could not open document');
      }
    }
  }
  function edit(value: Draft) {
    setDraft(value);
    setStatus('Unsaved changes');
    if (doc()) {
      try {
        localStorage.setItem(draftKey(doc()!.item.workspace, doc()!.item.id), JSON.stringify(value));
      } catch {
        setError('Local draft recovery is unavailable. Keep this page open until Saved appears.');
      }
    }
  }
  async function save() {
    const current = latest();
    if (!current || saving() || !writable() || current.doc.item.workspace !== scope()) return;
    if (current.doc.text === current.draft.text && current.doc.item.name === current.draft.name) return;
    setSaving(true);
    setStatus('Saving…');
    const version = generation;
    try {
      const reply = await api({
        action: 'save',
        workspace: current.doc.item.workspace,
        id: current.doc.item.id,
        revision: current.draft.revision,
        name: current.draft.name,
        text: current.draft.text,
        session,
      });
      if (reply.document && version === generation) {
        const saved = reply.document;
        const next = latest()?.draft;
        setDoc(saved);
        setDraft(
          next
            ? { ...next, revision: saved.item.revision }
            : { name: saved.item.name, text: saved.text, revision: saved.item.revision },
        );
        if (next?.name === saved.item.name && next.text === saved.text) {
          localStorage.removeItem(draftKey(saved.item.workspace, saved.item.id));
          setStatus('Saved');
        } else setStatus('Unsaved changes');
        setError('');
        void load();
      }
    } catch (e) {
      if (version === generation) {
        setStatus('Save failed · draft kept');
        setError(String(e));
      }
    } finally {
      setSaving(false);
    }
  }
  createEffect(
    on([draft, doc, editing, status, saving], () => {
      if (
        saving() ||
        !dirty() ||
        !editing() ||
        status().startsWith('Recovered') ||
        status().startsWith('Save failed')
      )
        return;
      const timer = setTimeout(() => void save(), 700);
      onCleanup(() => clearTimeout(timer));
    }),
  );
  async function saveCopy() {
    const destination = props.active;
    if (!destination || !draft() || !doc()) return;
    const reply = await run({
      action: 'recover_copy',
      source_workspace: doc()!.item.workspace,
      id: doc()!.item.id,
      destination,
      name: `${draft()!.name.slice(0, 100)} (recovered copy)`,
      text: draft()!.text,
    });
    if (reply?.document) {
      setScope(destination);
      await open(destination, reply.document.item.id);
    }
  }
  function back() {
    generation++;
    setDoc(null);
    setDraft(null);
    setVersions(null);
    void load();
    queueMicrotask(() => listAnchor?.focus());
  }
  function collectionDialog(value?: Collection) {
    setName(value?.name || '');
    setParent(value?.parent || collection());
    setEditingCollection(value?.id || null);
    setDialog('collection');
  }
  function tree(parentId: string | null, depth = 0): JSX.Element {
    return listing()
      .collections.filter((c) => c.parent === parentId && c.workspace === scope())
      .map((c) => (
        <div>
          <button
            class="org-nav"
            aria-current={collection() === c.id ? 'page' : undefined}
            style={{ 'padding-left': 12 + depth * 14 + 'px' }}
            onClick={() => {
              setCollection(c.id);
              setView('all');
              back();
            }}
          >
            <Icon name="folder" size="sm" />
            <span class="truncate">{c.name}</span>
            <small>{c.count}</small>
          </button>
          {depth < 32 && tree(c.id, depth + 1)}
        </div>
      ));
  }
  const currentCollection = createMemo(() => listing().collections.find((c) => c.id === collection()));
  return (
    <div class="organisation">
      <aside class="org-rail" aria-label="Library navigation">
        <div class="org-rail-title">
          <Icon name="file" />
          <strong>Library</strong>
        </div>
        <label class="org-scope">
          Workspace
          <select
            aria-label="Library workspace"
            value={scope()}
            onInput={(e) => {
              setScope(e.target.value);
              setCollection('');
              back();
            }}
          >
            <option value="">All workspaces</option>
            {props.workspaces.map((w) => (
              <option value={w.id}>
                {w.name}
                {w.state === 'archived' ? ' · Archived' : ''}
              </option>
            ))}
          </select>
        </label>
        {(
          [
            ['all', 'All documents', 'file'],
            ['recent', 'Recent', 'clock'],
            ['favorites', 'Favourites', 'star'],
            ['trash', 'Trash', 'archive'],
          ] as const
        ).map(([id, label, icon]) => (
          <button
            class="org-nav"
            aria-current={view() === id && !collection() ? 'page' : undefined}
            onClick={() => {
              setView(id);
              setCollection('');
              back();
            }}
          >
            <Icon name={icon} size="sm" />
            {label}
          </button>
        ))}
        <div class="org-section-label">
          Collections
          <button
            class="icon-btn ghost"
            aria-label="New collection"
            disabled={!writable()}
            onClick={() => collectionDialog()}
          >
            <Icon name="plus" size="sm" />
          </button>
        </div>
        {scope() ? tree(null) : <p class="small org-hint">Choose a workspace to organise its collections.</p>}
        <p class="org-hint small">Collections organise documents without moving their files.</p>
      </aside>
      <section class="org-main">
        <header class="org-header">
          <div class="org-breadcrumb">
            {doc() ? (
              <button class="text-button" onClick={back}>
                Library / {currentCollection()?.name || 'Documents'}
              </button>
            ) : (
              <span>
                {props.workspaces.find((w) => w.id === scope())?.name || 'All workspaces'} / Library
              </span>
            )}
          </div>
          <div class="page-heading">
            <div>
              <h1>
                {doc()
                  ? 'Document'
                  : currentCollection()?.name ||
                    { all: 'All documents', recent: 'Recent', favorites: 'Favourites', trash: 'Trash' }[
                      view()
                    ]}
              </h1>
              {!doc() && <p class="small">A home for the work you want to keep.</p>}
            </div>
            <div class="row">
              {doc() ? (
                <button class="btn" onClick={back}>
                  Back to Library
                </button>
              ) : (
                <>
                  <button
                    class="btn"
                    disabled={!writable() || busy()}
                    onClick={async () => {
                      try {
                        const reply = await invoke<Reply | null>('import_library', { workspace: scope() });
                        if (reply) {
                          await load();
                          await props.changed();
                        }
                      } catch (e) {
                        setError(String(e));
                      }
                    }}
                  >
                    <Icon name="paperclip" size="sm" />
                    Import
                  </button>
                  <button class="btn" disabled={!writable() || busy()} onClick={() => setBackup('restore')}>
                    Restore backup
                  </button>
                  <button class="btn" disabled={!writable() || busy()} onClick={() => setBackup('all')}>
                    Back up library
                  </button>
                  <button
                    class="btn primary"
                    disabled={!writable() || busy()}
                    onClick={() => {
                      setName('');
                      setDialog('create');
                    }}
                  >
                    <Icon name="plus" size="sm" />
                    New document
                  </button>
                </>
              )}
            </div>
          </div>
        </header>
        {error() && (
          <div class="org-error" role="alert">
            {error()}
            <button class="text-button" onClick={() => setError('')}>
              Dismiss
            </button>
          </div>
        )}
        {!writable() && (
          <p class="org-notice">
            {scope()
              ? 'Activate this workspace to make changes.'
              : 'Choose the active workspace to create or organise documents.'}
          </p>
        )}
        {doc() && draft() ? (
          <>
            <div class="document-toolbar">
              <span role="status" aria-live="polite">
                {status()}
              </span>
              <div class="row">
                <button
                  class="btn"
                  disabled={!writable() || !!doc()!.item.trashed}
                  onClick={() => setEditing(!editing())}
                >
                  <Icon name="edit" size="sm" />
                  {editing() ? 'Preview' : 'Edit'}
                </button>
                {editing() && (
                  <button
                    class="btn"
                    disabled={!dirty() || saving() || !writable()}
                    onClick={() => void save()}
                  >
                    Save now
                  </button>
                )}
                <button
                  class="btn"
                  onClick={async () => {
                    const reply = await run({
                      action: 'history',
                      workspace: doc()!.item.workspace,
                      id: doc()!.item.id,
                    });
                    if (reply) setVersions(reply.versions);
                  }}
                >
                  History
                </button>
                <button class="btn" disabled={dirty() || busy()} onClick={() => void exportDocument(false)}>
                  Export
                </button>
                <button
                  class="btn"
                  title="Plain paragraphs. Markdown syntax is preserved."
                  disabled={!writable() || dirty() || busy() || !!doc()!.item.trashed}
                  onClick={() => void exportDocument(true)}
                >
                  Export Word
                </button>
              </div>
            </div>
            {status().startsWith('Recovered') && (
              <div class="org-notice">
                A local draft was recovered. Review it, then choose Save now.{' '}
                <button
                  class="text-button"
                  onClick={() => {
                    void api({
                      action: 'discard_draft',
                      workspace: doc()!.item.workspace,
                      id: doc()!.item.id,
                    }).catch((e) => setError(String(e)));
                    localStorage.removeItem(draftKey(doc()!.item.workspace, doc()!.item.id));
                    setDraft({ name: doc()!.item.name, text: doc()!.text, revision: doc()!.item.revision });
                    setStatus('Saved');
                  }}
                >
                  Discard recovered draft
                </button>
              </div>
            )}
            {error() && dirty() && (
              <div class="row org-notice">
                <button class="btn" disabled={!props.active || busy()} onClick={() => void saveCopy()}>
                  Save draft as a new document
                </button>
                <button class="btn" onClick={() => void open(doc()!.item.workspace, doc()!.item.id)}>
                  Reload saved version · keep local draft
                </button>
              </div>
            )}
            <div class="document-layout">
              <article class="document-sheet">
                {editing() ? (
                  <>
                    <input
                      aria-label="Document title"
                      class="document-title"
                      maxlength={120}
                      value={draft()!.name}
                      disabled={!writable()}
                      onInput={(e) => edit({ ...draft()!, name: e.target.value })}
                    />
                    <textarea
                      aria-label="Document content"
                      class="document-editor"
                      value={draft()!.text}
                      disabled={!writable()}
                      onInput={(e) => edit({ ...draft()!, text: e.target.value })}
                      spellcheck
                    />
                  </>
                ) : (
                  <>
                    <h2>{doc()!.item.name}</h2>
                    <pre class="document-preview">
                      {doc()!.text || 'This document is empty. Choose Edit to start writing.'}
                    </pre>
                  </>
                )}
              </article>
              <aside class="document-properties" aria-label="Document properties">
                <h3>Details</h3>
                <dl>
                  <dt>Workspace</dt>
                  <dd>{doc()!.item.workspace_name}</dd>
                  <dt>Format</dt>
                  <dd>{doc()!.item.format === 'md' ? 'Markdown' : 'Plain text'}</dd>
                  <dt>Updated</dt>
                  <dd>{stamp(doc()!.item.updated)}</dd>
                  <dt>Size</dt>
                  <dd>{doc()!.item.bytes.toLocaleString()} bytes</dd>
                  <dt>Source</dt>
                  <dd>{doc()!.item.source_name || doc()!.item.origin}</dd>
                </dl>
                <button
                  class="btn"
                  disabled={!writable() || busy() || !!doc()!.item.trashed}
                  onClick={async () => {
                    const reply = await run({
                      action: 'favorite',
                      workspace: scope(),
                      id: doc()!.item.id,
                      favorite: !doc()!.item.favorite,
                    });
                    if (reply) await open(scope(), doc()!.item.id);
                  }}
                >
                  <Icon name="star" size="sm" />
                  {doc()!.item.favorite ? 'Unfavourite' : 'Favourite'}
                </button>
                <h3>Collections</h3>
                {listing()
                  .collections.filter((c) => c.workspace === doc()!.item.workspace)
                  .map((c) => (
                    <label class="org-check">
                      <input
                        type="checkbox"
                        disabled={!writable() || busy() || !!doc()!.item.trashed}
                        checked={doc()!.item.collections.includes(c.id)}
                        onInput={async (e) => {
                          const reply = await run({
                            action: 'membership',
                            workspace: scope(),
                            id: doc()!.item.id,
                            collection: c.id,
                            included: e.target.checked,
                          });
                          if (reply) await open(scope(), doc()!.item.id);
                        }}
                      />
                      {c.name}
                    </label>
                  ))}
                <button
                  class="btn"
                  disabled={!writable() || dirty() || !!doc()!.item.trashed}
                  onClick={() => {
                    setDestination('');
                    setMoving(false);
                    setDialog('transfer');
                  }}
                >
                  Move or copy…
                </button>
              </aside>
            </div>
            {versions() && (
              <section class="org-history">
                <div class="page-heading">
                  <h2>Version history</h2>
                  <button class="btn" onClick={() => setVersions(null)}>
                    Close history
                  </button>
                </div>
                <p class="small">
                  Restoring creates a new revision. Your previous revisions remain available.
                </p>
                {versions()!.map((v) => (
                  <div class="setting">
                    <div>
                      <strong>{v.name}</strong>
                      <p>
                        {stamp(v.created)} · {v.reason} · {v.current ? 'Current' : `Revision ${v.sequence}`}
                      </p>
                    </div>
                    <button
                      class="btn"
                      disabled={v.current || !writable() || dirty() || busy()}
                      onClick={async () => {
                        const reply = await run({
                          action: 'restore_version',
                          workspace: doc()!.item.workspace,
                          id: doc()!.item.id,
                          version: v.id,
                          revision: doc()!.item.revision,
                        });
                        if (reply?.document) {
                          setDoc(reply.document);
                          setDraft({
                            name: reply.document.item.name,
                            text: reply.document.text,
                            revision: reply.document.item.revision,
                          });
                          setStatus('Restored as a new revision');
                          setVersions(null);
                        }
                      }}
                    >
                      Restore
                    </button>
                  </div>
                ))}
              </section>
            )}
          </>
        ) : (
          <>
            <div class="org-filters">
              <label class="org-search">
                <Icon name="search" size="sm" />
                <input
                  aria-label="Search Library"
                  placeholder="Search titles and content…"
                  maxlength={200}
                  value={search()}
                  onInput={(e) => {
                    setSearch(e.target.value);
                    setSelected([]);
                  }}
                />
              </label>
              <select
                aria-label="Document format"
                value={format()}
                onInput={(e) => setFormat(e.target.value)}
              >
                <option value="">All formats</option>
                <option value="md">Markdown</option>
                <option value="txt">Plain text</option>
              </select>
              <select aria-label="Sort documents" value={sort()} onInput={(e) => setSort(e.target.value)}>
                <option value="updated">Last edited</option>
                <option value="created">Created</option>
                <option value="name">Name</option>
              </select>
              {currentCollection() && (
                <>
                  <button
                    class="btn"
                    disabled={!writable()}
                    onClick={() => collectionDialog(currentCollection())}
                  >
                    Edit collection
                  </button>
                  <button class="btn" disabled={!writable()} onClick={() => setDialog('remove')}>
                    Remove collection
                  </button>
                </>
              )}
            </div>
            {listing().indexing_pending > 0 && (
              <p class="org-notice">
                {listing().indexing_pending} imported documents need content indexing.{' '}
                <button
                  class="text-button"
                  disabled={!scope() || busy()}
                  onClick={() => void run({ action: 'index', workspace: scope() })}
                >
                  Index next batch
                </button>
              </p>
            )}
            {organizationResult() && <p role="status">{organizationResult()}</p>}
            {selected().length > 0 && (
              <div class="org-selection" role="status">
                <span>{selected().length} selected</span>
                {view() !== 'trash' && (
                  <button
                    class="btn"
                    disabled={
                      !writable() ||
                      busy() ||
                      selected().length > 100 ||
                      selection().length !== selected().length
                    }
                    onClick={() => setBackup('save')}
                  >
                    Back up
                  </button>
                )}
                {view() !== 'trash' && listing().collections.length > 0 && (
                  <button
                    class="btn"
                    disabled={
                      !writable() ||
                      busy() ||
                      selected().length > 100 ||
                      selected().length !== selection().length
                    }
                    onClick={() => {
                      setDestination('');
                      setDialog('organize');
                    }}
                  >
                    Add to collection
                  </button>
                )}
                <button
                  class="btn"
                  disabled={!writable() || busy()}
                  onClick={() =>
                    view() === 'trash'
                      ? void run({ action: 'restore', workspace: scope(), ids: selected() }).then(() =>
                          setSelected([]),
                        )
                      : setDialog('trash')
                  }
                >
                  {view() === 'trash' ? 'Restore' : 'Move to Trash'}
                </button>
                <button class="btn" onClick={() => setSelected([])}>
                  Clear selection
                </button>
              </div>
            )}
            <div class="document-grid">
              {listing().items.map((item) => (
                <article class="document-card">
                  <div class="document-card-top">
                    <label>
                      <input
                        type="checkbox"
                        aria-label={`Select ${item.name}`}
                        disabled={!writable() || item.workspace !== scope()}
                        checked={selected().includes(item.id)}
                        onInput={(e) =>
                          setSelected((old) =>
                            e.target.checked ? [...old, item.id] : old.filter((id) => id !== item.id),
                          )
                        }
                      />
                    </label>
                    {item.favorite && <Icon name="star" size="sm" />}
                    <span>{item.format.toUpperCase()}</span>
                  </div>
                  <button
                    class="document-card-open"
                    ref={(node) => {
                      if (listing().items[0] === item) listAnchor = node;
                    }}
                    onClick={() => void open(item.workspace, item.id)}
                  >
                    <div class="document-thumbnail">{item.excerpt || <Icon name="file" />}</div>
                    <strong>{item.name}</strong>
                    <span class="small">
                      {!scope() ? `${item.workspace_name} · ` : ''}
                      {new Date(item.updated).toLocaleDateString()}
                    </span>
                  </button>
                </article>
              ))}
            </div>
            {!listing().items.length && (
              <div class="org-empty">
                <Icon name={view() === 'trash' ? 'archive' : 'file'} />
                <h2>
                  {search()
                    ? 'No matching documents'
                    : view() === 'trash'
                      ? 'Trash is empty'
                      : 'Make room for your next idea'}
                </h2>
                <p>
                  {search()
                    ? 'Try a different search or clear the filters.'
                    : view() === 'trash'
                      ? 'Documents you remove will remain here until restored.'
                      : 'Create a document or import a UTF-8 text or Markdown file, up to 1 MB.'}
                </p>
                {writable() && view() !== 'trash' && (
                  <button
                    class="btn primary"
                    onClick={() => {
                      setName('');
                      setDialog('create');
                    }}
                  >
                    Create a document
                  </button>
                )}
              </div>
            )}
            {listing().more && (
              <button class="btn" onClick={() => void load(true)}>
                Load more documents
              </button>
            )}
          </>
        )}
        {backup() && writable() && props.visible && (
          <BackupDialog
            workspace={scope()}
            workspaceName={props.workspaces.find((w) => w.id === scope())?.name || ''}
            items={backup() === 'all' ? [] : selection()}
            all={backup() === 'all'}
            restore={backup() === 'restore'}
            close={(message) => {
              setBackup(null);
              if (message) {
                setOrganizationResult(message);
                setSelected([]);
                void load();
                void props.changed();
              }
            }}
          />
        )}
        {dialog() && (
          <div class="org-dialog-backdrop">
            <section
              class="org-dialog"
              role="dialog"
              aria-modal="true"
              aria-labelledby="library-dialog-title"
              onKeyDown={(e) => {
                if (e.key === 'Escape' && !busy()) setDialog(null);
                if (e.key === 'Tab') {
                  const nodes = e.currentTarget.querySelectorAll<HTMLElement>(
                    'button:not(:disabled),input,select',
                  );
                  const first = nodes[0],
                    last = nodes[nodes.length - 1];
                  if (e.shiftKey && document.activeElement === first) {
                    e.preventDefault();
                    last?.focus();
                  } else if (!e.shiftKey && document.activeElement === last) {
                    e.preventDefault();
                    first?.focus();
                  }
                }
              }}
            >
              <h2 id="library-dialog-title">
                {dialog() === 'organize'
                  ? 'Add to collection'
                  : dialog() === 'create'
                    ? 'New document'
                    : dialog() === 'collection'
                      ? 'Collection settings'
                      : dialog() === 'transfer'
                        ? 'Move or copy document'
                        : dialog() === 'remove'
                          ? 'Remove collection?'
                          : 'Move documents to Trash?'}
              </h2>
              {error() && (
                <p class="org-error" role="alert">
                  {error()}
                </p>
              )}
              <form
                onSubmit={async (e) => {
                  e.preventDefault();
                  const completed = dialog();
                  let reply: Reply | null = null;
                  if (completed === 'create')
                    reply = await run({
                      action: 'create',
                      workspace: scope(),
                      name: name(),
                      format: newFormat(),
                      collection: collection() || null,
                    });
                  if (completed === 'collection')
                    reply = await run({
                      action: 'collection',
                      workspace: scope(),
                      id: editingCollection(),
                      name: name(),
                      parent: parent() || null,
                    });
                  if (completed === 'transfer' && doc())
                    reply = await run({
                      action: 'transfer',
                      workspace: doc()!.item.workspace,
                      id: doc()!.item.id,
                      destination: destination(),
                      moving: moving(),
                      revision: doc()!.item.revision,
                    });
                  if (completed === 'remove')
                    reply = await run({ action: 'remove_collection', workspace: scope(), id: collection() });
                  if (completed === 'organize') {
                    if (!writable() || selection().length !== selected().length) {
                      setError('Review your selection again.');
                      return;
                    }
                    reply = await run({
                      action: 'organize',
                      workspace: scope(),
                      collection: destination(),
                      documents: selection().map((item) => [item.id, item.revision]),
                    });
                    if (reply) setOrganizationResult(reply.message || 'Collection updated.');
                  }
                  if (completed === 'trash')
                    reply = await run({ action: 'trash', workspace: scope(), ids: selected() });
                  if (reply && dialog() === completed) {
                    setDialog(null);
                    setSelected([]);
                    if (completed === 'remove') setCollection('');
                    if (completed === 'create' && reply.document) await open(scope(), reply.document.item.id);
                    if (completed === 'transfer') {
                      back();
                      setStatus(moving() ? 'Moved' : 'Copied');
                    }
                  }
                }}
              >
                {dialog() === 'organize' && (
                  <>
                    <label>
                      Destination collection
                      <select
                        autofocus
                        required
                        value={destination()}
                        onInput={(e) => setDestination(e.target.value)}
                      >
                        <option value="">Choose a collection</option>
                        {listing()
                          .collections.filter((item) => item.workspace === scope())
                          .map((item) => (
                            <option value={item.id}>{item.name}</option>
                          ))}
                      </select>
                    </label>
                    <p>These documents will keep their existing collections.</p>
                    <ul>
                      {selection().map((item) => (
                        <li>
                          {item.name} · {item.format.toUpperCase()}
                          {item.collections.includes(destination()) ? ' · Already included' : ''}
                        </li>
                      ))}
                    </ul>
                  </>
                )}
                {(dialog() === 'create' || dialog() === 'collection') && (
                  <label>
                    Name
                    <input
                      autofocus
                      required
                      maxlength={120}
                      value={name()}
                      onInput={(e) => setName(e.target.value)}
                    />
                  </label>
                )}
                {dialog() === 'create' && (
                  <label>
                    Format
                    <select value={newFormat()} onInput={(e) => setNewFormat(e.target.value)}>
                      <option value="md">Markdown</option>
                      <option value="txt">Plain text</option>
                    </select>
                  </label>
                )}
                {dialog() === 'collection' && (
                  <label>
                    Parent collection
                    <select value={parent()} onInput={(e) => setParent(e.target.value)}>
                      <option value="">Top level</option>
                      {listing()
                        .collections.filter((c) => c.id !== editingCollection())
                        .map((c) => (
                          <option value={c.id}>{c.name}</option>
                        ))}
                    </select>
                  </label>
                )}
                {dialog() === 'transfer' && (
                  <>
                    <p>
                      A copy receives a new identity in the destination. Moving also puts the original in its
                      workspace’s Trash, preserving its history.
                    </p>
                    <label>
                      Destination workspace
                      <select
                        autofocus
                        required
                        value={destination()}
                        onInput={(e) => setDestination(e.target.value)}
                      >
                        <option value="">Choose a workspace</option>
                        {props.workspaces
                          .filter((w) => w.id !== scope() && w.state === 'active')
                          .map((w) => (
                            <option value={w.id}>{w.name}</option>
                          ))}
                      </select>
                    </label>
                    <label class="org-check">
                      <input
                        type="checkbox"
                        checked={moving()}
                        onInput={(e) => setMoving(e.target.checked)}
                      />
                      Move original to Trash after copying
                    </label>
                  </>
                )}
                {dialog() === 'remove' && (
                  <p>This removes the collection and nested collections. Documents stay in the Library.</p>
                )}
                {dialog() === 'trash' && (
                  <p>{selected().length} documents will move to Trash. You can restore them later.</p>
                )}
                <div class="row">
                  <button
                    autofocus={dialog() === 'remove' || dialog() === 'trash'}
                    type="button"
                    class="btn"
                    disabled={busy()}
                    onClick={() => setDialog(null)}
                  >
                    Cancel
                  </button>
                  <button class="btn primary" type="submit" disabled={busy()}>
                    {busy()
                      ? 'Working…'
                      : dialog() === 'trash'
                        ? 'Move to Trash'
                        : dialog() === 'remove'
                          ? 'Remove collection'
                          : dialog() === 'transfer'
                            ? moving()
                              ? 'Move document'
                              : 'Copy document'
                            : 'Save'}
                  </button>
                </div>
              </form>
            </section>
          </div>
        )}
      </section>
    </div>
  );
}
