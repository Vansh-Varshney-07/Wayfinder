import { createSignal, Index, onCleanup, onMount, Show } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import { tools, investigate, type Step } from './file-agent';

function createOperation() {
  const [busy, setBusy] = createSignal(false),
    [notice, setNotice] = createSignal('');
  async function run(work: () => Promise<string>) {
    if (busy()) return;
    setBusy(true);
    setNotice('');
    try {
      setNotice(await work());
    } catch (e) {
      setNotice(String(e));
    } finally {
      setBusy(false);
    }
  }
  return {
    busy,
    run,
    notice: (
      <p role="status" style={{ 'overflow-wrap': 'anywhere' }}>
        {busy() ? 'Working…' : notice()}
      </p>
    ),
  };
}
const blank = (): Step => ({ op: 'list', path: '', value: '' });
type FileProps = { defaultModel: string; workspace: string; initial?: Step[]; chat: () => void };
export function FilesPanel(props: FileProps) {
  return (
    <Show when={props.workspace || 'none'} keyed>
      {(_workspace) => <FileActions {...props} />}
    </Show>
  );
}
function FileActions(props: FileProps) {
  const [folder, setFolder] = createSignal(''),
    [steps, setSteps] = createSignal(props.initial || [blank()]);
  const [output, setOutput] = createSignal<
    { step: number; result?: string; error?: string; truncated?: boolean }[]
  >([]);
  const { busy, run, notice } = createOperation();
  const [model, setModel] = createSignal(props.defaultModel),
    [goal, setGoal] = createSignal(''),
    [answer, setAnswer] = createSignal('');
  const [exploring, setExploring] = createSignal(false);
  let stop = false;
  onCleanup(() => {
    stop = true;
  });
  function explore() {
    stop = false;
    setOutput([]);
    setAnswer('');
    setExploring(true);
    void run(async () => {
      try {
        const final = await investigate(
          (observations) =>
            invoke('local_decision', {
              workspace: props.workspace,
              folder: folder(),
              goal: goal(),
              model: model(),
              observations,
            }),
          async (tool) => {
            const [result] = await invoke<ReturnType<typeof output>>('file_plan', {
              workspace: props.workspace,
              folder: folder(),
              steps: [tool],
            });
            const text = result.error || result.result || 'No entries';
            setOutput((rows) => [
              ...rows,
              { step: rows.length + 1, result: tool.op + ' ' + tool.path + ' · ' + text.slice(0, 300) },
            ]);
            return text;
          },
          () => stop,
        );
        setAnswer(final.answer);
        setSteps(final.actions.length ? final.actions : [blank()]);
        return final.actions.length ? 'Proposed changes are ready to review.' : 'Investigation complete.';
      } finally {
        setExploring(false);
      }
    });
  }
  function choose(forget: boolean) {
    void run(async () => {
      setFolder('');
      setOutput([]);
      setAnswer('');
      const picked = await invoke<string>('choose_folder', { workspace: props.workspace, forget });
      setFolder(picked);
      return picked ? 'Folder selected.' : 'Folder access cleared.';
    });
  }
  function update(index: number, change: Partial<Step>) {
    setSteps(steps().map((step, i) => (i === index ? { ...step, ...change } : step)));
    setOutput([]);
  }
  return (
    <section class="settings-section">
      <h2>Folder workspace</h2>
      <p>
        Choose a working folder. Enter paths relative to it. Files stay on this computer. Use{' '}
        <strong>/files</strong> in chat to propose actions from a description.
      </p>
      <div class="row">
        <button class="btn" disabled={busy() || !props.workspace} onClick={() => choose(false)}>
          Choose folder
        </button>
        {folder() && (
          <button class="btn" disabled={busy()} onClick={() => choose(true)}>
            Disconnect
          </button>
        )}
        <button class="btn" disabled={busy()} onClick={props.chat}>
          Open chats
        </button>
      </div>
      <p style={{ 'overflow-wrap': 'anywhere' }}>{folder() || 'No folder selected'}</p>
      <h2>Local agent</h2>
      <p>
        Let an installed Ollama model choose up to eight reads, searches or file checks. It receives excerpts
        from the selected folder. Review proposed changes below.
      </p>
      <label>
        Installed Ollama model
        <input
          value={model()}
          disabled={busy()}
          onInput={(e) => setModel(e.target.value)}
          placeholder="Model name"
        />
      </label>
      <label>
        Goal
        <textarea
          style={{ width: '100%' }}
          rows={3}
          maxlength={2000}
          disabled={busy()}
          value={goal()}
          onInput={(e) => setGoal(e.target.value)}
          placeholder="Find my meeting notes and propose a summary in report.md"
        />
      </label>
      <button
        class="btn"
        disabled={busy() || !folder() || !goal().trim() || !model().trim()}
        onClick={explore}
      >
        Start local agent
      </button>
      {exploring() && (
        <button
          class="btn"
          onClick={() => {
            stop = true;
          }}
        >
          Stop after current call
        </button>
      )}
      {answer() && <pre style={{ 'white-space': 'pre-wrap', 'overflow-wrap': 'anywhere' }}>{answer()}</pre>}
      <h2>{props.initial ? 'Review proposed actions' : 'File actions'}</h2>
      <p>
        Steps run in order. A failure stops the remaining steps. Use History to find recovery IDs for edits
        and trash.
      </p>
      <Index each={steps()}>
        {(step, i) => (
          <div class="setting">
            <div style={{ width: '100%' }}>
              <div class="row">
                <strong>{i + 1}</strong>
                <select
                  aria-label={'Action ' + (i + 1)}
                  disabled={busy()}
                  value={step().op}
                  onInput={(e) => update(i, { op: e.target.value as Step['op'], value: '' })}
                >
                  {tools.map((item) => (
                    <option value={item}>{item==='find_text' ? 'Find text' : item==='lines' ? 'Read lines' : item[0].toUpperCase() + item.slice(1)}</option>
                  ))}
                </select>
                {step().op !== 'history' && (
                  <input
                    aria-label={'Path ' + (i + 1)}
                    style={{ flex: '1' }}
                    disabled={busy()}
                    placeholder={
                      step().op === 'restore'
                        ? 'Recovery ID'
                        : ['list', 'search'].includes(step().op)
                          ? 'Folder (blank for root)'
                          : 'Relative path'
                    }
                    value={step().path}
                    onInput={(e) => update(i, { path: e.target.value })}
                  />
                )}
                <button
                  class="btn"
                  disabled={busy()}
                  onClick={() => {
                    setSteps(steps().length === 1 ? [blank()] : steps().filter((_, n) => n !== i));
                    setOutput([]);
                  }}
                >
                  {steps().length === 1 ? 'Reset' : 'Remove'}
                </button>
              </div>
              {['copy', 'move', 'search', 'restore', 'find_text', 'lines'].includes(step().op) && (
                <input
                  aria-label={(step().op === 'lines' ? 'Starting line ' : 'Destination or query ') + (i + 1)}
                  placeholder={step().op === 'lines' ? 'Starting line (1 or higher)' : step().op === 'find_text' ? 'Exact text (case-sensitive)' : step().op === 'search' ? 'Name contains' : 'Destination path'}
                  disabled={busy()}
                  value={step().value}
                  onInput={(e) => update(i, { value: e.target.value })}
                />
              )}
              {['edit', 'write'].includes(step().op) && (
                <textarea
                  aria-label={'Contents ' + (i + 1)}
                  rows={4}
                  style={{ width: '100%' }}
                  placeholder="Text or {{previous}} for the previous result"
                  disabled={busy()}
                  value={step().value}
                  onInput={(e) => update(i, { value: e.target.value })}
                />
              )}
            </div>
          </div>
        )}
      </Index>
      <div class="row">
        <button
          class="btn"
          disabled={busy() || steps().length >= 20}
          onClick={() => setSteps([...steps(), blank()])}
        >
          Add action
        </button>
        <button
          class="btn primary"
          disabled={busy() || !folder()}
          onClick={() =>
            void run(async () => {
              setOutput([]);
              const results = await invoke<ReturnType<typeof output>>('file_plan', {
                workspace: props.workspace,
                folder: folder(),
                steps: steps(),
              });
              setOutput(results);
              return results.some((r) => r.error)
                ? 'Stopped at the first error.'
                : 'Completed ' + results.length + ' actions.';
            })
          }
        >
          Run reviewed actions
        </button>
      </div>
      {notice}
      {output().map((r) => (
        <div>
          <strong>
            Step {r.step}
            {r.truncated ? ' · first 32,000 characters' : ''}
          </strong>
          <pre
            style={{
              'white-space': 'pre-wrap',
              'overflow-wrap': 'anywhere',
              'max-height': '320px',
              overflow: 'auto',
            }}
          >
            {r.error || r.result || 'No entries'}
          </pre>
        </div>
      ))}
    </section>
  );
}

export function Recovery() {
  const { busy, run, notice } = createOperation();
  const [ids, setIds] = createSignal<string[]>([]);
  const [copies, setCopies] = createSignal<string[]>([]);
  const load = async () => {
    setIds(await invoke<string[]>('profile', { action: 'list', id: '' }));
    setCopies(await invoke<string[]>('profile', { action: 'copies', id: '' }));
  };
  onMount(() => {
    void run(async () => {
      await load();
      return '';
    });
  });
  return (
    <section class="settings-section">
      <h2>Profile recovery</h2>
      <p>
        Save all local workspace databases, chats, settings, Library versions, meeting artifacts and memory.
        Snapshots are unencrypted on this device. Browser sessions and credential values are excluded.
      </p>
      <button
        class="btn primary"
        disabled={busy()}
        onClick={() =>
          void run(async () => {
            await invoke('profile', { action: 'save', id: '' });
            await load();
            return 'Snapshot saved.';
          })
        }
      >
        Save profile snapshot
      </button>
      {notice}
      {ids().map((id) => (
        <div class="setting">
          <span>{new Date(Number(id)).toLocaleString()}</span>
          <button
            class="btn"
            disabled={busy()}
            onClick={() =>
              void run(async () => {
                const path = await invoke<string>('profile', { action: 'recover', id });
                await load();
                return 'Recovered copy launched from ' + path;
              })
            }
          >
            Verify and open copy
          </button>
        </div>
      ))}
      {!!copies().length && <h2>Recovered profiles</h2>}
      {copies().map((id) => (
        <div class="setting">
          <span>{new Date(Number(id.split('-')[1])).toLocaleString()}</span>
          <button
            class="btn"
            disabled={busy()}
            onClick={() =>
              void run(async () => {
                await invoke('profile', { action: 'reopen', id });
                return 'Opening copy…';
              })
            }
          >
            Reopen profile
          </button>
        </div>
      ))}
    </section>
  );
}

export function WindowsTimer() {
  const { busy, run, notice } = createOperation();
  const [enabled, setEnabled] = createSignal<boolean | null>(null);
  function change(action: string) {
    void run(async () => {
      const status = await invoke<boolean>('windows_timer', { action });
      setEnabled(status);
      return status ? 'Windows task enabled.' : 'Windows task disabled.';
    });
  }
  onMount(() => change('status'));
  return (
    <>
      <h2>While Wayfinder is closed</h2>
      <p>
        Check for approved local runs every minute while signed in to Windows. Keep this development folder in
        place. Disable before moving the EXE.
      </p>
      {enabled() !== null && (
        <button class="btn" disabled={busy()} onClick={() => change(enabled() ? 'disable' : 'enable')}>
          {enabled() ? 'Disable Windows task' : 'Enable Windows task'}
        </button>
      )}
      {notice}
    </>
  );
}

type BrowserProps = { workspace: string; address: string };
export function BrowserPanel(props: BrowserProps) {
  return (
    <Show when={props.workspace || 'none'} keyed>
      {(_workspace) => <BrowserSession {...props} />}
    </Show>
  );
}
function BrowserSession(props: BrowserProps) {
  const { busy, run, notice } = createOperation();
  const [target, setTarget] = createSignal(''),
    [value, setValue] = createSignal('');
  type Step = {action:string;target:string;value:string;address:string};
  const [queue,setQueue]=createSignal<Step[]>([]);
  const [pending,setPending]=createSignal(false);
  function clear() { setQueue([]); setPending(false); }
  function step(action:string):Step {
    return {action,address:props.address,target:target(),value:action==='fill'?value():''};
  }
  function send(action:string) {
    void run(async()=>{
      const result=await invoke<string>('browser_action',{workspace:props.workspace,...step(action)});
      if(action==='close'){clear();setValue('');setTarget('');}
      return result;
    });
  }
  function next(){
    if(pending()){setQueue(q=>q.slice(1));setPending(false);return;}
    void run(async()=>{
      const result=await invoke<string>('browser_action',{workspace:props.workspace,...queue()[0]});
      setPending(true);
      return result;
    });
  }
  return (
    <>
      <h2>Interactive session</h2>
      <p>
        Use the HTTPS address above to open a private browser. Scripts and external resources can load.
        Top-level navigation stays on the same origin. Handle sign-in and sensitive fields manually.
      </p>
      <div class="row">
        {['open', 'show', 'back', 'reload', 'close'].map((action) => (
          <button
            class="btn"
            disabled={!props.workspace || busy() || (action === 'open' && !props.address.trim())}
            onClick={() => send(action)}
          >
            {action[0].toUpperCase() + action.slice(1)}
          </button>
        ))}
      </div>
      <div class="row">
        <label>
          Visible label or text
          <input value={target()} onInput={(e) => setTarget(e.target.value)} />
        </label>
        <label>
          Non-sensitive field value
          <input autocomplete="off" value={value()} onInput={(e) => setValue(e.target.value)} />
        </label>
      </div>
      <div class="row">
        {['find', 'fill', 'click'].map((action) => (
          <button
            class="btn"
            disabled={!props.workspace || busy() || !target().trim()}
            onClick={() => send(action)}
          >
            {action[0].toUpperCase() + action.slice(1)}
          </button>
        ))}
      </div>
      {notice}
      <details>
        <summary>Review a sequence of browser actions</summary>
        <p>Queue up to 12 steps. Confirm each step and check its result in the browser before continuing.</p>
        <div class="row">{['find','fill','click'].map(action=>
          <button class="btn" disabled={busy()||pending()||!target().trim()||!props.address.trim()||queue().length>=12||!!queue().length&&props.address!==queue()[0].address}
            onClick={()=>{setQueue(q=>[...q,step(action)]);setTarget('');setValue('')}}>Queue {action}</button>)}</div>
        <Show when={queue().length}>
          <p>{queue()[0]?.address}</p>
          <ol><Index each={queue()}>{item=><li>{item().action} · {item().target}{item().action==='fill'?' · '+item().value:''}</li>}</Index></ol>
          <button class="btn primary" disabled={busy()} onClick={next}>{pending()?'I verified this step':'Review next action'}</button>
          <button class="btn" disabled={busy()} onClick={clear}>Clear sequence</button>
        </Show>
      </details>
    </>
  );
}
