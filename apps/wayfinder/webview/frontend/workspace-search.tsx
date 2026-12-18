import { createSignal, createMemo, createEffect, on, onCleanup } from 'solid-js';
import { Icon, type Glyph } from './icons';

export type Shortcut = { key: string; alias: string };
export type SearchMode = 'all' | 'pages' | 'references';
export type SearchResult = {
  key: string;
  title: string;
  kind: string;
  icon: Glyph;
  detail?: string;
  status?: string;
  pinnable?: boolean;
  reference?: boolean;
  open: () => void;
  extra?: { label: string; run: () => void };
};
export type SearchControl = {
  open: (mode?: SearchMode) => void;
  close: (restore?: boolean) => boolean;
};

const normalized = (value: string) => value.trim().replace(/\s+/g, ' ').toLocaleLowerCase();

function matchingResults(
  results: SearchResult[],
  shortcuts: Shortcut[],
  query: string,
  kind: string,
  state: string,
  mode: SearchMode,
) {
  const terms = query.split(' ');
  const aliases = new Map(shortcuts.map((shortcut) => [shortcut.key, normalized(shortcut.alias)]));
  return results
    .flatMap((result) => {
      if (
        (kind && result.kind !== kind) ||
        (state && result.status !== state) ||
        (mode === 'pages' && !['Page', 'Settings'].includes(result.kind)) ||
        (mode === 'references' && !result.reference)
      )
        return [];
      const title = normalized(result.title),
        searchable = normalized([result.title, result.kind, result.detail].filter(Boolean).join(' '));
      const alias = aliases.get(result.key);
      if (!query) return [{ result, rank: aliases.has(result.key) ? 0 : result.kind === 'Page' ? 2 : 1 }];
      if (alias === query || title === query) return [{ result, rank: alias === query ? 0 : 1 }];
      if (alias?.startsWith(query) || title.startsWith(query)) return [{ result, rank: 2 }];
      return terms.every((term) => searchable.includes(term)) ? [{ result, rank: 3 }] : [];
    })
    .sort((a, b) => a.rank - b.rank)
    .slice(0, 60)
    .map((item) => item.result);
}

function highlightedTitle(title: string, query: string) {
  if (!query) return title;
  const match = title.toLocaleLowerCase().indexOf(query);
  if (match < 0) return title;
  return (
    <>
      {title.slice(0, match)}
      <mark>{title.slice(match, match + query.length)}</mark>
      {title.slice(match + query.length)}
    </>
  );
}

export function WorkspaceSearch(props: {
  control: (handle: SearchControl | null) => void;
  workspace: string | null;
  records: SearchResult[];
  shortcuts: Shortcut[];
  saveShortcuts: (value: Shortcut[]) => Promise<boolean>;
  attach: (result: SearchResult) => void;
  binding: string | null;
}) {
  const [visible, setVisible] = createSignal(false),
    [query, setQuery] = createSignal(''),
    [kind, setKind] = createSignal(''),
    [mode, setMode] = createSignal<SearchMode>('all');
  const [filters, setFilters] = createSignal(false),
    [status, setStatus] = createSignal('');
  const [selection, setSelection] = createSignal(''),
    [actions, setActions] = createSignal(false),
    [editing, setEditing] = createSignal(false);
  const [alias, setAlias] = createSignal(''),
    [issue, setIssue] = createSignal(''),
    [saving, setSaving] = createSignal(false);
  let field!: HTMLInputElement,
    region!: HTMLDivElement,
    previousFocus: HTMLElement | null = null;
  const matches = createMemo(() =>
    matchingResults(props.records, props.shortcuts, normalized(query()), kind(), status(), mode()),
  );
  const selected = createMemo(() => matches().find((item) => item.key === selection()) || matches()[0]);
  const kinds = createMemo(() => [
    ...new Set(
      props.records.filter((item) => mode() !== 'references' || item.reference).map((item) => item.kind),
    ),
  ]);
  const optionId = (item: SearchResult) => 'search-result-' + item.key;

  function resetAction() {
    setActions(false);
    setEditing(false);
    setIssue('');
  }
  function close(restore = false) {
    if (!visible()) return false;
    setVisible(false);
    setQuery('');
    setSelection('');
    setKind('');
    setStatus('');
    setFilters(false);
    resetAction();
    if (restore) {
      const target = previousFocus;
      if (target?.isConnected && target !== field) target.focus();
      else field?.blur();
    }
    return true;
  }
  function open(next: SearchMode = 'all') {
    if (!visible())
      previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (!visible() || next !== mode()) {
      setKind('');
      setStatus('');
      setFilters(false);
      setSelection('');
      setQuery('');
      resetAction();
    }
    setMode(next);
    setVisible(true);
    field?.focus();
  }
  const bindControl = props.control;
  bindControl({ open, close });
  onCleanup(() => bindControl(null));
  createEffect(
    on(
      () => props.workspace,
      () => {
        setQuery('');
        setSelection('');
        setKind('');
        setStatus('');
        setFilters(false);
        resetAction();
        setVisible(false);
      },
    ),
  );
  createEffect(() => {
    if (!visible()) return;
    const outside = (event: PointerEvent) => {
      if (event.target instanceof Node && !region?.contains(event.target)) close();
    };
    document.addEventListener('pointerdown', outside);
    onCleanup(() => document.removeEventListener('pointerdown', outside));
  });

  function useResult(result: SearchResult, add = mode() === 'references') {
    close();
    if (add) props.attach(result);
    else result.open();
  }
  function searchKeys(event: KeyboardEvent) {
    if (event.isComposing || !['ArrowDown', 'ArrowUp'].includes(event.key)) return;
    event.preventDefault();
    if (!visible()) {
      open(mode());
      return;
    }
    resetAction();
    const index = selected() ? matches().indexOf(selected()) : 0;
    const next =
      matches()[Math.min(matches().length - 1, Math.max(0, index + (event.key === 'ArrowDown' ? 1 : -1)))];
    if (next) {
      setSelection(next.key);
      document.getElementById(optionId(next))?.scrollIntoView({ block: 'nearest' });
    }
  }
  async function updateShortcut(result: SearchResult, remove = false) {
    if (saving()) return;
    const value = normalized(alias()),
      next = props.shortcuts.filter((item) => item.key !== result.key);
    if (!remove && value && next.some((item) => normalized(item.alias) === value)) {
      setIssue('That alias is already in use in this workspace.');
      return;
    }
    if (!remove && next.length >= 48) {
      setIssue('This workspace has 48 shortcuts. Unpin one to add another.');
      return;
    }
    setSaving(true);
    try {
      if (await props.saveShortcuts(remove ? next : [...next, { key: result.key, alias: value }])) {
        setEditing(false);
        setIssue('');
      }
    } finally {
      setSaving(false);
    }
  }

  return (
    <div
      class="workspace-search"
      ref={region}
      onKeyDown={(event) => {
        if (event.key !== 'Escape' || !visible()) return;
        event.preventDefault();
        event.stopPropagation();
        if (editing()) {
          setEditing(false);
          setIssue('');
        } else if (actions()) {
          resetAction();
          field?.focus();
        } else close(true);
      }}
    >
      <form
        class="btn search-trigger search-box"
        role="search"
        onSubmit={(event) => {
          event.preventDefault();
          if (selected()) useResult(selected());
        }}
      >
        <Icon name="search" size="sm" />
        <input
          type="search"
          role="combobox"
          ref={field}
          aria-label="Search workspace"
          placeholder={mode() === 'references' ? 'Find a reference' : 'Search workspace'}
          autocomplete="off"
          aria-expanded={visible()}
          aria-controls={visible() ? 'workspace-search-results' : undefined}
          aria-activedescendant={visible() && selected() ? optionId(selected()) : undefined}
          aria-autocomplete="list"
          aria-keyshortcuts={props.binding?.replace(/^Ctrl\+/, 'Control+')}
          value={query()}
          onFocus={() => {
            if (!visible()) setVisible(true);
          }}
          onClick={() => {
            if (!visible()) open();
          }}
          onInput={(event) => {
            setQuery(event.target.value);
            setSelection('');
            resetAction();
            setVisible(true);
          }}
          onKeyDown={searchKeys}
        />
        {props.binding && <kbd>{props.binding.replaceAll('+', ' + ')}</kbd>}
      </form>
      {visible() && (
        <section class="workspace-search-panel" aria-label="Workspace results">
          <div class="workspace-search-filters" aria-label="Result types">
            {['', ...kinds()].map((group) => (
              <button
                type="button"
                class="btn"
                aria-pressed={kind() === group}
                onClick={() => {
                  setKind(group);
                  setStatus('');
                  setSelection('');
                  resetAction();
                  field?.focus();
                }}
              >
                {group || 'All'}
              </button>
            ))}
            {mode() === 'all' &&
              (!kind() || kind() === 'Task') &&
              props.records.some((item) => item.status) && (
                <button
                  class="btn"
                  type="button"
                  aria-expanded={filters()}
                  onClick={() => {
                    if (filters()) setStatus('');
                    setFilters(!filters());
                  }}
                >
                  Filters
                </button>
              )}
          </div>
          {filters() && (!kind() || kind() === 'Task') && (
            <div class="workspace-search-filters">
              <label class="select-wrap">
                <span class="sr-only">Filter search by task state</span>
                <Icon name="sliders" size="sm" />
                <select
                  value={status()}
                  onInput={(event) => {
                    setStatus(event.target.value);
                    setSelection('');
                    resetAction();
                  }}
                >
                  <option value="">Any task state</option>
                  {[...new Set(props.records.flatMap((item) => (item.status ? [item.status] : [])))].map(
                    (value) => (
                      <option>{value}</option>
                    ),
                  )}
                </select>
              </label>
            </div>
          )}
          <div class="workspace-search-body">
            <div id="workspace-search-results" class="workspace-results" role="listbox" aria-label="Matches">
              {matches().map((item) => (
                <button
                  class="workspace-result"
                  type="button"
                  role="option"
                  id={optionId(item)}
                  data-kind={item.kind}
                  aria-selected={selected()?.key === item.key}
                  onClick={() => {
                    setSelection(item.key);
                    resetAction();
                  }}
                  onDblClick={() => useResult(item)}
                >
                  <span class="tile-icon">
                    <Icon name={item.icon} />
                  </span>
                  <span class="truncate">
                    <strong class="item-name truncate">
                      {highlightedTitle(item.title, normalized(query()))}
                    </strong>
                    <small class="item-sub truncate">
                      {item.kind}
                      {item.detail ? ' · ' + item.detail : ''}
                    </small>
                  </span>
                  {props.shortcuts.some((shortcut) => shortcut.key === item.key) && (
                    <Icon name="pin" size="sm" />
                  )}
                </button>
              ))}
              {!matches().length && <p class="card-empty">No matching results.</p>}
            </div>
            {selected() && (
              <div class="workspace-result-preview">
                <span class="tile-icon">
                  <Icon name={selected().icon} />
                </span>
                <h2>{selected().title}</h2>
                <p class="small">
                  {selected().kind}
                  {selected().detail ? ' · ' + selected().detail : ''}
                </p>
                <div class="row wrap-actions">
                  <button class="btn primary" type="button" onClick={() => useResult(selected())}>
                    {mode() === 'references' ? 'Add to draft' : 'Open'}
                  </button>
                  {mode() !== 'references' &&
                    (selected().reference || selected().pinnable || selected().extra) && (
                      <button
                        class="btn"
                        type="button"
                        aria-pressed={actions()}
                        onClick={() => {
                          if (actions()) resetAction();
                          else setActions(true);
                        }}
                      >
                        Actions
                      </button>
                    )}
                </div>
                {actions() && (
                  <div class="workspace-result-actions">
                    {selected().extra && (
                      <button
                        class="btn"
                        type="button"
                        onClick={() => {
                          const action = selected().extra;
                          close();
                          action?.run();
                        }}
                      >
                        {selected().extra?.label}
                      </button>
                    )}
                    {selected().reference && (
                      <button class="btn" type="button" onClick={() => useResult(selected(), true)}>
                        Add to chat draft
                      </button>
                    )}
                    {selected().pinnable && props.workspace && (
                      <button
                        class="btn"
                        type="button"
                        onClick={() => {
                          setAlias(
                            props.shortcuts.find((shortcut) => shortcut.key === selected().key)?.alias || '',
                          );
                          setIssue('');
                          setEditing(true);
                        }}
                      >
                        {props.shortcuts.some((shortcut) => shortcut.key === selected().key)
                          ? 'Edit shortcut'
                          : 'Save shortcut'}
                      </button>
                    )}
                    {editing() && (
                      <form
                        class="inline-form"
                        onSubmit={(event) => {
                          event.preventDefault();
                          void updateShortcut(selected());
                        }}
                      >
                        <label>
                          Alias (optional)
                          <input
                            value={alias()}
                            maxlength={35}
                            autofocus
                            onInput={(event) => {
                              setAlias(event.target.value);
                              setIssue('');
                            }}
                          />
                        </label>
                        {issue() && (
                          <p role="alert" class="small">
                            {issue()}
                          </p>
                        )}
                        <div class="row wrap-actions">
                          <button type="submit" class="btn primary" disabled={saving()}>
                            Save
                          </button>
                          {props.shortcuts.some((shortcut) => shortcut.key === selected().key) && (
                            <button
                              type="button"
                              class="btn"
                              disabled={saving()}
                              onClick={() => void updateShortcut(selected(), true)}
                            >
                              Unpin
                            </button>
                          )}
                        </div>
                      </form>
                    )}
                  </div>
                )}
              </div>
            )}
          </div>
          <footer class="workspace-search-footer">
            <span aria-live="polite">
              {matches().length} {matches().length === 1 ? 'result' : 'results'}
            </span>
            <span>↑ ↓ Select · Enter {mode() === 'references' ? 'add to draft' : 'open'}</span>
          </footer>
        </section>
      )}
    </div>
  );
}
