import { createSignal, createEffect, onCleanup, on, Index, Show } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';

type Workflow = {
  revision: number;
  due: number | null;
  automatic: number;
  period: number|null;
  state: string;
  steps: string[];
  outputs: number[];
  route: {
    provider: string;
    model: string;
    endpoint: string;
    variant: string;
    plan: boolean;
    team?: boolean;
  };
};

type Props = {
  workspace: string;
  task: string;
  refresh: () => Promise<void>;
  fail: (reason: unknown) => void;
};

export function WorkflowPanel(props: Props) {
  return (
    <Show when={props.workspace + '/' + props.task} keyed>
      {(_key) => <Workflow {...props} />}
    </Show>
  );
}
function Workflow(props: Props) {
  const [current, setFlow] = createSignal<Workflow>();
  const [pending, setEditing] = createSignal<string[]>();
  const editing = () => pending() ?? [];
  const [allowed, setAllowed] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [notice, setNotice] = createSignal('');
  const [cadence,setCadence] = createSignal('schedule');
  const [time, setTime] = createSignal('');
  const [generation, reload] = createSignal(0);
  let revision: number | undefined;

  createEffect(
    on([generation, busy], () => {
      let disposed = false;
      let timer: number | undefined;
      async function load() {
        try {
          const next = await invoke<Workflow>('workflow', { workspace: props.workspace, task: props.task });
          if (disposed) return;
          if (revision !== next.revision) {
            if (revision !== undefined) void props.refresh().catch(props.fail);
            revision = next.revision;
            setFlow(next);
          }
          if (next.due && next.state !== 'running') {
            timer = window.setTimeout(load, Math.max(1000, Math.min(60000, next.due - Date.now() + 300)));
          } else if (next.state === 'running' || next.state === 'queued' || busy()) {
            timer = window.setTimeout(load, 750);
          }
        } catch (error) {
          if (!disposed) props.fail(error);
        }
      }
      void load();
      onCleanup(() => {
        disposed = true;
        window.clearTimeout(timer);
      });
    }),
  );

  async function change(action: string) {
    const flow = current();
    if (!flow) return;
    setNotice('');
    if (action === 'run') setBusy(true);
    try {
      await invoke('control_workflow', {
        request: {
          workspace: props.workspace,
          task: props.task,
          revision: flow.revision,
          action,
          steps: editing(),
          allow_remote: allowed(),
          due: action.startsWith('schedule') ? new Date(time()).getTime() : null,
        },
      });
      if (action === 'pause') setNotice('Pausing after the current reply.');
      if (action === 'cancel') setNotice('Cancellation requested.');
      setEditing(undefined);
    } catch (error) {
      props.fail(error);
    } finally {
      if (action === 'run') setBusy(false);
      setAllowed(false);
      reload((value) => value + 1);
      void props.refresh().catch(props.fail);
    }
  }

  return (
    <Show when={current()} keyed fallback={<p role="status">Loading steps…</p>}>
      {(flow) => {
        const { route, state, steps, outputs } = flow;
        const ready = ['needs_attention', 'failed', 'paused'].includes(state);
        const remote = route.provider !== 'ollama';
        return (
          <section class="workflow-panel" aria-label="Workflow steps">
            <h3 role="status">
              {outputs.length} of {steps.length} replies saved
            </h3>
            <p>
              {route.provider} · {route.model} {route.variant} {route.endpoint}
            </p>
            {route.plan && <p>Each reply proposes a plan.</p>}
            {route.team && (
              <p>
                One model drafts, reviews and edits in three calls. Each call uses only this task’s
                instructions and earlier team replies.
              </p>
            )}
            <ol>
              {steps.map((step, index) => (
                <li>
                  <strong>
                    {outputs[index]
                      ? 'Saved · message ' + outputs[index]
                      : index === outputs.length && state === 'running'
                        ? 'In progress'
                        : 'Unfinished'}
                  </strong>
                  <div>{step}</div>
                </li>
              ))}
            </ol>
            {pending() !== undefined ? (
              <>
                <Index each={editing()}>
                  {(step, index) => (
                    <label>
                      Step {outputs.length + index + 1}
                      <textarea
                        rows={3}
                        value={step()}
                        onInput={(event) =>
                          setEditing(editing().map((text, i) => (i === index ? event.target.value : text)))
                        }
                      />
                    </label>
                  )}
                </Index>
                <div class="row">
                  {!route.team && editing().length + outputs.length < 12 && (
                    <button class="btn" onClick={() => setEditing([...editing(), ''])}>
                      Add follow-up
                    </button>
                  )}
                  {!route.team && editing().length > 1 && (
                    <button class="btn" onClick={() => setEditing(editing().slice(0, -1))}>
                      Remove last step
                    </button>
                  )}
                  <button class="btn" onClick={() => setEditing(undefined)}>
                    Discard changes
                  </button>
                  <button
                    class="btn primary"
                    disabled={editing().some((s) => !s.trim())}
                    onClick={() => void change('edit')}
                  >
                    Save steps
                  </button>
                </div>
              </>
            ) : (
              <>
                {ready && (
                  <>
                    {!route.team && (
                      <p>
                        Each step sends an instruction with eligible chat context to this model. Replies stay
                        in chat. No tools run.
                      </p>
                    )}
                    {state === 'failed' && (
                      <p>
                        The provider may have received the unfinished step. Retrying can incur another charge.
                      </p>
                    )}
                    {remote && (
                      <label>
                        <input
                          type="checkbox"
                          checked={allowed()}
                          onInput={(event) => setAllowed(event.target.checked)}
                        />{' '}
                        Allow this provider for the remaining steps
                      </label>
                    )}
                    <div class="row">
                      <button
                        class="btn primary"
                        disabled={busy() || (remote && !allowed())}
                        onClick={() => void change('run')}
                      >
                        {state === 'failed'
                          ? 'Retry unfinished step'
                          : state === 'paused'
                            ? 'Resume'
                            : 'Approve and run'}
                      </button>
                      <button
                        class="btn"
                        disabled={busy()}
                        onClick={() => setEditing(steps.slice(outputs.length))}
                      >
                        Edit remaining steps
                      </button>
                    </div>
                    <details>
                      <summary>Schedule</summary>
                      <p>
                        Schedule a reminder to review these steps at the selected time or when Wayfinder next
                        opens.
                      </p>
                      <label>
                        Frequency
                        <select value={cadence()} onChange={e=>setCadence(e.currentTarget.value)}>
                          <option value="schedule">Once</option>
                          <option value="schedule_daily">Every 24 hours</option>
                          <option value="schedule_weekly">Every 7 days</option>
                        </select>
                      </label>
                      {cadence()!=='schedule' && <p>Review reminders repeat until you edit, run, cancel or remove them. Each reminder requires approval to run.</p>}
                      <label>
                        Local date and time
                        <input
                          type="datetime-local"
                          value={time()}
                          onInput={(event) => setTime(event.target.value)}
                        />
                      </label>
                      <button
                        class="btn"
                        disabled={busy() || !time()}
                        onClick={() => void change(cadence())}
                      >
                        Schedule review
                      </button>
                      {(cadence()==='schedule' || outputs.length===0) && !remote && steps.every((s) => !s.trimStart().startsWith('/')) && (
                        <>
                          <p>
                            {cadence()==='schedule'
                              ? 'Or approve one Ollama run of the remaining steps.'
                              : 'Or approve Ollama to repeat all steps without asking again. Pausing, cancelling or a failed step stops the series.'}
                            {' '}Wayfinder runs at the selected time or on reopening. Missed runs are combined.
                            Inactive workspaces and busy chats require manual review.
                          </p>
                          <button
                            class="btn"
                            disabled={busy() || !time()}
                            onClick={() => void change(cadence().replace('schedule','schedule_local'))}
                          >
                            {cadence()==='schedule' ? 'Approve scheduled local run' :
                              cadence()==='schedule_daily' ? 'Approve local runs every 24 hours' : 'Approve local runs every 7 days'}
                          </button>
                        </>
                      )}
                    </details>
                  </>
                )}
                {flow.due && state !== 'running' && (
                  <>
                    <p>
                      {flow.automatic && state==='queued'
                        ? flow.period===86400000 ? 'Next 24-hour local run' : flow.period ? 'Next weekly local run' : 'Local run scheduled'
                        : flow.period===86400000 ? 'Next 24-hour reminder' : flow.period ? 'Next weekly reminder' : 'Review due'}{' '}
                      {new Date(flow.due).toLocaleString()}
                    </p>
                    <button class="btn" onClick={() => void change('unschedule')}>
                      Remove schedule
                    </button>
                  </>
                )}
                <div class="row">
                  {state === 'running' && outputs.length + 1 < steps.length && (
                    <button class="btn" disabled={!!notice()} onClick={() => void change('pause')}>
                      Pause after step
                    </button>
                  )}
                  {(ready || state === 'running' || state === 'queued') && (
                    <button class="btn" onClick={() => void change('cancel')}>
                      Cancel task
                    </button>
                  )}
                </div>
                {notice() && state === 'running' && <p role="status">{notice()}</p>}
              </>
            )}
          </section>
        );
      }}
    </Show>
  );
}
