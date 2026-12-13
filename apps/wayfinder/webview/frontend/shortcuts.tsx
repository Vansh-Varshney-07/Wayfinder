import { createMemo, createSignal, For, onMount, Show } from 'solid-js';
import catalog from '../../keyboard-commands.json';
import { Icon } from './icons';

export const commands = catalog.commands;
export type ShortcutState = { revision: number; overrides: Record<string, string | null> };
export type ShortcutEdit = { command: string } & (
  | { action: 'bind'; binding: string; replace?: string }
  | { action: 'reset'; replace?: string }
  | { action: 'remove' }
);
export const defaultShortcuts: ShortcutState = { revision: 0, overrides: {} };
export function bindingFor(state: ShortcutState, id: string) {
  return Object.hasOwn(state.overrides, id)
    ? state.overrides[id]
    : (commands.find((command) => command.id === id)?.binding ?? null);
}
export function keyLabel(binding: string | null) {
  return binding?.replaceAll('+', ' + ');
}
export function ariaKeys(binding: string | null) {
  return binding?.replace(/^Ctrl\+/, 'Control+');
}
export function pressedBinding(event: KeyboardEvent) {
  if (
    event.isComposing ||
    event.repeat ||
    event.getModifierState('AltGraph') ||
    ['Control', 'Alt', 'Shift', 'Meta', 'AltGraph', 'Dead', 'Process', 'Unidentified'].includes(event.key)
  )
    return null;
  return [
    event.ctrlKey && 'Ctrl',
    event.metaKey && 'Win',
    event.altKey && 'Alt',
    event.shiftKey && 'Shift',
    event.key.toUpperCase(),
  ]
    .filter(Boolean)
    .join('+');
}
export function bindingProblem(binding: string) {
  if (catalog.reserved.includes(binding))
    return 'That combination is reserved for text editing, Windows, or the webview.';
  if (!/^Ctrl\+(Alt\+)?(Shift\+)?[A-Z0-9,.]$/.test(binding))
    return 'Use Ctrl with a letter, number, comma, or period. Shift and Alt are optional.';
  return '';
}

type Command = (typeof commands)[number];
type Mode = 'bind' | 'reset' | 'remove';
type Editing = { command: Command; mode: Mode; origin: HTMLButtonElement };

function Keycaps(props: { binding: string | null }) {
  return (
    <Show when={props.binding} keyed fallback={<span class="muted">Unassigned</span>}>
      {(binding) => (
        <span class="keycaps" aria-label={keyLabel(binding)}>
          {binding.split('+').map((key) => (
            <kbd>{key}</kbd>
          ))}
        </span>
      )}
    </Show>
  );
}

function EditShortcut(props: {
  editing: Editing;
  state: ShortcutState;
  apply: (edit: ShortcutEdit, revision: number) => Promise<void>;
  close: (saved: boolean) => void;
}) {
  const { command, mode } = props.editing;
  const [candidate, setCandidate] = createSignal(mode === 'reset' ? command.binding : '');
  const [recording, record] = createSignal(mode === 'bind');
  const [busy, setBusy] = createSignal(false),
    [error, setError] = createSignal('');
  let dialog!: HTMLDialogElement;
  let recorder: HTMLButtonElement | undefined;
  const collision = createMemo(() =>
    commands.find((other) => other.id !== command.id && bindingFor(props.state, other.id) === candidate()),
  );
  const problem = () => (candidate() ? bindingProblem(candidate()) : '');
  onMount(() => {
    dialog.showModal();
    if (mode === 'bind') recorder?.focus();
  });
  function capture(event: KeyboardEvent) {
    if (
      !recording() ||
      ['Escape', 'Tab'].includes(event.key) ||
      (!event.ctrlKey && ['Enter', ' '].includes(event.key))
    )
      return;
    const binding = pressedBinding(event);
    if (!binding) return;
    event.preventDefault();
    event.stopPropagation();
    setCandidate(binding);
    setError('');
    record(false);
  }
  async function save() {
    const edit: ShortcutEdit =
      mode === 'remove'
        ? { action: 'remove', command: command.id }
        : mode === 'reset'
          ? { action: 'reset', command: command.id, replace: collision()?.id }
          : { action: 'bind', command: command.id, binding: candidate(), replace: collision()?.id };
    setBusy(true);
    setError('');
    try {
      await props.apply(edit, props.state.revision);
      props.close(true);
    } catch (reason) {
      setError(String(reason));
      setBusy(false);
    }
  }
  return (
    <dialog
      ref={dialog}
      class="shortcut-dialog"
      aria-labelledby="shortcut-title"
      onKeyDown={capture}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy()) props.close(false);
      }}
    >
      <h2 id="shortcut-title">
        {mode === 'reset' ? 'Reset' : mode === 'remove' ? 'Remove shortcut for' : 'Edit'} {command.title}
      </h2>
      <p>
        {mode === 'remove'
          ? 'The command will still be available from its button.'
          : recording()
            ? 'Press the keys together.'
            : mode === 'reset'
              ? 'Review the default shortcut.'
              : 'Review the new shortcut.'}
      </p>
      {mode === 'bind' && (
        <button
          class="btn"
          type="button"
          ref={recorder}
          disabled={busy()}
          aria-pressed={recording()}
          onClick={() => {
            setCandidate('');
            setError('');
            record(true);
          }}
        >
          Record shortcut
        </button>
      )}
      {mode !== 'remove' && (
        <div class="shortcut-candidate" aria-live="polite">
          {candidate() ? <Keycaps binding={candidate()} /> : <span>Waiting for keys</span>}
        </div>
      )}
      {problem() ? (
        <p class="shortcut-warning" role="status">
          {problem()}
        </p>
      ) : (
        collision() && (
          <p class="shortcut-warning" role="status">
            <strong>{collision()?.title}</strong> uses {keyLabel(candidate())} in Wayfinder. Replacing it
            leaves that command unassigned. Its button still works.
          </p>
        )
      )}
      {error() && (
        <p role="alert" class="shortcut-warning">
          {error()}
        </p>
      )}
      <div class="row shortcut-dialog-actions">
        <button class="btn" disabled={busy()} onClick={() => props.close(false)} type="button">
          Cancel
        </button>
        <button
          class="btn primary"
          disabled={busy() || (mode !== 'remove' && (!candidate() || !!problem()))}
          onClick={() => void save()}
          type="button"
        >
          {busy()
            ? 'Saving…'
            : mode === 'remove'
              ? 'Remove shortcut'
              : collision()
                ? 'Save and replace'
                : mode === 'reset'
                  ? 'Reset to default'
                  : 'Save shortcut'}
        </button>
      </div>
    </dialog>
  );
}

export function ShortcutEditor(props: {
  state: ShortcutState;
  apply: (edit: ShortcutEdit, revision: number) => Promise<void>;
}) {
  const [query, setQuery] = createSignal(''),
    [recordSearch, setRecordSearch] = createSignal(false),
    [filter, setFilter] = createSignal('all');
  const [editing, setEditing] = createSignal<Editing | null>(null),
    [status, setStatus] = createSignal('');
  let queryInput!: HTMLInputElement;
  const normalized = (text: string) =>
    text
      .trim()
      .toLowerCase()
      .replace(/\s*\+\s*/g, '+');
  const shown = createMemo(() =>
    commands.filter((command) => {
      const binding = bindingFor(props.state, command.id),
        edited = Object.hasOwn(props.state.overrides, command.id);
      return (
        (filter() === 'all' ||
          (filter() === 'edited' && edited) ||
          (filter() === 'unassigned' && !binding)) &&
        normalized(`${command.title} ${command.description} ${binding ?? ''}`).includes(normalized(query()))
      );
    }),
  );
  function close(saved: boolean) {
    const edit = editing();
    if (!edit) return;
    const { origin, command } = edit;
    setEditing(null);
    if (saved) setStatus(`${command.title} shortcut updated.`);
    requestAnimationFrame(() => {
      const next = origin.isConnected ? origin : document.getElementById(`edit-shortcut-${command.id}`);
      (next || queryInput)?.focus();
    });
  }
  return (
    <section class="settings-section shortcut-editor" aria-labelledby="setting-keyboard">
      <h2 id="setting-keyboard" tabIndex={-1}>
        Keyboard shortcuts
      </h2>
      <p>In Wayfinder while its window is focused. Changes apply to every workspace.</p>
      <div class="shortcut-tools row">
        <label class="dialog-search">
          <Icon name="search" size="sm" />
          <span class="sr-only">Find shortcuts</span>
          <input
            ref={queryInput}
            type="search"
            value={query()}
            onInput={(event) => setQuery(event.currentTarget.value)}
            placeholder="Find a command or key"
          />
        </label>
        <button
          class="btn"
          type="button"
          aria-pressed={recordSearch()}
          onBlur={() => setRecordSearch(false)}
          onClick={() => setRecordSearch(!recordSearch())}
          onKeyDown={(event) => {
            if (!recordSearch()) return;
            if (event.key === 'Escape') {
              event.preventDefault();
              setRecordSearch(false);
              return;
            }
            if (['Tab', 'Enter', ' '].includes(event.key)) return;
            const binding = pressedBinding(event);
            if (!binding) return;
            event.preventDefault();
            event.stopPropagation();
            setQuery(binding);
            setFilter('all');
            setRecordSearch(false);
            queryInput?.focus();
          }}
        >
          {recordSearch() ? 'Press a shortcut…' : 'Record keys'}
        </button>
        <select
          aria-label="Filter shortcuts"
          value={filter()}
          onChange={(event) => setFilter(event.currentTarget.value)}
        >
          <option value="all">All shortcuts</option>
          <option value="edited">Edited</option>
          <option value="unassigned">Unassigned</option>
        </select>
      </div>
      <div class="shortcut-table-wrap">
        <table class="shortcut-table">
          <thead>
            <tr>
              <th>Command</th>
              <th>Keys</th>
              <th>Source</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            <For each={shown()}>
              {(command) => {
                const binding = () => bindingFor(props.state, command.id),
                  edited = () => Object.hasOwn(props.state.overrides, command.id);
                return (
                  <tr>
                    <th scope="row">
                      {command.title}
                      <small>{command.description}</small>
                    </th>
                    <td>
                      <Keycaps binding={binding()} />
                    </td>
                    <td>{edited() ? 'Custom' : 'Default'}</td>
                    <td>
                      <div class="row shortcut-actions">
                        <button
                          class="btn"
                          id={`edit-shortcut-${command.id}`}
                          aria-label={`Edit shortcut for ${command.title}`}
                          onClick={(event) =>
                            setEditing({ command, mode: 'bind', origin: event.currentTarget })
                          }
                        >
                          Edit
                        </button>
                        {edited() && (
                          <button
                            class="btn ghost"
                            aria-label={`Reset shortcut for ${command.title}`}
                            onClick={(event) =>
                              setEditing({ command, mode: 'reset', origin: event.currentTarget })
                            }
                          >
                            Reset
                          </button>
                        )}
                        {binding() && (
                          <button
                            class="btn ghost"
                            aria-label={`Remove shortcut for ${command.title}`}
                            onClick={(event) =>
                              setEditing({ command, mode: 'remove', origin: event.currentTarget })
                            }
                          >
                            Remove
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                );
              }}
            </For>
          </tbody>
        </table>
      </div>
      {!shown().length && <p class="card-empty">No shortcuts match those filters.</p>}
      <p class="small shortcut-status" role="status">
        {status()}
      </p>
      <Show when={editing()} keyed>
        {(edit) => <EditShortcut editing={edit} state={props.state} apply={props.apply} close={close} />}
      </Show>
    </section>
  );
}
