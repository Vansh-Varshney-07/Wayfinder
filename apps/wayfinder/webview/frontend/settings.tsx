import { createEffect, createMemo, createSignal, For, type JSX } from 'solid-js';
import { Icon, type Glyph } from './icons';

export type Layout = { sidebar: boolean; inspector: 'side' | 'below'; quickChat: 'compact' | 'expanded' };
export const defaultLayout: Layout = { sidebar: true, inspector: 'side', quickChat: 'compact' };

const categories: { id: string; label: string; icon: Glyph }[] = [
  { id: 'general', label: 'General', icon: 'sliders' },
  { id: 'layout', label: 'Layout', icon: 'panel' },
  { id: 'shortcuts', label: 'Shortcuts', icon: 'search' },
  { id: 'models', label: 'Models', icon: 'chip' },
  { id: 'providers', label: 'Providers', icon: 'link' },
  { id: 'archived', label: 'Archived chats', icon: 'chat' },
];
const index = [
  {
    category: 'general',
    anchor: 'setting-appearance',
    title: 'Appearance',
    terms: 'Windows system light dark themes colors palette swatches',
  },
  {
    category: 'layout',
    anchor: 'setting-layout',
    title: 'Layout',
    terms: 'panel sidebar Activity inspector Quick Chat compact expanded reset',
  },
  {
    category: 'shortcuts',
    anchor: 'setting-keyboard',
    title: 'Keyboard shortcuts',
    terms: 'keys hotkeys rebind keybindings record conflict reset',
  },
  {
    category: 'models',
    anchor: 'setting-model',
    title: 'Default model',
    terms: 'AI preferred chat model favorites',
  },
  {
    category: 'providers',
    anchor: 'setting-provider',
    title: 'Provider setup',
    terms: 'API key model account endpoint Ollama NVIDIA',
  },
  {
    category: 'providers',
    anchor: 'setting-nvidia',
    title: 'NVIDIA permission',
    terms: 'workspace approve access remote models Iron Web memory',
  },
  {
    category: 'archived',
    anchor: 'setting-archived',
    title: 'Archived chats',
    terms: 'restore conversations history',
  },
  { route: 'customize', title: 'Customize Home', terms: 'dashboard cards order visible' },
  { route: 'workspaces', title: 'Workspaces', terms: 'active workspace projects switch create' },
  { route: 'connections', title: 'Connections', terms: 'integrations Google Gmail account verification' },
  { route: 'browser', title: 'Browser Sessions', terms: 'browser profiles' },
  { route: 'data', title: 'Data', terms: 'storage local records' },
  { route: 'security', title: 'Security', terms: 'permissions access approvals' },
];

export function SettingsFrame(props: {
  category: string;
  choose: (value: string) => void;
  navigate: (route: string) => void;
  editedCategories: string[];
  children: JSX.Element;
}) {
  const [query, setQuery] = createSignal(''),
    [active, setActive] = createSignal(0),
    [pendingFocus, setPendingFocus] = createSignal('');
  const [editedOnly, setEditedOnly] = createSignal(false);
  const text = () => query().trim().toLowerCase();
  const searching = () => !!text() || editedOnly();
  const results = createMemo(() =>
    searching()
      ? index.filter(
          (item) =>
            (!editedOnly() || (item.category && props.editedCategories.includes(item.category))) &&
            text()
              .split(/\s+/)
              .every((word) => `${item.title} ${item.terms}`.toLowerCase().includes(word)),
        )
      : [],
  );
  createEffect(() => {
    if (!pendingFocus()) return;
    const control = document.getElementById(pendingFocus());
    if (control) {
      control.focus({ preventScroll: true });
      control.scrollIntoView({ block: 'nearest' });
    }
    setPendingFocus('');
  });
  function open(result: (typeof index)[number]) {
    setQuery('');
    setActive(0);
    setEditedOnly(false);
    if (result.route) {
      props.navigate(result.route);
      return;
    }
    if (result.category && result.anchor) {
      props.choose(result.category);
      setPendingFocus(result.anchor);
    }
  }
  return (
    <div class="page settings-wrap settings-workspace">
      <div class="settings-head">
        <h1>Settings</h1>
      </div>
      <div class="settings-search-wrap">
        <div class="row settings-search-tools">
          <label class="dialog-search">
            <Icon name="search" size="sm" />
            <span class="sr-only">Search settings</span>
            <input
              type="search"
              placeholder="Search settings"
              value={query()}
              onInput={(event) => {
                setQuery(event.currentTarget.value);
                setActive(0);
              }}
              onKeyDown={(event) => {
                if (!searching()) return;
                if (event.key === 'Escape') {
                  event.preventDefault();
                  setQuery('');
                  setEditedOnly(false);
                  return;
                }
                if (event.key === 'Enter' && results()[active()]) {
                  event.preventDefault();
                  open(results()[active()]);
                  return;
                }
                if (results().length && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
                  event.preventDefault();
                  setActive(
                    (active() + results().length + (event.key === 'ArrowDown' ? 1 : -1)) % results().length,
                  );
                }
              }}
            />
          </label>
          <button
            class="btn"
            type="button"
            aria-pressed={editedOnly()}
            onClick={() => {
              setEditedOnly(!editedOnly());
              setActive(0);
            }}
          >
            Edited
          </button>
        </div>
        {searching() && (
          <div class="settings-results" aria-label="Matching settings">
            <span class="sr-only" role="status">
              {results().length} matches
              {results()[active()] ? `. ${results()[active()].title} selected.` : ''}
            </span>
            <For
              each={results()}
              fallback={
                <p class="card-empty">
                  {editedOnly() ? 'No edited settings match.' : 'No settings match that search.'}
                </p>
              }
            >
              {(result, position) => (
                <button
                  type="button"
                  class="action-row"
                  data-current={active() === position()}
                  onMouseEnter={() => setActive(position())}
                  onClick={() => open(result)}
                >
                  <span>
                    <strong>{result.title}</strong>
                    <small>
                      {result.route
                        ? 'Opens its own page'
                        : categories.find((item) => item.id === result.category)?.label}
                    </small>
                  </span>
                  <Icon name="right" size="sm" />
                </button>
              )}
            </For>
          </div>
        )}
      </div>
      <div class="settings-columns">
        <nav class="settings-categories" aria-label="Settings categories">
          {categories.map((item) => (
            <button
              class="btn"
              type="button"
              aria-current={props.category === item.id ? 'page' : undefined}
              onClick={() => {
                setQuery('');
                setEditedOnly(false);
                props.choose(item.id);
              }}
            >
              <Icon name={item.icon} size="sm" />
              {item.label}
            </button>
          ))}
        </nav>
        <div class="settings-content">{props.children}</div>
      </div>
    </div>
  );
}

export function LayoutSettings(props: { value: Layout; busy: boolean; save: (next: Layout) => void }) {
  const [reset, setReset] = createSignal(false);
  // A failed save leaves the committed props unchanged. Restore the native
  // controls so they cannot display an option that Rust rejected.
  function saveSidebar(input: HTMLInputElement) {
    const sidebar = input.checked;
    input.checked = props.value.sidebar;
    props.save({ ...props.value, sidebar });
  }
  function saveSelection(field: 'inspector' | 'quickChat', select: HTMLSelectElement) {
    const next = select.value;
    select.value = props.value[field];
    props.save(
      field === 'inspector'
        ? { ...props.value, inspector: next === 'below' ? 'below' : 'side' }
        : { ...props.value, quickChat: next === 'expanded' ? 'expanded' : 'compact' },
    );
  }
  const changed = () =>
    (['sidebar', 'inspector', 'quickChat'] as const).some((key) => props.value[key] !== defaultLayout[key]);
  return (
    <section class="settings-section" aria-labelledby="setting-layout">
      <h2 id="setting-layout" tabIndex={-1}>
        Layout
      </h2>
      <div class="setting">
        <div>
          <strong>Main sidebar</strong>
          <p>Show the app navigation labels.</p>
        </div>
        <label class="row">
          <input
            type="checkbox"
            checked={props.value.sidebar}
            disabled={props.busy}
            onChange={(event) => saveSidebar(event.currentTarget)}
          />{' '}
          Show sidebar
        </label>
      </div>
      <div class="setting">
        <div>
          <strong>Activity inspector</strong>
          <p>Compact windows place the inspector below the list.</p>
        </div>
        <select
          aria-label="Activity inspector"
          value={props.value.inspector}
          disabled={props.busy}
          onChange={(event) => saveSelection('inspector', event.currentTarget)}
        >
          <option value="side">Beside the list</option>
          <option value="below">Below the list</option>
        </select>
      </div>
      <div class="setting">
        <div>
          <strong>Quick Chat size</strong>
          <p>Remember the last size when Quick Chat opens.</p>
        </div>
        <select
          aria-label="Quick Chat size"
          value={props.value.quickChat}
          disabled={props.busy}
          onChange={(event) => saveSelection('quickChat', event.currentTarget)}
        >
          <option value="compact">Compact</option>
          <option value="expanded">Expanded</option>
        </select>
      </div>
      <button
        class="btn"
        type="button"
        disabled={props.busy || !changed()}
        aria-expanded={reset()}
        onClick={() => setReset(!reset())}
      >
        Reset layout
      </button>
      {reset() && (
        <div class="layout-reset">
          <p>Restore sidebar labels, the side inspector, and compact Quick Chat.</p>
          <div class="row">
            <button class="btn" type="button" onClick={() => setReset(false)}>
              Cancel
            </button>
            <button
              class="btn primary"
              type="button"
              onClick={() => {
                props.save(defaultLayout);
                setReset(false);
              }}
            >
              Restore defaults
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
