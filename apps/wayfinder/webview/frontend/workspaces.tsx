import { createEffect, createMemo, createSignal, on } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import { Icon } from './icons';
import './organisation.css';

export type Workspace = {
  id: string;
  name: string;
  state: string;
  description: string;
  icon: string;
  pinned: boolean;
  active: boolean;
  opened: number | null;
  section: string;
  revision: number;
  task_count: number;
  document_count: number;
  recent_activity: number | null;
};
type RecordItem = {
  id: string;
  title?: string;
  summary?: string;
  state?: string;
  stage?: string;
  at?: number;
  created?: number;
};
type Detail = {
  workspace: Workspace;
  tasks: RecordItem[];
  conversations: RecordItem[];
  events: RecordItem[];
  documents: { items: { id: string; name: string; format: string; updated: number }[] };
};
type Reply = { workspaces: Workspace[]; detail: Detail | null };
const sections = ['overview', 'tasks', 'files', 'activity', 'conversations', 'settings'];
const title = (value: string) => value[0].toUpperCase() + value.slice(1);
const api = (request: Record<string, unknown>) => invoke<Reply>('workspace_command', { request });

export function WorkspacesPage(props: {
  workspaces: Workspace[];
  active: string | null;
  requested: string;
  visible: boolean;
  activate: (id: string) => Promise<void>;
  create: () => void;
  changed: () => Promise<void>;
  openDocument: (workspace: string, id: string) => void;
  openTask: (workspace: string, id: string) => void;
  openConversation: (workspace: string, id: string) => void;
}) {
  const [detail, setDetail] = createSignal<Detail | null>(null),
    [view, setView] = createSignal('all'),
    [search, setSearch] = createSignal(''),
    [sort, setSort] = createSignal('recent'),
    [busy, setBusy] = createSignal(false),
    [error, setError] = createSignal(''),
    [notice, setNotice] = createSignal('');
  const [name, setName] = createSignal(''),
    [description, setDescription] = createSignal(''),
    [icon, setIcon] = createSignal('folder'),
    [pinned, setPinned] = createSignal(false),
    [archive, setArchive] = createSignal(false),
    [replacement, setReplacement] = createSignal('');
  let version = 0,
    anchor: HTMLButtonElement | undefined;
  const settingsDrafts: Record<
    string,
    { revision: number; name: string; description: string; icon: string; pinned: boolean }
  > = {};
  const [baseRevision, setBaseRevision] = createSignal(1);
  function changeSettings(
    value: Partial<{ name: string; description: string; icon: string; pinned: boolean }>,
  ) {
    if (!detail()) return;
    const next = {
      revision: baseRevision(),
      name: name(),
      description: description(),
      icon: icon(),
      pinned: pinned(),
      ...value,
    };
    settingsDrafts[detail()!.workspace.id] = next;
    setName(next.name);
    setDescription(next.description);
    setIcon(next.icon);
    setPinned(next.pinned);
  }
  async function open(id: string, section: string | null = null) {
    const n = ++version;
    setError('');
    setBusy(true);
    try {
      const reply = await api({ action: 'open', id, section });
      if (n === version && reply.detail) {
        setDetail(reply.detail);
        const w = reply.detail.workspace;
        const draft = settingsDrafts[w.id] || w;
        setBaseRevision(draft.revision);
        setName(draft.name);
        setDescription(draft.description);
        setIcon(draft.icon);
        setPinned(draft.pinned);
      }
    } catch (e) {
      if (n === version) setError(String(e));
    } finally {
      if (n === version) setBusy(false);
    }
  }
  createEffect(
    on(
      () => props.requested,
      (id) => {
        if (id) void open(id);
      },
    ),
  );
  createEffect(
    on(
      () => props.visible,
      (shown) => {
        if (shown) void props.changed();
      },
    ),
  );
  async function run(request: Record<string, unknown>) {
    if (busy()) return false;
    const n = ++version;
    setError('');
    setBusy(true);
    try {
      const reply = await api(request);
      if (n === version && reply.detail) {
        setDetail(reply.detail);
        if (request.action === 'update') {
          delete settingsDrafts[reply.detail.workspace.id];
          setBaseRevision(reply.detail.workspace.revision);
        }
      }
      await props.changed();
      return n === version;
    } catch (e) {
      if (n === version) setError(String(e));
      return false;
    } finally {
      if (n === version) setBusy(false);
    }
  }
  function back() {
    version++;
    setBusy(false);
    setDetail(null);
    setError('');
    setNotice('');
    queueMicrotask(() => anchor?.focus());
  }
  const w = createMemo(() => detail()?.workspace),
    section = createMemo(() => w()?.section || 'overview');
  const list = createMemo(() =>
    props.workspaces
      .filter(
        (w) =>
          (view() === 'archived' ? w.state === 'archived' : w.state === 'active') &&
          (view() !== 'pinned' || w.pinned) &&
          (view() !== 'recent' || w.opened !== null) &&
          `${w.name} ${w.description}`.toLocaleLowerCase().includes(search().toLocaleLowerCase()),
      )
      .sort((a, b) =>
        sort() === 'name'
          ? a.name.localeCompare(b.name)
          : (b.opened || b.recent_activity || 0) - (a.opened || a.recent_activity || 0),
      ),
  );
  function records(items: RecordItem[], kind: 'tasks' | 'conversations' | 'activity') {
    return items.length ? (
      <div class="org-records">
        {items.map((item) => (
          <div class="org-record">
            {kind === 'activity' ? (
              <div>
                <strong>{item.summary}</strong>
                <p class="small">{item.at ? new Date(item.at).toLocaleString() : ''}</p>
              </div>
            ) : (
              <button
                class="action-row"
                disabled={w()?.id !== props.active}
                title={w()?.id !== props.active ? 'Activate this workspace to open it here' : undefined}
                onClick={() =>
                  w() &&
                  (kind === 'tasks'
                    ? props.openTask(w()!.id, item.id)
                    : props.openConversation(w()!.id, item.id))
                }
              >
                <Icon name={kind === 'tasks' ? 'activity' : 'chat'} size="sm" />
                <span>
                  <strong>{item.title}</strong>
                  <small>{item.stage || item.state?.replaceAll('_', ' ')}</small>
                </span>
                <Icon name="right" size="sm" />
              </button>
            )}
          </div>
        ))}
      </div>
    ) : (
      <div class="org-empty">
        <h3>
          {kind === 'tasks'
            ? 'No tasks yet'
            : kind === 'conversations'
              ? 'No conversations yet'
              : 'No activity yet'}
        </h3>
        <p>
          {kind === 'tasks'
            ? 'Tasks created in this workspace will appear here.'
            : kind === 'conversations'
              ? 'Your workspace conversations will appear here.'
              : 'Workspace events will be recorded here.'}
        </p>
      </div>
    );
  }
  return (
    <div class="page workspace-page">
      <header class="page-heading">
        <div>
          <div class="org-breadcrumb">
            {w() ? (
              <button class="text-button" onClick={back}>
                Workspaces / {w()!.name}
              </button>
            ) : (
              'Your work, organised'
            )}
          </div>
          <h1>{w() ? w()!.name : 'Workspaces'}</h1>
          <p class="small">
            {w()
              ? w()!.description || 'Keep your work and its context together.'
              : 'Separate contexts. A familiar place for every project.'}
          </p>
        </div>
        <div class="row">
          {w() ? (
            <>
              <button class="btn" onClick={back}>
                All workspaces
              </button>
              {w()!.state === 'active' && w()!.id !== props.active && (
                <button class="btn primary" disabled={busy()} onClick={() => void props.activate(w()!.id)}>
                  Activate workspace
                </button>
              )}
              {w()!.id === props.active && <span class="org-badge">Active workspace</span>}
            </>
          ) : (
            <button class="btn primary" onClick={props.create}>
              <Icon name="plus" size="sm" />
              New workspace
            </button>
          )}
        </div>
      </header>
      {error() && (
        <p class="org-error" role="alert">
          {error()}
        </p>
      )}
      {notice() && (
        <p class="org-notice" role="status">
          {notice()}
        </p>
      )}
      {!w() ? (
        <>
          <div class="org-filters">
            <div class="org-tabs" aria-label="Workspace views">
              {['pinned', 'recent', 'all', 'archived'].map((id) => (
                <button class="btn" aria-pressed={view() === id} onClick={() => setView(id)}>
                  {title(id)}
                </button>
              ))}
            </div>
            <label class="org-search">
              <Icon name="search" size="sm" />
              <input
                aria-label="Search workspaces"
                value={search()}
                onInput={(e) => setSearch(e.target.value)}
                placeholder="Find a workspace…"
              />
            </label>
            <select aria-label="Sort workspaces" value={sort()} onInput={(e) => setSort(e.target.value)}>
              <option value="recent">Recently opened</option>
              <option value="name">Name</option>
            </select>
          </div>
          <div class="workspace-grid">
            {list().map((item, index) => (
              <article class="workspace-card">
                <div class="workspace-card-top">
                  <span class="workspace-symbol">
                    <Icon
                      name={item.icon === 'home' ? 'home' : item.icon === 'code' ? 'terminal' : 'folder'}
                    />
                  </span>
                  <button
                    class="icon-btn ghost"
                    aria-label={`${item.pinned ? 'Unpin' : 'Pin'} ${item.name}`}
                    aria-pressed={item.pinned}
                    disabled={busy()}
                    onClick={() => void run({ action: 'pin', id: item.id, pinned: !item.pinned })}
                  >
                    <Icon name="pin" size="sm" />
                  </button>
                </div>
                <button
                  class="workspace-card-open"
                  ref={(node) => {
                    if (index === 0) anchor = node;
                  }}
                  onClick={() => void open(item.id)}
                >
                  <h2>{item.name}</h2>
                  <p>{item.description || 'A place for your work.'}</p>
                  <span class="small">
                    {item.document_count} documents · {item.task_count} unfinished tasks
                  </span>
                </button>
                <footer>
                  {item.active ? (
                    <span class="org-badge">Active</span>
                  ) : (
                    <span class="small">
                      {item.state === 'archived'
                        ? 'Archived'
                        : item.opened
                          ? `Opened ${new Date(item.opened).toLocaleDateString()}`
                          : 'Ready to explore'}
                    </span>
                  )}
                  <button class="text-button" onClick={() => void open(item.id)}>
                    Open <Icon name="right" size="sm" />
                  </button>
                </footer>
              </article>
            ))}
          </div>
          {!list().length && (
            <div class="org-empty">
              <Icon name="folder" />
              <h2>
                {search()
                  ? 'No matching workspaces'
                  : view() === 'pinned'
                    ? 'Your important work, close by'
                    : view() === 'archived'
                      ? 'No archived workspaces'
                      : 'Start with a workspace'}
              </h2>
              <p>
                {view() === 'pinned'
                  ? 'Pin a workspace to keep it here.'
                  : 'Create a workspace to give your documents, tasks and conversations a home.'}
              </p>
            </div>
          )}
        </>
      ) : (
        <>
          <nav class="org-tabs workspace-sections" aria-label="Workspace sections">
            {sections.map((id) => (
              <button
                class="btn"
                aria-current={section() === id ? 'page' : undefined}
                disabled={busy()}
                onClick={() => void open(w()!.id, id)}
              >
                {title(id)}
              </button>
            ))}
          </nav>
          {w()!.id !== props.active && (
            <p class="org-notice">
              You are browsing {w()!.name}.{' '}
              {w()!.state === 'archived'
                ? 'Restore it before activating.'
                : 'Activate this workspace to work in it.'}
            </p>
          )}
          {section() === 'overview' ? (
            <>
              <div class="workspace-summary">
                <button class="settings-section" onClick={() => void open(w()!.id, 'files')}>
                  <Icon name="file" />
                  <strong>{w()!.document_count}</strong>
                  <span>Documents</span>
                </button>
                <button class="settings-section" onClick={() => void open(w()!.id, 'tasks')}>
                  <Icon name="activity" />
                  <strong>{w()!.task_count}</strong>
                  <span>Unfinished tasks</span>
                </button>
                <button class="settings-section" onClick={() => void open(w()!.id, 'conversations')}>
                  <Icon name="chat" />
                  <strong>{detail()!.conversations.length}</strong>
                  <span>Conversations</span>
                </button>
              </div>
              <section class="settings-section">
                <div class="page-heading">
                  <h2>Recent activity</h2>
                  <button class="text-button" onClick={() => void open(w()!.id, 'activity')}>
                    View all
                  </button>
                </div>
                {records(detail()!.events.slice(0, 5), 'activity')}
              </section>
            </>
          ) : section() === 'files' ? (
            <section>
              <div class="page-heading">
                <h2>Workspace documents</h2>
              </div>
              <div class="document-grid">
                {detail()!.documents.items.map((item) => (
                  <button
                    class="document-card workspace-file"
                    onClick={() => props.openDocument(w()!.id, item.id)}
                  >
                    <Icon name="file" />
                    <strong>{item.name}</strong>
                    <small>
                      {item.format.toUpperCase()} · {new Date(item.updated).toLocaleDateString()}
                    </small>
                  </button>
                ))}
              </div>
              {!detail()!.documents.items.length && (
                <div class="org-empty">
                  <h2>No documents yet</h2>
                  <p>Create or import documents in Library after activating this workspace.</p>
                </div>
              )}
            </section>
          ) : section() === 'tasks' ? (
            records(detail()!.tasks, 'tasks')
          ) : section() === 'conversations' ? (
            records(detail()!.conversations, 'conversations')
          ) : section() === 'activity' ? (
            records(detail()!.events, 'activity')
          ) : (
            <form
              class="settings-section workspace-settings"
              onSubmit={async (e) => {
                e.preventDefault();
                if (
                  await run({
                    action: 'update',
                    id: w()!.id,
                    revision: baseRevision(),
                    name: name(),
                    description: description(),
                    icon: icon(),
                    pinned: pinned(),
                  })
                )
                  setNotice('Workspace settings saved.');
              }}
            >
              <h2>Workspace settings</h2>
              <label>
                Name
                <input
                  required
                  maxlength={48}
                  value={name()}
                  onInput={(e) => changeSettings({ name: e.target.value })}
                />
              </label>
              <label>
                Description
                <textarea
                  maxlength={2000}
                  rows={3}
                  value={description()}
                  onInput={(e) => changeSettings({ description: e.target.value })}
                />
              </label>
              <label>
                Icon
                <select value={icon()} onInput={(e) => changeSettings({ icon: e.target.value })}>
                  {['folder', 'book', 'briefcase', 'code', 'research', 'home'].map((id) => (
                    <option value={id}>{title(id)}</option>
                  ))}
                </select>
              </label>
              <label class="org-check">
                <input
                  type="checkbox"
                  checked={pinned()}
                  onInput={(e) => changeSettings({ pinned: e.target.checked })}
                />
                Pin workspace
              </label>
              <div class="row">
                <button class="btn primary" disabled={busy()}>
                  Save settings
                </button>
                <button
                  class="btn"
                  type="button"
                  disabled={busy()}
                  onClick={() => {
                    delete settingsDrafts[w()!.id];
                    void open(w()!.id, 'settings');
                  }}
                >
                  Reload settings
                </button>
              </div>
              <div class="org-danger">
                <h3>{w()!.state === 'archived' ? 'Restore workspace' : 'Archive workspace'}</h3>
                <p>
                  Documents and history are preserved. Unfinished tasks must be resolved before archiving.
                </p>
                <button
                  type="button"
                  class="btn"
                  disabled={busy()}
                  onClick={() =>
                    w()!.state === 'archived'
                      ? void run({ action: 'restore', id: w()!.id })
                      : (setReplacement(''), setArchive(true))
                  }
                >
                  {w()!.state === 'archived' ? 'Restore workspace' : 'Archive workspace…'}
                </button>
              </div>
            </form>
          )}
        </>
      )}
      {archive() && w() && (
        <div class="org-dialog-backdrop">
          <section
            class="org-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="archive-title"
            onKeyDown={(e) => {
              if (e.key === 'Escape' && !busy()) setArchive(false);
              if (e.key === 'Tab') {
                const nodes = e.currentTarget.querySelectorAll<HTMLElement>('button:not(:disabled),select');
                if (e.shiftKey && document.activeElement === nodes[0]) {
                  e.preventDefault();
                  nodes[nodes.length - 1]?.focus();
                } else if (!e.shiftKey && document.activeElement === nodes[nodes.length - 1]) {
                  e.preventDefault();
                  nodes[0]?.focus();
                }
              }
            }}
          >
            <h2 id="archive-title">Archive {w()!.name}?</h2>
            <p>Your documents and workspace history will remain available in Archived.</p>
            {error() && (
              <p class="org-error" role="alert">
                {error()}
              </p>
            )}
            {w()!.id === props.active && (
              <label>
                Replacement active workspace
                <select autofocus value={replacement()} onInput={(e) => setReplacement(e.target.value)}>
                  <option value="">Choose a workspace</option>
                  {props.workspaces
                    .filter((other) => other.id !== w()!.id && other.state === 'active')
                    .map((other) => (
                      <option value={other.id}>{other.name}</option>
                    ))}
                </select>
              </label>
            )}
            <div class="row">
              <button
                autofocus={w()!.id !== props.active}
                class="btn"
                disabled={busy()}
                onClick={() => setArchive(false)}
              >
                Cancel
              </button>
              <button
                class="btn primary"
                disabled={busy() || (w()!.id === props.active && !replacement())}
                onClick={async () => {
                  if (await run({ action: 'archive', id: w()!.id, replacement: replacement() || null })) {
                    setArchive(false);
                    setNotice('Workspace archived.');
                  }
                }}
              >
                Archive workspace
              </button>
            </div>
          </section>
        </div>
      )}
    </div>
  );
}
