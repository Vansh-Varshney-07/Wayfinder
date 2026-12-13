import { Show, createEffect, createMemo, createSignal, on, onCleanup, onMount, type JSX } from 'solid-js';
import { render } from 'solid-js/web';
import { FilesPanel, Recovery, WindowsTimer, BrowserPanel } from './operations';
import { filePrompt, parseActions, type Step } from './file-agent';
import { plannerPrompt, proposedSteps } from './agent';
import { documentText } from './documents';
import { WorkflowPanel } from './workflow';
import { duplicateReport, readSources, sourcePacket, skippedLine, type SourceBatch } from './sources';
import { invoke } from '@tauri-apps/api/core';
import { Icon, type Glyph } from './icons';
import { WorkspaceSearch, type SearchControl, type SearchResult, type Shortcut } from './workspace-search';
import {
  applyAppearance,
  builtinThemes,
  defaultAppearance,
  ThemeCatalog,
  type Appearance,
  type AppearanceMode,
  type ThemeMode,
  type ThemePreset,
} from './theme-catalog';
import { defaultLayout, LayoutSettings, SettingsFrame, type Layout } from './settings';
import {
  ariaKeys,
  bindingFor,
  commands,
  defaultShortcuts,
  keyLabel,
  pressedBinding,
  ShortcutEditor,
  type ShortcutEdit,
  type ShortcutState,
} from './shortcuts';
import './style.css';
import './workspace.css';
import { LibraryPage, type LibraryItem, type DocumentRequest } from './library';
import { WorkspacesPage, type Workspace } from './workspaces';

type Named = { id: string; name: string };
type Model = { provider: string; id: string; endpoint?: string; variant?: string };
type Chat = {
  id: string;
  project: string | null;
  title: string;
  model: Model | null;
  pinned: number;
  archived: number;
};
type Message = { role: 'user' | 'assistant'; text: string; at: number };
type Task = {
  due?: number | null;
  trial: boolean;
  copy: boolean;
  output: string | null;
  id: string;
  title: string;
  state: string;
  stage: string | null;
  recorded: string | null;
  project: string | null;
  conversation: string | null;
};
type Event = {
  id: string;
  workspace: string;
  kind: string;
  summary: string;
  when: string;
  task: string | null;
};
type TaskEvent = Omit<Event, 'workspace' | 'task'>;
type Connection = { service: string; account: string; verified: number };
type Provider = Named & { destination: string };
type HomeCard = { id: Card; visible: boolean };
type ActivityView = {
  id: string;
  name: string;
  tab: Tab;
  query: string;
  global: boolean;
  mode: 'timeline' | 'table';
  range: number;
};
type Preferences = {
  theme?: ThemeMode;
  appearance?: Appearance;
  layout?: Layout;
  keyboardShortcuts?: ShortcutState;
  home?: HomeCard[];
  defaultModel?: Model;
  favorites?: Model[];
  recent?: Model[];
  hidden?: Model[];
  profile?: string;
  sidebar?: boolean;
  searchShortcuts?: Shortcut[];
  activityViews?: ActivityView[];
  nvidiaAllowed?: boolean;
  automaticMemory?: boolean;
  reviewPlans?: boolean;
  publicPages?: boolean;
  localSchedules?: boolean;
  hostedProviders?: string[];
};
type Snapshot = {
  active: string | null;
  workspaces: Workspace[];
  projects: Named[];
  chats: Chat[];
  tasks: Task[];
  events: Event[];
  globalEvents: Event[];
  providers: Provider[];
  connections: Connection[];
  library: LibraryItem[];
  preferences: Preferences;
  themePresets?: ThemePreset[];
};
const empty: Snapshot = {
  active: null,
  workspaces: [],
  projects: [],
  chats: [],
  tasks: [],
  events: [],
  globalEvents: [],
  providers: [],
  connections: [],
  library: [],
  preferences: {},
};
const tabs = {
  history: 'History',
  running: 'Running Tasks',
  needs_attention: 'Needs Attention',
  scheduled: 'Scheduled',
  completed: 'Completed',
  queued: 'Queued',
  paused: 'Paused',
  failed: 'Failed',
  cancelled: 'Cancelled',
};
type Tab = keyof typeof tabs;
type Card =
  | 'running'
  | 'needs_attention'
  | 'scheduled'
  | 'completed'
  | 'overview'
  | 'connections'
  | 'recent_activity'
  | 'widget';
const cards: Record<Card, [string, Glyph, string]> = {
  running: ['Running Tasks', 'play', 'No running tasks.'],
  needs_attention: ['Needs Attention', 'alert', 'No items need attention.'],
  scheduled: ['Scheduled', 'calendar', 'No scheduled tasks.'],
  completed: ['Completed', 'done', 'No completed tasks.'],
  overview: ['Workspace Overview', 'folder', 'No projects yet.'],
  connections: ['Connections', 'link', 'No verified connections in this workspace.'],
  recent_activity: ['Recent Activity', 'activity', 'No activity recorded in this workspace.'],
  widget: ['Widget', 'chat', ''],
};
const defaultCards = (
  [
    'needs_attention',
    'running',
    'scheduled',
    'completed',
    'widget',
    'overview',
    'connections',
    'recent_activity',
  ] as Card[]
).map((id) => ({ id, visible: true }));
const taskTab = (state: string): Tab => (Object.hasOwn(tabs, state) ? (state as Tab) : 'history');
const activityLabel = (state: string) => tabs[taskTab(state)] || state.replaceAll('_', ' ');
const routes = [
  ['home', 'Home', 'home'],
  ['chats', 'Chats', 'chat'],
  ['activity', 'Activity', 'activity'],
  ['library', 'Library', 'file'],
  ['files', 'Files', 'folder'],
  ['browser', 'Browser Sessions', 'globe'],
  ['automations', 'Automations', 'automation'],
] as const;
const resources = [
  ['agents', 'Agents', 'shield'],
  ['skills', 'Skills', 'layers'],
  ['tools', 'Tools', 'sliders'],
] as const;
const names: Record<string, string> = Object.fromEntries(
  [
    ...routes,
    ...resources,
    ['workspaces', 'Workspaces'],
    ['new-workspace', 'New workspace'],
    ['connections', 'Connections'],
    ['security', 'Security'],
    ['settings', 'Settings'],
    ['customize', 'Customize Home'],
    ['profile', 'Profile'],
    ['data', 'Data'],
  ].map(([id, name]) => [id, name]),
);
const initialModel: Model = { provider: 'nvidia', id: 'nvidia/nemotron-3.5-lightning-30b-a3b' };
const blankModel: Model = { provider: 'ollama', id: '' };
const modelKey = (m: Model) => `${m.provider}|${m.id}|${m.endpoint || ''}|${m.variant || ''}`;
const same = (a: Model, b: Model) => modelKey(a) === modelKey(b);
const hasVariants = (model: Model) =>
  model.provider === initialModel.provider && model.id === initialModel.id;
const isNvidia = (provider: string) => provider === 'nvidia' || provider === 'llama';
const date = (stamp: number) =>
  new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(stamp);

function Button(props: {
  children?: JSX.Element;
  glyph?: Glyph;
  action?: () => void;
  primary?: boolean;
  ghost?: boolean;
  type?: 'button' | 'submit';
  disabled?: boolean;
}) {
  return (
    <button
      type={props.type ?? 'button'}
      disabled={props.disabled}
      onClick={props.action}
      class={`btn${props.primary ? ' primary' : ''}${props.ghost ? ' ghost' : ''}`}
    >
      {props.glyph && <Icon name={props.glyph} size="sm" />}
      {props.children}
    </button>
  );
}
function Square(props: { label: string; glyph: Glyph; action: () => void; pressed?: boolean }) {
  return (
    <button
      type="button"
      aria-label={props.label}
      title={props.label}
      aria-pressed={props.pressed}
      onClick={props.action}
      class="icon-btn ghost"
    >
      <Icon name={props.glyph} size="sm" />
    </button>
  );
}
function contours(canvas: HTMLCanvasElement | null) {
  if (!canvas) return;
  const width = canvas.clientWidth,
    height = canvas.clientHeight;
  const scale = devicePixelRatio || 1;
  canvas.width = width * scale;
  canvas.height = height * scale;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.scale(scale, scale);
  ctx.globalAlpha = 0.24;
  ctx.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--accent');
  for (let i = 0; i < 15; i++) {
    const y = (i - 7) * 13;
    ctx.beginPath();
    ctx.moveTo(0, y + height * 0.8);
    ctx.bezierCurveTo(width * 0.23, y + 22, width * 0.36, y + height * 1.1, width * 0.58, y + height * 0.58);
    ctx.bezierCurveTo(width * 0.77, y + 18, width * 0.8, y + height * 0.58, width, y + height * 0.44);
    ctx.stroke();
  }
}

function TextTools() {
  const [text, setText] = createSignal('');
  const lines = () => text().split('\n');
  return (
    <section class="settings-section">
      <h2>Local text tools</h2>
      <label>
        Source text
        <textarea rows={5} value={text()} onInput={(e) => setText(e.currentTarget.value)} />
      </label>
      <p role="status">
        {text().match(/\S+/gu)?.length ?? 0} words · {Array.from(text()).length} characters
      </p>
      <div class="row">
        <Button action={() => setText([...new Set(lines())].join('\n'))}>Remove duplicate lines</Button>
        <Button
          action={() =>
            setText(
              lines()
                .sort((a, b) => a.localeCompare(b))
                .join('\n'),
            )
          }
        >
          Sort lines
        </Button>
        <Button action={() => setText('')}>Clear text</Button>
      </div>
    </section>
  );
}

function Reminder(props: {
  workspace: string;
  tasks: Task[];
  refresh: () => Promise<void>;
  fail: (error: unknown) => void;
}) {
  const [busy, setBusy] = createSignal(false);
  const [notice, setNotice] = createSignal('');
  const candidates = () =>
    props.tasks.filter(
      (t) => t.id.startsWith('flow-') && ['needs_attention', 'paused', 'failed'].includes(t.state),
    );
  async function schedule(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
    event.preventDefault();
    if (busy()) return;
    const form = new FormData(event.currentTarget);
    const task = String(form.get('workflow'));
    const due = new Date(String(form.get('due'))).getTime();
    const workspace = props.workspace;
    if (!Number.isFinite(due) || due <= Date.now()) {
      setNotice('Choose a future time.');
      return;
    }
    setBusy(true);
    setNotice('');
    try {
      const { revision } = await invoke<{ revision: number }>('workflow', { workspace, task });
      if (workspace !== props.workspace) return;
      await invoke('control_workflow', {
        request: { workspace, task, revision, action: 'schedule', due, steps: [], allow_remote: false },
      });
      setNotice('Review scheduled for ' + new Date(due).toLocaleString());
      await props.refresh();
    } catch (error) {
      props.fail(error);
    } finally {
      setBusy(false);
    }
  }
  return (
    <form class="settings-section" onSubmit={schedule}>
      <h2>One-time review reminder</h2>
      <p>Move a workflow to Needs Attention when due. Sending still requires approval.</p>
      {candidates().length ? (
        <>
          <label>
            Workflow
            <select name="workflow" required>
              {candidates().map((t) => (
                <option value={t.id}>{t.title}</option>
              ))}
            </select>
          </label>
          <label>
            Local time
            <input required name="due" type="datetime-local" />
          </label>
          <Button disabled={busy()} type="submit">
            Schedule review
          </Button>
        </>
      ) : (
        <p>Draft a workflow with /steps in Chats to schedule its review.</p>
      )}
      <p role="status">{notice()}</p>
    </form>
  );
}

function App() {
  const [data, setData] = createSignal(empty),
    [loaded, setLoaded] = createSignal(false),
    [error, setError] = createSignal('');
  const [proposal, setProposal] = createSignal<{ workspace: string; steps: Step[] }>();
  const [route, go] = createSignal('home'),
    [group, setGroup] = createSignal(false),
    [tab, setTab] = createSignal<Tab>('history'),
    [target, setTarget] = createSignal('');
  const [settings, setSettings] = createSignal('general'),
    [form, setForm] = createSignal('');
  const [chat, setChat] = createSignal(''),
    [project, setProject] = createSignal<string | null>(null),
    [messages, setMessages] = createSignal<Message[]>([]);
  const [drafts, setDrafts] = createSignal<Record<string, string>>({}),
    [pending, setPending] = createSignal<Record<string, string>>({});
  const [rail, setRail] = createSignal(innerWidth > 630),
    [details, setDetails] = createSignal(false),
    [picker, setPicker] = createSignal(false),
    [chatOptions, setChatOptions] = createSignal(false),
    [adding, setAdding] = createSignal(false);
  const [modelOverride, setOverride] = createSignal<Record<string, Model>>({}),
    [permission, setPermission] = createSignal(''),
    [plan, setPlan] = createSignal(false),
    [chatExtra, setExtra] = createSignal('');
  const [approvalReturn, setApprovalReturn] = createSignal<{
    route: string;
    widget: boolean;
    workspace: string;
  } | null>(null);
  const [scopePolicyBusy, setScopePolicyBusy] = createSignal(false);
  const [documentRequest, setDocumentRequest] = createSignal<DocumentRequest | null>(null);
  const [projectFilter, setProjectFilter] = createSignal('all'),
    [days, setDays] = createSignal(7),
    [global, setGlobal] = createSignal(false),
    [historyMode, setHistoryMode] = createSignal<ActivityView['mode']>('timeline');
  const [activityQuery, setActivityQuery] = createSignal(''),
    [activityRange, setActivityRange] = createSignal(0),
    [activityView, setActivityView] = createSignal(''),
    [viewName, setViewName] = createSignal<string | null>(null);
  const [taskHistory, setTaskHistory] = createSignal<{
    scope: string;
    items: TaskEvent[];
    error?: boolean;
  } | null>(null);
  const [widget, setWidget] = createSignal(false),
    [widgetRail, setWidgetRail] = createSignal(false);
  const [systemDark, setSystemDark] = createSignal(matchMedia('(prefers-color-scheme: dark)').matches);
  const [themePreview, setThemePreview] = createSignal<ThemePreset | null>(null);
  const [appearanceBusy, setAppearanceBusy] = createSignal(false),
    [layoutBusy, setLayoutBusy] = createSignal(false);
  const [references, setReferences] = createSignal<Record<string, string[]>>({});
  const [library, setLibrary] = createSignal<
    { name?: string; title?: string; description?: string; id?: string }[]
  >([]);
  const [account, setAccount] = createSignal(''),
    [providerStatus, setProviderStatus] = createSignal(''),
    [key, setKey] = createSignal(''),
    [setupModel, setSetupModel] = createSignal<Model>(blankModel),
    [providerBusy, setProviderBusy] = createSignal(false);
  let searchControl = null as SearchControl | null,
    prompt = null as HTMLTextAreaElement | null,
    scroll = null as HTMLDivElement | null,
    fileInput = null as HTMLInputElement | null,
    canvas = null as HTMLCanvasElement | null;
  let widgetHeader = null as HTMLButtonElement | null,
    widgetReturn = null as HTMLElement | null;
  let detailReturn = null as HTMLElement | null;
  let requestVersion = 0;
  const sending = new Set<string>();
  const active = createMemo(() => data().active),
    workspace = createMemo(() => data().workspaces.find((w) => w.id === active())),
    activeChat = createMemo(() => data().chats.find((c) => c.id === chat())),
    projectName = createMemo(
      () => data().projects.find((p) => p.id === project())?.name || 'Workspace chats',
    );
  const [homeBusy, setHomeBusy] = createSignal(false);
  const homeCards = createMemo(() => {
    const saved = data().preferences.home;
    if (!Array.isArray(saved)) return defaultCards;
    const seen = new Set<Card>();
    const valid = saved.filter((item) => {
      if (!item || typeof item.id !== 'string' || !Object.hasOwn(cards, item.id) ||
          typeof item.visible !== 'boolean' || seen.has(item.id)) return false;
      seen.add(item.id);
      return true;
    });
    return [...valid, ...defaultCards.filter((item) => !seen.has(item.id))];
  });

  async function saveHome(next: HomeCard[]) {
    if (homeBusy()) return;
    setHomeBusy(true);
    setError('');
    try {
      await savePreference('home', next);
    } catch (reason) {
      fail(reason);
    } finally {
      setHomeBusy(false);
    }
  }
  const appearance = createMemo(
    () => data().preferences.appearance || defaultAppearance(data().preferences.theme),
  );
  const mode = createMemo(() => {
    const preference = appearance().mode;
    return preference === 'system' ? (systemDark() ? 'dark' : 'light') : preference;
  });
  const theme = createMemo(() => (themePreview() ? (themePreview()!.light ? 'light' : 'dark') : mode()));
  const themes = createMemo(() => [...builtinThemes, ...(data().themePresets || [])]);
  const preset = createMemo(
    () => themePreview() || themes().find((item) => item.id === appearance()[theme()]),
  );
  const layout = createMemo(
    () => data().preferences.layout || { ...defaultLayout, sidebar: data().preferences.sidebar !== false },
  );
  const widgetWide = createMemo(() => layout().quickChat === 'expanded');
  const shortcuts = createMemo(() => data().preferences.keyboardShortcuts || defaultShortcuts);
  const searchBinding = createMemo(() => bindingFor(shortcuts(), 'search')),
    quickChatBinding = createMemo(() => bindingFor(shortcuts(), 'quick-chat'));
  const channel = createMemo(() => `${active() || ''}/${chat() || project() || 'new'}`);
  const draft = createMemo(() => drafts()[channel()] || '');
  const model = createMemo(
    () => activeChat()?.model || modelOverride()[channel()] || data().preferences.defaultModel || blankModel,
  );
  const modelLabel = (item: Model) =>
    item.id
      ? `${item.id}${item.variant === 'thinking' ? ' · Thinking' : item.variant === 'no_thinking' ? ' · No thinking' : ''}`
      : 'Select model';
  const label = (p: string) => data().providers.find((entry) => entry.id === p)?.name || p;
  const modelRoute = createMemo(() => `${channel()}/${modelKey(model())}`);
  const nvidiaModel = createMemo(() => isNvidia(model().provider));
  const nvidiaAllowed = createMemo(() => data().preferences.nvidiaAllowed === true);
  const hostedProviders = createMemo(() => data().preferences.hostedProviders || []);
  const modelAllowed = createMemo(
    () =>
      model().provider === 'ollama' ||
      (nvidiaModel() ? nvidiaAllowed() : hostedProviders().includes(model().provider)),
  );
  const automaticMemory = createMemo(() => data().preferences.automaticMemory !== false);
  const selectedTask = createMemo(() => data().tasks.find((t) => t.id === target()));
  const selectedEvent = createMemo(() =>
    (global() ? data().globalEvents : data().events).find((event) => event.id === target()),
  );

  async function refresh() {
    const version = ++requestVersion;
    const next = await invoke<Snapshot>('snapshot');
    if (version === requestVersion) {
      if (!loaded()) setError('');
      setData(next);
      setLoaded(true);
    }
  }
  createEffect(
    on([() => loaded()], () => {
      const onFocus = () => {
        if (loaded()) void refresh().catch(fail);
      };
      window.addEventListener('focus', onFocus);
      onCleanup(() => window.removeEventListener('focus', onFocus));
    }),
  );
  createEffect(
    on([() => data().tasks], () => {
      const times = data().tasks.flatMap((task) => (task.due ? [task.due] : []));
      if (!times.length) return;
      const delay = Math.max(1000, Math.min(60000, Math.min(...times) - Date.now() + 300));
      const timer = setTimeout(() => void refresh().catch(fail), delay);
      onCleanup(() => clearTimeout(timer));
    }),
  );
  createEffect(
    on([() => pending()], () => {
      if (!Object.keys(pending()).length) return;
      const timer = setTimeout(() => void refresh().catch(fail), 400);
      onCleanup(() => clearTimeout(timer));
    }),
  );
  function fail(reason: unknown) {
    setError(String(reason));
  }
  async function action(command: string, args: Record<string, unknown> = {}) {
    setError('');
    try {
      await invoke(command, args);
      await refresh();
      return true;
    } catch (reason) {
      fail(reason);
      return false;
    }
  }
  function pref<K extends keyof Preferences>(name: K, value: Preferences[K]) {
    setData((previous) => ({ ...previous, preferences: { ...previous.preferences, [name]: value } }));
    void invoke('preference', { key: name, value }).catch(fail);
  }
  async function savePreference<K extends 'appearance' | 'layout' | 'home'>(name: K, value: Preferences[K]) {
    await invoke('preference', { key: name, value });
    setData((previous) => ({ ...previous, preferences: { ...previous.preferences, [name]: value } }));
  }
  async function saveAppearance(value: Appearance) {
    if (appearanceBusy()) return;
    setAppearanceBusy(true);
    setError('');
    try {
      await savePreference('appearance', value);
      setThemePreview(null);
    } catch (reason) {
      fail(reason);
    } finally {
      setAppearanceBusy(false);
    }
  }
  function setThemeMode(mode: AppearanceMode) {
    setThemePreview(null);
    void saveAppearance({ ...appearance(), mode });
  }
  function applyThemePreview() {
    if (!themePreview()) return;
    const slot = themePreview()!.light ? 'light' : 'dark';
    void saveAppearance({
      ...appearance(),
      mode: appearance().mode === 'system' ? 'system' : slot,
      [slot]: themePreview()!.id,
    });
  }
  async function saveLayout(value: Layout) {
    if (layoutBusy()) return;
    setLayoutBusy(true);
    setError('');
    try {
      await savePreference('layout', value);
    } catch (reason) {
      fail(reason);
    } finally {
      setLayoutBusy(false);
    }
  }
  async function editShortcut(edit: ShortcutEdit, revision: number) {
    try {
      const saved = await invoke<ShortcutState>('update_shortcut', { revision, edit });
      setData((previous) => ({
        ...previous,
        preferences: { ...previous.preferences, keyboardShortcuts: saved },
      }));
    } catch (reason) {
      if (String(reason).includes('another window')) await refresh().catch(fail);
      throw reason;
    }
  }
  function chooseSettings(section: string) {
    setSettings(section);
    setKey('');
    setProviderStatus('');
    setThemePreview(null);
  }
  async function scopedPref<
    K extends
      | 'searchShortcuts'
      | 'activityViews'
      | 'nvidiaAllowed'
      | 'automaticMemory'
      | 'reviewPlans'
      | 'publicPages'
      | 'localSchedules'
      | 'hostedProviders',
  >(key: K, value: Preferences[K]) {
    if (!active()) return false;
    return action('preference', { key: `${key}:${active()}`, value });
  }
  async function setWorkspacePolicy(
    key: 'nvidiaAllowed' | 'automaticMemory' | 'reviewPlans' | 'publicPages' | 'localSchedules',
    value: boolean,
  ) {
    if (scopePolicyBusy()) return;
    setScopePolicyBusy(true);
    try {
      await scopedPref(key, value);
    } finally {
      setScopePolicyBusy(false);
    }
  }
  function navigate(next: string) {
    if (next !== 'files') setProposal(undefined);
    if (next === 'artifacts') next = 'library';
    searchControl?.close();
    setWidget(false);
    setError('');
    setTarget('');
    setForm('');
    setThemePreview(null);
    setApprovalReturn(null);
    if (next === 'chats' && route() !== 'chats') {
      setChat('');
      setPicker(false);
      setExtra('');
    }
    if (next === 'activity') setTab('history');
    go(next);
  }
  function openNvidiaSettings() {
    if (!active()) return;
    const origin = { route: route(), widget: widget(), workspace: active()! };
    navigate('settings');
    chooseSettings('providers');
    setSetupModel({ ...model(), provider: 'nvidia' });
    setExtra('');
    setApprovalReturn(origin);
    requestAnimationFrame(() => document.getElementById('setting-nvidia')?.focus());
  }
  function returnFromApproval() {
    if (!approvalReturn() || approvalReturn()!.workspace !== active()) return;
    go(approvalReturn()!.route);
    setWidget(approvalReturn()!.widget);
    setApprovalReturn(null);
    requestAnimationFrame(() => prompt?.focus());
  }
  function openActivity(next: Tab, id = '') {
    navigate('activity');
    detailReturn = null;
    setGlobal(false);
    setActivityQuery('');
    setActivityRange(0);
    setActivityView('');
    setViewName(null);
    setTab(next);
    setTarget(id);
  }
  function openChat(item: Chat, withinWidget = false) {
    if (!withinWidget) navigate('chats');
    setProject(item.project);
    setChat(item.id);
    setPicker(false);
    setExtra('');
    setChatOptions(false);
  }
  function toggleWidget() {
    if (widget()) {
      setWidget(false);
      requestAnimationFrame(() => {
        const origin = widgetReturn;
        if (origin?.isConnected) origin.focus();
      });
    } else {
      widgetReturn = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      searchControl?.close();
      setWidget(true);
    }
  }
  function handoffChat() {
    setWidget(false);
    go('chats');
    requestAnimationFrame(() => prompt?.focus());
  }
  function addReference(item: SearchResult) {
    setReferences((items) => ({
      ...items,
      [channel()]: [...new Set([...(items[channel()] || []), item.title])],
    }));
    if (route() !== 'chats' && !widget()) toggleWidget();
    requestAnimationFrame(() => prompt?.focus());
  }
  async function switchWorkspace(id: string) {
    if (!(await action('activate_workspace', { id }))) return;
    setChat('');
    setProject(null);
    setProjectFilter('all');
    setPicker(false);
    setPermission('');
    setKey('');
    setAccount('');
    setProviderStatus('');
    setActivityView('');
    setActivityQuery('');
    setActivityRange(0);
    navigate('home');
  }
  function newChat(next = project()) {
    setChat('');
    setProject(next);
    setPicker(false);
    setChatOptions(false);
    setExtra('');
    setPermission('');
    setPlan(false);
    queueMicrotask(() => prompt?.focus());
  }

  onMount(() => {
    void refresh().catch(fail);
  });
  onMount(() => {
    const system = matchMedia('(prefers-color-scheme: dark)');
    const update = () => setSystemDark(system.matches);
    system.addEventListener('change', update);
    onCleanup(() => system.removeEventListener('change', update));
  });
  createEffect(
    on([() => theme(), () => preset(), () => route(), () => loaded(), () => themePreview()], () => {
      applyAppearance(theme(), preset());
      contours(canvas);
      if (loaded() && !themePreview()) {
        try {
          localStorage.setItem('wayfinder.display', JSON.stringify({ theme: theme(), preset: preset() }));
        } catch {
          /* Optional practice-window mirror */
        }
      }
    }),
  );
  onMount(() => {
    const resize = () => contours(canvas);
    window.addEventListener('resize', resize);
    onCleanup(() => window.removeEventListener('resize', resize));
  });
  createEffect(
    on([() => active(), () => chat(), () => data().chats], () => {
      setMessages([]);
      if (!active() || !chat()) return;
      let current = true;
      void invoke<Message[]>('messages', { workspace: active(), id: chat() })
        .then((value) => {
          if (current) setMessages(value);
        })
        .catch((reason) => {
          if (current) fail(reason);
        });
      onCleanup(() => {
        current = false;
      });
    }),
  );
  createEffect(
    on([() => messages(), () => pending()], () => {
      if (scroll) scroll.scrollTop = scroll.scrollHeight;
    }),
  );
  createEffect(
    on([() => route()], () => {
      setLibrary([]);
      if (!['agents', 'skills', 'tools'].includes(route())) return;
      let current = true;
      void invoke<ReturnType<typeof library>>('resources', { kind: route() })
        .then((value) => {
          if (current) setLibrary(value);
        })
        .catch(fail);
      onCleanup(() => {
        current = false;
      });
    }),
  );
  createEffect(
    on([() => route(), () => active(), () => selectedTask()], () => {
      setTaskHistory(null);
      if (route() !== 'activity' || !active() || !selectedTask()) return;
      let current = true;
      const scope = `${active()}/${selectedTask()!.id}`;
      void invoke<TaskEvent[]>('task_history', { workspace: active(), task: selectedTask()!.id })
        .then((items) => {
          if (current) setTaskHistory({ scope, items });
        })
        .catch(() => {
          if (current) setTaskHistory({ scope, items: [], error: true });
        });
      onCleanup(() => {
        current = false;
      });
    }),
  );
  createEffect(
    on([() => widget(), () => loaded()], () => {
      if (widget() && loaded()) (prompt || widgetHeader)?.focus();
    }),
  );
  createEffect(
    on(
      [
        () => widget(),
        () => shortcuts(),
        () => loaded(),
        () => themePreview(),
        () => appearanceBusy(),
        () => route(),
      ],
      () => {
        const keyboard = (e: KeyboardEvent) => {
          if (e.defaultPrevented || e.isComposing || document.querySelector('dialog[open]')) return;
          if (e.key === 'Escape') {
            if (searchControl?.close(true)) {
              e.preventDefault();
              return;
            }
            if (widget()) {
              e.preventDefault();
              toggleWidget();
              return;
            }
            if (themePreview() && !appearanceBusy()) {
              e.preventDefault();
              setThemePreview(null);
            }
            return;
          }
          if (!loaded()) return;
          const binding = pressedBinding(e);
          if (!binding) return;
          const compatible =
            e.metaKey && !e.ctrlKey && !e.altKey && e.key.toLowerCase() === 'k'
              ? binding.replace('Win+', 'Ctrl+')
              : null;
          const match = commands.find(
            (command) =>
              bindingFor(shortcuts(), command.id) === binding ||
              (compatible === command.binding &&
                ['search', 'destinations'].includes(command.id) &&
                !Object.hasOwn(shortcuts().overrides, command.id)),
          );
          if (!match) return;
          e.preventDefault();
          if (match.id === 'search' || match.id === 'destinations')
            searchControl?.open(match.id === 'search' ? 'all' : 'pages');
          if (match.id === 'quick-chat') toggleWidget();
          if (match.id === 'settings') navigate('settings');
        };
        window.addEventListener('keydown', keyboard);
        onCleanup(() => window.removeEventListener('keydown', keyboard));
      },
    ),
  );

  const [review, setReview] = createSignal<{
    channel: string;
    title: string;
    text: string;
    source: SourceBatch | false;
    edited?: boolean;
    request: string;
    fingerprint?: string;
  } | null>(null);
  const copyTooLarge = createMemo(
    () => !!review() && new TextEncoder().encode(review()!.text).length > 1048576,
  );
  const [phrase, setPhrase] = createSignal('');
  const [savingCopy, setSavingCopy] = createSignal(false);
  const [copyError, setCopyError] = createSignal('');
  let reviewDialog = null as HTMLDialogElement | null;
  const reviewChannel = createMemo(() => review()?.channel);
  createEffect(
    on([channel, reviewChannel], () => {
      if (review()?.channel !== channel()) {
        setReview(null);
        return;
      }
      if (review()) {
        setCopyError('');
        reviewDialog?.showModal();
      }
    }),
  );
  let readVersion = 0;
  const [pageUrl, setPageUrl] = createSignal('');
  const [readingPage, setReadingPage] = createSignal(false);
  createEffect(
    on([() => channel()], () => {
      readVersion++;
      setPageUrl('');
    }),
  );
  const [chosenLinks, setChosenLinks] = createSignal<string[]>([]);
  async function reviewPage(address: string | string[] = pageUrl(), previous?: SourceBatch) {
    const startChannel = channel(),
      startActive = active(),
      startReview = review();
    if (!startActive || readingPage()) return;
    const version = ++readVersion;
    const urls = Array.isArray(address) ? address : [address.trim()];
    setReadingPage(true);
    try {
      const results = await invoke<Array<{ text: string; links: string[]; error?: string }>>('public_pages', {
        workspace: startActive,
        urls,
      });
      const source: SourceBatch = {
        sources: [...(previous?.sources || [])],
        skipped: [...(previous?.skipped || [])],
      };
      for (const [index, result] of results.entries()) {
        if (version !== readVersion || channel() !== startChannel) return;
        const url = urls[index],
          position = source.sources.length + source.skipped.length + 1;
        try {
          if (result.error) throw Error(result.error);
          const batch = await readSources([new File([result.text], new URL(url).hostname + '.txt')]);
          source.sources.push({ ...batch.sources[0], position, url, links: result.links });
        } catch (error) {
          source.skipped.push({ name: url, position, reason: String(error) });
        }
      }
      if (version !== readVersion || channel() !== startChannel) return;
      if (!source.sources.length) throw Error(source.skipped.map(skippedLine).join('\n'));
      setChosenLinks([]);
      setExtra('');
      setPhrase('');
      setCopyError('');
      setReview({
        channel: startChannel,
        request: crypto.randomUUID().replaceAll('-', ''),
        title: previous && startReview ? startReview.title : 'Web research',
        text: sourcePacket(source),
        source,
      });
      setPageUrl('');
    } catch (reason) {
      if (channel() === startChannel) previous ? setCopyError(String(reason)) : fail(reason);
    } finally {
      setReadingPage(false);
    }
  }
  async function reviewFiles(files: File[]) {
    const startChannel = channel(),
      startActive = active();
    const version = ++readVersion;
    setError('');
    if (!startActive) throw Error('Choose a workspace first.');
    const source = await readSources(files, (format, bytes) =>
      documentText(startActive, format, bytes),
    ).catch((reason) => {
      if (version === readVersion && channel() === startChannel) fail(reason);
    });
    if (!source || version !== readVersion || channel() !== startChannel) return;
    setExtra('');
    setPhrase('');
    setReview({
      channel: startChannel,
      request: crypto.randomUUID().replaceAll('-', ''),
      title: 'Source notes',
      text: sourcePacket(source),
      source,
    });
  }
  async function reviewWorkflowCopy(task: string) {
    const startChannel = channel(),
      startActive = active();
    if (!startActive) return;
    try {
      const result = await invoke<{ id: string; document?: { item: LibraryItem } }>('review_workflow_copy', {
        workspace: startActive,
        task,
      });
      if (channel() !== startChannel) return;
      if (result.document) openDocument(startActive, result.document.item.id);
      else await resumeCopy(result.id);
      await refresh();
    } catch (reason) {
      fail(reason);
    }
  }
  async function resumeCopy(task: string) {
    const startChannel = channel(),
      startActive = active();
    if (!startActive) return;
    try {
      const result = await invoke<{ draft: { name: string; text: string }; message: string }>(
        'library_command',
        {
          request: { action: 'review_copy', workspace: startActive, task },
        },
      );
      if (channel() === startChannel)
        setReview({
          channel: startChannel,
          request: task,
          fingerprint: result.message,
          title: result.draft.name,
          text: result.draft.text,
          source: false,
        });
    } catch {
      fail('This review is unavailable. Check Activity for the latest decision.');
      void refresh().catch(fail);
    }
  }
  async function saveReviewedCopy(mode: 'save' | 'later' | 'decline' = 'save') {
    const startChannel = channel(),
      startActive = active(),
      startReview = review();
    if (!startActive || !startReview || savingCopy() || startReview.channel !== startChannel) return;
    setSavingCopy(true);
    setCopyError('');
    try {
      const request = startReview.fingerprint
        ? {
            action: 'decide_copy',
            workspace: startActive,
            task: startReview.request,
            fingerprint: startReview.fingerprint,
            approve: mode === 'save',
          }
        : {
            action: 'create_draft_copy',
            workspace: startActive,
            request_id: startReview.request,
            defer: mode === 'later',
            name: startReview.title.trim(),
            text: startReview.text,
          };
      const result = await invoke<{ document: { item: LibraryItem } | null }>('library_command', { request });
      if (channel() === startChannel) {
        setReview(null);
        setWidget(false);
        if (result.document) openDocument(startActive, result.document.item.id);
        else openActivity(mode === 'later' ? 'needs_attention' : 'cancelled', startReview.request);
      }
      void refresh().catch(fail);
    } catch {
      setCopyError('Could not confirm this change. Check Activity before starting another copy.');
      void refresh().catch(fail);
    } finally {
      setSavingCopy(false);
    }
  }
  async function send(event: SubmitEvent) {
    const startChannel = channel(),
      startActive = active(),
      startModel = model(),
      startPlan = plan(),
      startNvidiaModel = nvidiaModel(),
      startPermission = permission(),
      startModelRoute = modelRoute(),
      startChat = chat(),
      startProject = project(),
      startDraft = draft();
    event.preventDefault();
    if (!startActive || !startDraft.trim() || pending()[startChat] || sending.has(startChannel)) return;
    const workspaceId = startActive,
      originalDraft = startDraft,
      previous = startChannel;
    let text = startDraft.trim();
    if (/^\/agent(?:\s|$)/.test(text)) {
      try {
        text = plannerPrompt(text.slice(6));
      } catch (reason) {
        fail(reason);
        return;
      }
    }
    if (/^\/files(?:\s|$)/.test(text)) {
      try {
        text = filePrompt(text.slice(6));
      } catch (reason) {
        fail(reason);
        return;
      }
    }
    const localCommand = /^\/(remember|recall|forget)(?:\s|$)/.test(text);
    const multi = /^\/steps(?:\s|$)/.test(text);
    const team = /^\/team(?:\s|$)/.test(text);
    const needsReview = team || multi || (!localCommand && data().preferences.reviewPlans);
    const steps = multi
      ? text
          .slice(6)
          .split(/\r?\n/)
          .map((line) => line.trim())
          .filter(Boolean)
      : [text];
    if (multi && !steps.length) {
      fail('Enter one instruction per line after /steps.');
      return;
    }
    if (!startModel.id && !localCommand) {
      setPicker(true);
      fail('Select a model.');
      return;
    }
    if (!localCommand && startNvidiaModel && !nvidiaAllowed()) {
      openNvidiaSettings();
      return;
    }
    if (!localCommand && !modelAllowed()) {
      setExtra('permissions');
      fail('Allow this provider in Security for the current workspace first.');
      return;
    }
    if (
      !needsReview &&
      !localCommand &&
      !startNvidiaModel &&
      startModel.provider !== 'ollama' &&
      startPermission !== startModelRoute
    ) {
      setExtra('permissions');
      fail('Review and allow this provider for the chat.');
      return;
    }
    let id = startChat,
      requestChannel = previous;
    sending.add(previous);
    try {
      setError('');
      if (!id) {
        id = await invoke<string>('create_chat', { workspace: workspaceId, project: startProject });
        requestChannel = `${workspaceId}/${id}`;
        sending.add(requestChannel);
        if (channel() === previous) setChat(id);
        const next = requestChannel;

        setReferences((values) => ({ ...values, [next]: values[previous] || [], [previous]: [] }));
        if (startModel.id)
          await invoke('update_chat', { workspace: workspaceId, id, key: 'model', value: startModel });
      }
      const next = requestChannel;
      if (needsReview) {
        const request = {
          workspace: workspaceId,
          chat: id,
          provider: startModel.provider,
          model: startModel.id,
          endpoint: startModel.endpoint || '',
          variant: startModel.variant || '',
          plan: startPlan,
          team,
          text: team ? text.slice(5).trim() : '',
        };
        const task = await invoke<string>('draft_workflow', { request, steps });
        setExtra('');
        setWidget(false);
        setDrafts((values) => ({
          ...values,
          [previous]: values[previous] === originalDraft ? '' : values[previous] || '',
        }));
        openActivity('needs_attention', task);
        return;
      }
      setDrafts((values) => {
        const remaining = values[previous] === originalDraft ? '' : values[previous] || '';
        return {
          ...values,
          [previous]: '',
          [next]: next === previous ? remaining : values[next] || remaining,
        };
      });
      setPending((values) => ({ ...values, [id]: text }));
      await invoke('send', {
        request: {
          workspace: workspaceId,
          chat: id,
          provider: startModel.provider,
          model: startModel.id,
          endpoint: startModel.endpoint || '',
          variant: startModel.variant || '',
          allow_remote: !startNvidiaModel && startPermission === startModelRoute,
          plan: startPlan,
          text,
        },
      });
    } catch (reason) {
      const failed = requestChannel;
      fail(reason);
      setDrafts((values) => ({ ...values, [failed]: values[failed] || originalDraft }));
    } finally {
      sending.delete(previous);
      sending.delete(requestChannel);
      if (id) {
        setPending((values) => {
          const next = { ...values };
          delete next[id];
          return next;
        });
      }
      void refresh().catch(fail);
    }
  }

  async function choose(item: Model, target: 'chat' | 'settings') {
    const startChannel = channel(),
      startActive = active(),
      startChat = chat();
    pref('recent', [item, ...(data().preferences.recent || []).filter((m) => !same(m, item))].slice(0, 8));
    if (target === 'settings') {
      pref('defaultModel', item);
      return;
    }
    if (startChat && startActive) {
      if (
        !(await action('update_chat', { workspace: startActive, id: startChat, key: 'model', value: item }))
      )
        return;
    } else setOverride((values) => ({ ...values, [startChannel]: item }));
    if (channel() === startChannel) {
      setPermission('');
      setPicker(false);
    }
  }
  async function configure(operation: string, item = setupModel()) {
    if (!active() || providerBusy()) return;
    const owner = active();
    setProviderBusy(true);
    setProviderStatus('Checking…');
    setError('');
    try {
      const response = await invoke<{
        configured?: boolean;
        google_configured?: boolean;
        gmail_connected?: boolean;
      }>('provider', {
        request: {
          workspace: active(),
          provider: item.provider,
          endpoint: item.endpoint || '',
          operation,
          account: account(),
          key: key(),
        },
      });
      const summary =
        operation === 'google_status'
          ? response.google_configured
            ? 'Google Workspace setup is available.'
            : 'Google Workspace OAuth client is required.'
          : operation.startsWith('gmail_')
            ? response.gmail_connected
              ? 'Gmail verified for this workspace.'
              : 'Gmail could not be verified.'
            : operation === 'save_key'
              ? 'API key saved in Windows credential storage.'
              : operation === 'remove_key'
                ? 'API key removed.'
                : response.configured
                  ? 'Provider credentials are available.'
                  : 'Provider credentials are required.';
      if (active() !== owner) return;
      setProviderStatus(summary);
      setKey('');
      await refresh();
    } catch (reason) {
      if (active() === owner) {
        setProviderStatus('');
        setKey('');
        fail(reason);
      }
    } finally {
      setProviderBusy(false);
    }
  }
  function openDocument(workspace: string, id: string) {
    navigate('library');
    setDocumentRequest({ workspace, id, nonce: Date.now() });
  }
  async function openWorkspaceTask(workspace: string, id: string) {
    if (workspace !== active()) return;
    openActivity('history', id);
  }
  async function openWorkspaceChat(workspace: string, id: string) {
    if (workspace !== active()) return;
    navigate('chats');
    setProject(null);
    setChat(id);
  }

  const routeIcons: Record<string, Glyph> = Object.fromEntries(
    [
      ...routes,
      ...resources,
      ['workspaces', 'Workspaces', 'layers'],
      ['connections', 'Connections', 'link'],
    ].map(([id, , icon]) => [id, icon]),
  ) as Record<string, Glyph>;
  const searchRecords = createMemo<SearchResult[]>(() => [
    ...Object.entries(names).map(([id, title]): SearchResult => ({
      key: 'page-' + id,
      title,
      kind: 'Page',
      icon: routeIcons[id] || 'sliders',
      pinnable: id === 'browser' || id === 'automations',
      open: () => navigate(id),
    })),
    {
      key: 'settings-models',
      title: 'Models',
      kind: 'Settings',
      icon: 'chip',
      open: () => {
        navigate('settings');
        setSettings('models');
      },
    },
    {
      key: 'settings-theme',
      title: 'Appearance and themes',
      kind: 'Settings',
      icon: 'sun',
      open: () => {
        navigate('settings');
        setSettings('general');
      },
    },
    {
      key: 'settings-shortcuts',
      title: 'Keyboard shortcuts',
      kind: 'Settings',
      icon: 'sliders',
      open: () => {
        navigate('settings');
        chooseSettings('shortcuts');
      },
    },
    {
      key: 'settings-layout',
      title: 'Panel layout',
      kind: 'Settings',
      icon: 'panel',
      open: () => {
        navigate('settings');
        chooseSettings('layout');
      },
    },
    ...data().workspaces.map((w): SearchResult => ({
      key: 'workspace-' + w.id,
      title: w.name,
      kind: 'Workspace',
      icon: 'layers',
      pinnable: true,
      detail: w.id === active() ? 'Active workspace' : undefined,
      open: () => {
        navigate('workspaces');
        setTarget(w.id);
      },
    })),
    ...data().projects.map((p): SearchResult => ({
      key: 'project-' + p.id,
      title: p.name,
      kind: 'Project',
      icon: 'folder',
      pinnable: true,
      open: () => {
        navigate('chats');
        newChat(p.id);
      },
    })),
    ...data().tasks.map((t): SearchResult => ({
      key: 'task-' + t.id,
      title: t.title,
      kind: 'Task',
      icon: t.state === 'needs_attention' ? 'alert' : 'activity',
      detail: t.stage || activityLabel(t.state),
      status: activityLabel(t.state),
      pinnable: true,
      reference: true,
      open: () => openActivity(taskTab(t.state), t.id),
    })),
    ...data().events.map((e): SearchResult => ({
      key: 'event-' + e.id,
      title: e.summary,
      kind: 'Activity',
      icon: 'clock',
      detail: e.when,
      open: () => openActivity('history', e.id),
    })),
    ...data()
      .chats.filter((c) => !c.archived)
      .map((c): SearchResult => ({
        key: 'chat-' + c.id,
        title: c.title,
        kind: 'Chat',
        icon: 'chat',
        detail: data().projects.find((p) => p.id === c.project)?.name || workspace()?.name,
        pinnable: true,
        open: () => openChat(c),
        extra: {
          label: 'Open in Widget',
          run: () => {
            openChat(c, true);
            if (!widget()) toggleWidget();
          },
        },
      })),
    ...data().library.map((a): SearchResult => ({
      key: 'artifact-' + a.id,
      title: a.name,
      kind: 'Document',
      icon: 'file',
      detail: workspace()?.name,
      pinnable: true,
      reference: true,
      open: () => active() && openDocument(active()!, a.id),
    })),
  ]);

  const nav = (id: string, title: string, glyph: Glyph) => (
    <button
      type="button"
      class="nav-button"
      aria-label={title}
      title={title}
      aria-keyshortcuts={id === 'settings' ? ariaKeys(bindingFor(shortcuts(), 'settings')) : undefined}
      aria-current={route() === id ? 'page' : undefined}
      onClick={() => navigate(id)}
    >
      <Icon name={glyph} />
      <span class="nav-label">{title}</span>
    </button>
  );
  const agendaTime = (stamp: string | null) => {
    if (!stamp) return null;
    const instant = new Date(stamp.replace(' ', 'T'));
    const label = Number.isNaN(instant.getTime())
      ? stamp
      : instant.toLocaleDateString() === new Date().toLocaleDateString()
        ? instant.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })
        : instant.toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
    return (
      <time class="item-time" title={stamp}>
        {label}
      </time>
    );
  };
  const taskItem = (t: Task, selectedTab: Tab) => (
    <li class="item">
      <button class="item-btn" onClick={() => openActivity(selectedTab, t.id)}>
        <span class="item-token">
          <span class="dot" />
        </span>
        <span class="truncate">
          <strong class="item-name truncate">{t.title}</strong>
          <span class="item-sub truncate">{t.stage || workspace()?.name}</span>
        </span>
        {agendaTime(t.recorded)}
      </button>
    </li>
  );
  function renderHome() {
    const list = createMemo(() =>
      homeCards().filter((card) => card.visible && Object.hasOwn(cards, card.id)),
    );
    const current = new Date();
    const greeting =
      current.getHours() < 12 ? 'Good morning' : current.getHours() < 18 ? 'Good afternoon' : 'Good evening';
    const visibleTasks = createMemo(() =>
      data().tasks.filter(
        (t) =>
          (projectFilter() === 'all' || t.project === projectFilter()) &&
          (!t.recorded || Date.parse(t.recorded.replace(' ', 'T')) >= Date.now() - days() * 86400000),
      ),
    );
    const recent = createMemo(() =>
      data().events.filter((e) => Date.parse(e.when.replace(' ', 'T')) >= Date.now() - days() * 86400000),
    );
    const relatedTask = createMemo(() =>
      chat() ? visibleTasks().find((t) => t.conversation === chat()) : undefined,
    );
    const section = ({ id }: HomeCard) => {
      const [title, glyph, emptyText] = cards[id];
      const items = visibleTasks().filter((task) => task.state === id);
      const projects = data().projects.filter((p) => projectFilter() === 'all' || p.id === projectFilter());
      const count =
        id === 'overview'
          ? projects.length
          : id === 'connections'
            ? data().connections.length
            : id === 'recent_activity'
              ? recent().length
              : items.length;
      const activityTab = taskTab(id);
      const latest =
        id === 'connections'
          ? recent().find((event) => /connection|provider|gmail/i.test(event.kind))
          : undefined;
      const openCard = () =>
        id === 'widget'
          ? toggleWidget()
          : id === 'overview'
            ? navigate('workspaces')
            : id === 'connections'
              ? navigate('connections')
              : openActivity(activityTab);
      return (
        <section
          class={[
            'card',
            id === 'overview'
              ? 'home-wide'
              : id === 'connections'
                ? 'home-connections'
                : id === 'widget'
                  ? 'home-widget'
                  : '',
          ].join(' ')}
          aria-label={title}
          data-section={id}
        >
          <div class="card-heading">
            <span
              class={
                'tile-icon ' +
                (id === 'needs_attention'
                  ? 'attention'
                  : id === 'completed'
                    ? 'done'
                    : id === 'scheduled'
                      ? 'scheduled'
                      : '')
              }
            >
              <Icon name={glyph} size="sm" />
            </span>
            <h3>{id === 'widget' ? 'Quick Chat' : title}</h3>
            {id !== 'widget' && <span class="count">{count}</span>}
            <Square label={'View ' + title} glyph="right" action={openCard} />
          </div>
          {id === 'widget' ? (
            <>
              <p class="card-empty">{activeChat()?.title || 'Open the Chats composer for this workspace.'}</p>
              <div class="row wrap-actions">
                <Button primary glyph="chat" action={toggleWidget}>
                  Open Quick Chat
                </Button>
                {quickChatBinding() && <kbd>{keyLabel(quickChatBinding())}</kbd>}
              </div>
              {relatedTask() && (
                <ul class="items">{taskItem(relatedTask()!, taskTab(relatedTask()!.state))}</ul>
              )}
            </>
          ) : count === 0 ? (
            <p class="card-empty">{active() ? emptyText : 'Choose a workspace to see its records.'}</p>
          ) : (
            <ul class="items">
              {id === 'overview'
                ? projects.map((p) => {
                    const total = data().chats.filter((c) => c.project === p.id && !c.archived).length;
                    return (
                      <li class="item">
                        <button
                          class="item-btn"
                          onClick={() => {
                            navigate('chats');
                            newChat(p.id);
                          }}
                        >
                          <span class="item-token">
                            <Icon name="folder" size="sm" />
                          </span>
                          <span class="item-name truncate">{p.name}</span>
                          <span class="badge">
                            {total} {total === 1 ? 'chat' : 'chats'}
                          </span>
                        </button>
                      </li>
                    );
                  })
                : id === 'connections'
                  ? data().connections.map((c) => (
                      <li class="item">
                        <button class="item-btn" onClick={() => navigate('connections')}>
                          <span class="item-token">
                            <Icon name="link" size="sm" />
                          </span>
                          <span>
                            <strong class="item-name">
                              {c.service} · {c.account}
                            </strong>
                            <span class="item-sub">{workspace()?.name}</span>
                          </span>
                          <span class="badge badge-done">Verified {date(c.verified)}</span>
                        </button>
                      </li>
                    ))
                  : id === 'recent_activity'
                    ? recent()
                        .slice(0, 3)
                        .map((event) => (
                          <li class="item">
                            <button class="item-btn" onClick={() => openActivity('history', event.id)}>
                              <span class="item-token">
                                <Icon name="clock" size="sm" />
                              </span>
                              <span class="item-name truncate">{event.summary}</span>
                              {agendaTime(event.when)}
                            </button>
                          </li>
                        ))
                    : items.slice(0, 3).map((t) => taskItem(t, activityTab))}
            </ul>
          )}
          <div class="home-activity-link" hidden={id === 'widget' ? !relatedTask() : !count}>
            {(id === 'overview' || id === 'connections') && latest && (
              <button type="button" class="truncate" onClick={() => openActivity('history', latest.id)}>
                {latest.summary}
              </button>
            )}
            <button
              type="button"
              aria-label={'Open Activity for ' + title}
              onClick={() =>
                relatedTask() && id === 'widget'
                  ? openActivity(taskTab(relatedTask()!.state), relatedTask()!.id)
                  : openActivity(activityTab)
              }
            >
              Open in Activity <Icon name="right" size="sm" />
            </button>
          </div>
        </section>
      );
    };
    const split = list().findIndex(({ id }) =>
      ['overview', 'connections', 'recent_activity', 'widget'].includes(id),
    );
    const columns =
      split > 0 &&
      list()
        .slice(split)
        .every(({ id }) => ['overview', 'connections', 'recent_activity', 'widget'].includes(id));
    const waiting = visibleTasks().filter((task) => task.state === 'needs_attention').length;
    return (
      <div class="page agenda">
        <section class="agenda-intro">
          <canvas
            ref={(el) => {
              canvas = el;
            }}
            aria-hidden="true"
          />
          <div class="agenda-meta">
            <button onClick={() => navigate('workspaces')}>{workspace()?.name || 'Choose workspace'}</button>{' '}
            ·{' '}
            <time>
              {new Intl.DateTimeFormat(undefined, { dateStyle: 'full', timeStyle: 'short' }).format(current)}
            </time>
          </div>
          <h1>
            {greeting}
            {data().preferences.profile ? ', ' + data().preferences.profile : ''}
          </h1>
          <p>
            {!active()
              ? 'Choose a workspace to get started.'
              : waiting
                ? waiting + (waiting === 1 ? ' task needs' : ' tasks need') + ' your attention.'
                : 'No tasks need attention in this view.'}
          </p>
        </section>
        <div class="overview-heading">
          <Button glyph="sliders" action={() => navigate('customize')}>
            Customize Home
          </Button>
          <div class="filters">
            <label class="select-wrap">
              <Icon name="folder" size="sm" />
              <span class="sr-only">Project overview filter</span>
              <select value={projectFilter()} onInput={(e) => setProjectFilter(e.target.value)}>
                <option value="all">All projects</option>
                {data().projects.map((p) => (
                  <option value={p.id}>{p.name}</option>
                ))}
              </select>
            </label>
            <label class="select-wrap">
              <Icon name="calendar" size="sm" />
              <span class="sr-only">History range</span>
              <select value={days()} onInput={(e) => setDays(Number(e.target.value))}>
                {[1, 7, 14, 30].map((n) => (
                  <option value={n}>{n === 1 ? 'Last 24 hours' : `Last ${n} days`}</option>
                ))}
              </select>
            </label>
          </div>
        </div>
        <div class={columns ? 'agenda-list paired' : 'agenda-list'}>
          <div>
            {list()
              .slice(0, columns ? split : list().length)
              .map(section)}
          </div>
          {columns && <div>{list().slice(split).map(section)}</div>}
        </div>
        {!list().length && <p class="card-empty">Show cards in Customize Home.</p>}
      </div>
    );
  }

  function chooseActivityItem(id: string, origin: HTMLElement) {
    detailReturn = origin;
    setTarget(id);
  }
  function closeActivityItem() {
    setTarget('');
    requestAnimationFrame(() => {
      const origin = detailReturn;
      if (origin?.isConnected) origin.focus();
      else document.getElementById('activity-filter')?.focus();
    });
  }
  function applyActivityView(view: ActivityView) {
    setActivityView(view.id);
    setActivityQuery(view.query);
    setGlobal(view.global);
    setHistoryMode(view.mode);
    setTab(view.tab);
    setActivityRange(view.range || 0);
    setTarget('');
  }
  async function saveActivityView(event: SubmitEvent) {
    event.preventDefault();
    const name = viewName()?.trim();
    if (!name) return;
    const views = data().preferences.activityViews || [];
    const prior = views.find((view) => view.name.toLocaleLowerCase() === name.toLocaleLowerCase());
    if (!prior && views.length >= 48) {
      fail('This workspace already has 48 Activity views.');
      return;
    }
    const view: ActivityView = {
      id: prior?.id || crypto.randomUUID(),
      name,
      tab: tab(),
      query: activityQuery(),
      global: global(),
      mode: historyMode(),
      range: activityRange(),
    };
    if (await scopedPref('activityViews', [...views.filter((item) => item.id !== view.id), view])) {
      setViewName(null);
      applyActivityView(view);
    }
  }

  function renderActivity() {
    const query = createMemo(() => activityQuery().trim().toLocaleLowerCase());
    const matches = (...parts: (string | null)[]) =>
      parts.some((part) => part?.toLocaleLowerCase().includes(query()));
    const withinRange = (stamp: string | null) =>
      !activityRange() ||
      (stamp !== null && Date.parse(stamp.replace(' ', 'T')) >= Date.now() - activityRange() * 86400000);
    const history = createMemo(() =>
      (global() ? data().globalEvents : data().events).filter(
        (e) => matches(e.summary, e.workspace, e.kind) && withinRange(e.when),
      ),
    );
    const tasks = createMemo(() =>
      data().tasks.filter(
        (t) =>
          t.state === tab() && matches(t.title, t.stage, activityLabel(t.state)) && withinRange(t.recorded),
      ),
    );
    const live = createMemo(() =>
      data().tasks.filter(
        (task) =>
          ['running', 'needs_attention'].includes(task.state) &&
          matches(task.title, task.stage) &&
          withinRange(task.recorded),
      ),
    );
    const views = createMemo(() => data().preferences.activityViews || []);
    const linkedTask = createMemo(() =>
      selectedEvent() && data().events.some((e) => e.id === selectedEvent()!.id)
        ? data().tasks.find((t) => t.id === selectedEvent()!.task)
        : undefined,
    );
    const linkedChat = createMemo(() =>
      selectedTask()?.conversation
        ? data().chats.find((item) => item.id === selectedTask()!.conversation && !item.archived)
        : undefined,
    );
    const details = createMemo(() =>
      selectedTask() && taskHistory()?.scope === active() + '/' + selectedTask()!.id ? taskHistory() : null,
    );
    const taskRow = (task: Task) => (
      <li class="item">
        <button
          class="item-btn"
          type="button"
          aria-current={target() === task.id || undefined}
          onClick={(event) => chooseActivityItem(task.id, event.currentTarget)}
        >
          <span class="tile-icon">
            <Icon name={task.state === 'needs_attention' ? 'alert' : 'activity'} size="sm" />
          </span>
          <span class="truncate">
            <strong class="item-name truncate">{task.title}</strong>
            <span class="item-sub">
              {task.due ? new Date(task.due).toLocaleString() : task.stage || activityLabel(task.state)}
            </span>
          </span>
          <time class="item-time">{task.recorded}</time>
        </button>
      </li>
    );
    return (
      <div class="page activity-page">
        <div class="page-heading">
          <div>
            <h1>Activity</h1>
            <p class="small">
              {tab() === 'history' && global()
                ? 'All workspaces'
                : workspace()?.name || 'No workspace selected'}
            </p>
          </div>
          {target() && <Button action={closeActivityItem}>Show all</Button>}
        </div>
        <div class="page-tabs" aria-label="Activity sections">
          {Object.entries(tabs).map(([key, title]) => (
            <button
              type="button"
              class={'btn ' + (tab() === key ? 'selected' : '')}
              aria-pressed={tab() === key}
              onClick={() => {
                setTab(key as Tab);
                setTarget('');
                setActivityView('');
              }}
            >
              {title}
            </button>
          ))}
        </div>
        <div class="activity-toolbar">
          <label class="dialog-search">
            <Icon name="search" size="sm" />
            <span class="sr-only">Filter Activity</span>
            <input
              id="activity-filter"
              type="search"
              placeholder="Filter Activity"
              value={activityQuery()}
              onInput={(event) => {
                setActivityQuery(event.target.value);
                setActivityView('');
              }}
            />
          </label>
          <label class="select-wrap">
            <Icon name="calendar" size="sm" />
            <span class="sr-only">Activity date range</span>
            <select
              value={activityRange()}
              onInput={(event) => {
                setActivityRange(Number(event.target.value));
                setActivityView('');
              }}
            >
              <option value={0}>Any date</option>
              <option value={1}>Last 24 hours</option>
              <option value={7}>Last 7 days</option>
              <option value={30}>Last 30 days</option>
            </select>
          </label>
          {active() && (
            <Button glyph="pin" action={() => setViewName('')}>
              Save view
            </Button>
          )}
        </div>
        {views().length > 0 && (
          <div class="page-tabs" aria-label="Saved Activity views">
            {views().map((view) => (
              <button
                class="btn"
                type="button"
                aria-pressed={activityView() === view.id}
                onClick={() => applyActivityView(view)}
              >
                {view.name}
              </button>
            ))}
          </div>
        )}
        {viewName() !== null && (
          <form class="settings-section inline-form" onSubmit={(event) => void saveActivityView(event)}>
            <label>
              View name
              <input
                value={viewName() ?? ''}
                required
                maxLength={48}
                autofocus
                onInput={(event) => setViewName(event.target.value)}
              />
            </label>
            <div class="row">
              <Button primary type="submit">
                Save Activity view
              </Button>
              <Button action={() => setViewName(null)}>Cancel</Button>
            </div>
          </form>
        )}
        <div
          class={'activity-workspace' + (target() ? ' has-inspector' : '')}
          data-inspector={layout().inspector}
        >
          <div class="activity-lists">
            {tab() === 'history' && live().length > 0 && (
              <section class="settings-section activity-panel">
                <h2>Running and Needs Attention in {workspace()?.name}</h2>
                <ul class="items">{live().map(taskRow)}</ul>
              </section>
            )}
            {tab() === 'history' ? (
              <section class="settings-section activity-panel">
                <div class="page-tabs">
                  <button
                    class={'btn ' + (global() ? 'selected' : '')}
                    aria-pressed={global()}
                    onClick={() => {
                      setGlobal(true);
                      setTarget('');
                      setActivityView('');
                    }}
                  >
                    All workspaces
                  </button>
                  <button
                    class={'btn ' + (!global() ? 'selected' : '')}
                    aria-pressed={!global()}
                    onClick={() => {
                      setGlobal(false);
                      setTarget('');
                      setActivityView('');
                    }}
                  >
                    Current workspace
                  </button>
                  <button
                    class={'btn ' + (historyMode() === 'timeline' ? 'selected' : '')}
                    aria-pressed={historyMode() === 'timeline'}
                    onClick={() => {
                      setHistoryMode('timeline');
                      setActivityView('');
                    }}
                  >
                    Timeline
                  </button>
                  <button
                    class={'btn ' + (historyMode() === 'table' ? 'selected' : '')}
                    aria-pressed={historyMode() === 'table'}
                    onClick={() => {
                      setHistoryMode('table');
                      setActivityView('');
                    }}
                  >
                    Table
                  </button>
                </div>
                {!history().length ? (
                  <p class="card-empty">No recorded activity in this view.</p>
                ) : historyMode() === 'table' ? (
                  <table>
                    <thead>
                      <tr>
                        <th>Event</th>
                        <th>Workspace</th>
                        <th>Time</th>
                      </tr>
                    </thead>
                    <tbody>
                      {history().map((e) => (
                        <tr>
                          <td>
                            <button
                              type="button"
                              aria-current={target() === e.id || undefined}
                              onClick={(event) => chooseActivityItem(e.id, event.currentTarget)}
                            >
                              {e.summary}
                            </button>
                          </td>
                          <td>{e.workspace}</td>
                          <td>{e.when}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                ) : (
                  <ul class="items">
                    {history().map((e) => (
                      <li class="item">
                        <button
                          type="button"
                          class="item-btn"
                          aria-current={target() === e.id || undefined}
                          onClick={(event) => chooseActivityItem(e.id, event.currentTarget)}
                        >
                          <span class="item-token">
                            <Icon name="activity" size="sm" />
                          </span>
                          <span>
                            <strong class="item-name">{e.summary}</strong>
                            <span class="item-sub">
                              {e.workspace} · {e.kind.replaceAll('_', ' ')}
                            </span>
                          </span>
                          <time class="item-time">{e.when}</time>
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            ) : (
              <section class="settings-section activity-panel">
                <h2>{tabs[tab()]}</h2>
                {tasks().length ? (
                  <ul class="items">{tasks().map(taskRow)}</ul>
                ) : (
                  <p class="card-empty">No tasks in this view.</p>
                )}
              </section>
            )}
          </div>
          {target() && (
            <aside
              class="settings-section activity-inspector"
              aria-label={selectedTask() ? 'Task details' : 'Activity details'}
            >
              {selectedTask() ? (
                <>
                  <div class="row activity-state">
                    <span
                      class={
                        'badge ' +
                        (selectedTask()!.state === 'needs_attention'
                          ? 'badge-attention'
                          : selectedTask()!.state === 'completed'
                            ? 'badge-done'
                            : '')
                      }
                    >
                      {activityLabel(selectedTask()!.state)}
                    </span>
                    <small>{selectedTask()!.recorded || 'Time unavailable'}</small>
                  </div>
                  <h2>{selectedTask()!.title}</h2>
                  <p class="small">{workspace()?.name}</p>
                  {selectedTask()!.stage && (
                    <p class="activity-stage">
                      <strong>
                        {selectedTask()!.state === 'needs_attention'
                          ? 'What needs attention'
                          : 'Current stage'}
                      </strong>
                      <br />
                      {selectedTask()!.stage}
                    </p>
                  )}
                  {active() &&
                    selectedTask()!.state === 'running' &&
                    /^(reply|plan)-/.test(selectedTask()!.id) && (
                      <Button
                        action={() =>
                          void action('stop_task', { workspace: active(), task: selectedTask()!.id })
                        }
                      >
                        Stop response
                      </Button>
                    )}
                  {active() && selectedTask()!.id.startsWith('flow-') && (
                    <WorkflowPanel
                      workspace={active()!}
                      task={selectedTask()!.id}
                      refresh={refresh}
                      fail={fail}
                    />
                  )}
                  {selectedTask()!.id.startsWith('flow-') && selectedTask()!.state === 'completed' && (
                    <Button action={() => void reviewWorkflowCopy(selectedTask()!.id)}>
                      Review final reply for Library
                    </Button>
                  )}
                  {selectedTask()!.trial && selectedTask()!.state === 'needs_attention' && (
                    <Button action={() => navigate('browser')}>Browser Sessions</Button>
                  )}
                  {selectedTask()!.copy && selectedTask()!.state === 'needs_attention' && (
                    <Button primary action={() => void resumeCopy(selectedTask()!.id)}>
                      Review copy
                    </Button>
                  )}
                  {selectedTask()!.output && active() && (
                    <Button action={() => openDocument(active()!, selectedTask()!.output!)}>
                      Open saved document
                    </Button>
                  )}
                  {selectedTask()!.copy &&
                    selectedTask()!.state === 'completed' &&
                    !selectedTask()!.output && (
                      <p>The original document is no longer in this Library. Check Trash.</p>
                    )}
                  {linkedChat() && (
                    <Button glyph="chat" action={() => openChat(linkedChat()!)}>
                      Open linked chat
                    </Button>
                  )}
                  <h3>Task history</h3>
                  {!details() ? (
                    <p class="small" role="status">
                      Loading recorded history…
                    </p>
                  ) : details()!.error ? (
                    <p class="small">Task history could not be loaded.</p>
                  ) : details()!.items.length ? (
                    <ol class="task-timeline">
                      {details()!.items.map((event) => (
                        <li>
                          <strong>{event.summary}</strong>
                          <time>{event.when}</time>
                        </li>
                      ))}
                    </ol>
                  ) : (
                    <p class="small">No events have been recorded for this task.</p>
                  )}
                </>
              ) : selectedEvent() ? (
                <>
                  <h2>{selectedEvent()!.summary}</h2>
                  <p class="small">
                    {selectedEvent()!.workspace} · {selectedEvent()!.when}
                  </p>
                  <p class="activity-stage">{selectedEvent()!.kind.replaceAll('_', ' ')}</p>
                  {linkedTask() && (
                    <Button glyph="activity" action={() => setTarget(linkedTask()!.id)}>
                      Open {linkedTask()!.title}
                    </Button>
                  )}
                </>
              ) : (
                <p class="card-empty">This activity is no longer available in the current view.</p>
              )}
            </aside>
          )}
        </div>
      </div>
    );
  }

  function renderChats(compact = false) {
    const showRail = createMemo(() => (compact ? widgetRail() : rail())),
      setShowRail = compact ? setWidgetRail : setRail;
    return (
      <div class={`chat-layout ${showRail() ? '' : 'hide-projects'}`}>
        <aside class="chat-rail" hidden={!showRail()} aria-label="Chat projects">
          <div class="chat-rail-head">
            <h2>Chats</h2>
            <div class="row">
              <Square
                label="Search chats and workspace"
                glyph="search"
                action={() => searchControl?.open()}
              />
              <Square label="Close projects sidebar" glyph="sidebar" action={() => setShowRail(false)} />
            </div>
          </div>
          <button class="btn new-chat" onClick={() => newChat()}>
            <Icon name="edit" size="sm" />
            New chat
          </button>
          <div class="scope-line">
            <Icon name="layers" size="sm" />
            <span class="truncate">{workspace()?.name || 'No workspace selected'}</span>
          </div>
          <div class="project-heading">
            <span>Projects</span>
            <Square
              label="Add project"
              glyph="plus"
              action={() => {
                if (active()) setAdding((value) => !value);
                else navigate('workspaces');
              }}
            />
          </div>
          {adding() && (
            <form
              class="inline-form"
              onSubmit={async (e) => {
                e.preventDefault();
                if (!active()) return;
                const value = new FormData(e.currentTarget).get('name');
                try {
                  const id = await invoke<string>('create_project', { workspace: active(), name: value });
                  await refresh();
                  setAdding(false);
                  newChat(id);
                } catch (reason) {
                  fail(reason);
                }
              }}
            >
              <label>
                Project name
                <input name="name" required maxLength={48} autofocus />
              </label>
              <Button type="submit">Add project</Button>
            </form>
          )}
          <ul class="tree">
            {[{ id: null, name: 'Workspace chats' }, ...data().projects].map((p) => (
              <li>
                <div class={`tree-project ${project() === p.id ? 'active' : ''}`}>
                  <button
                    class="project-name"
                    onClick={() => newChat(p.id)}
                    title={`Start a chat in ${p.name}`}
                  >
                    <Icon name="folder" size="sm" />
                    <span class="truncate">{p.name}</span>
                  </button>
                </div>
                <ul class="chat-list">
                  {data()
                    .chats.filter((c) => c.project === p.id && !c.archived)
                    .map((c) => (
                      <li>
                        <button
                          class="chat-link"
                          aria-current={chat() === c.id || undefined}
                          onClick={() => openChat(c, compact)}
                          title={c.title}
                        >
                          {!!c.pinned && <Icon name="pin" size="sm" />}
                          <span class="truncate">{c.title}</span>
                        </button>
                      </li>
                    ))}
                </ul>
              </li>
            ))}
          </ul>
          <div class="chat-rail-footer">{data().projects.length} projects in this workspace</div>
        </aside>
        <section class="chat-main" aria-label="Conversation" inert={innerWidth <= 630 && showRail()}>
          <header class="chat-top">
            <div class="crumb">
              <Square
                label={showRail() ? 'Hide chat projects' : 'Show chat projects'}
                glyph="sidebar"
                pressed={showRail()}
                action={() => setShowRail(!showRail())}
              />
              <span class="scope-crumb truncate">{projectName()}</span>
              <span class="scope-crumb">/</span>
              <strong class="truncate">{activeChat()?.title || 'New chat'}</strong>
            </div>
            <div class="row">
              {activeChat() && (
                <Square
                  label="Chat options"
                  glyph="more"
                  pressed={chatOptions()}
                  action={() => setChatOptions(!chatOptions())}
                />
              )}
              <Square
                label="Show chat details"
                glyph="panel"
                pressed={details()}
                action={() => setDetails(!details())}
              />
            </div>
          </header>
          {!active() ? (
            <div class="page">
              <p class="card-empty">Choose a workspace to start a chat.</p>
              <Button action={() => navigate('workspaces')}>Open Workspaces</Button>
            </div>
          ) : picker() ? (
            <div class="inline-picker">
              <div class="page-heading">
                <h2>Select model</h2>
                <Button glyph="arrow" action={() => setPicker(false)}>
                  Back to chat
                </Button>
              </div>
              <Picker
                providers={data().providers}
                preferences={data().preferences}
                selected={model()}
                choose={(value) => void choose(value, 'chat')}
                pref={pref}
                setup={(value) => {
                  setSetupModel(value);
                  setProviderStatus('');
                  setSettings('providers');
                  navigate('settings');
                }}
              />
            </div>
          ) : (
            <div class="chat-body">
              <div class={`chat-stage ${chat() || messages().length ? '' : 'empty'}`}>
                {chatOptions() && activeChat() && (
                  <div class="inline-form chat-options">
                    <form
                      onSubmit={async (e) => {
                        e.preventDefault();
                        const value = new FormData(e.currentTarget).get('title');
                        if (
                          await action('update_chat', {
                            workspace: active(),
                            id: chat(),
                            key: 'title',
                            value,
                          })
                        )
                          setChatOptions(false);
                      }}
                    >
                      <label>
                        Chat title
                        <input name="title" value={activeChat()!.title} maxLength={80} required />
                      </label>
                      <Button type="submit">Rename</Button>
                    </form>
                    <div class="row">
                      <Button
                        glyph="pin"
                        action={() =>
                          void action('update_chat', {
                            workspace: active(),
                            id: chat(),
                            key: 'pinned',
                            value: !activeChat()!.pinned,
                          })
                        }
                      >
                        {activeChat()!.pinned ? 'Unpin' : 'Pin'}
                      </Button>
                      <Button
                        glyph="archive"
                        action={async () => {
                          if (
                            await action('update_chat', {
                              workspace: active(),
                              id: chat(),
                              key: 'archived',
                              value: true,
                            })
                          )
                            newChat();
                        }}
                      >
                        Archive
                      </Button>
                    </div>
                  </div>
                )}
                {chat() ? (
                  <div
                    class="chat-messages"
                    ref={(el) => {
                      scroll = el;
                    }}
                    aria-label="Messages"
                    aria-live="polite"
                  >
                    {messages().map((message, index) => (
                      <article class={`message ${message.role}`}>
                        <strong>{message.role === 'user' ? 'You' : 'Wayfinder'}</strong>
                        <p>{message.text}</p>
                        {message.role === 'assistant' && (
                          <button
                            class="btn"
                            onClick={() =>
                              setReview({
                                channel: channel(),
                                request: crypto.randomUUID().replaceAll('-', ''),
                                title: 'Chat response',
                                text: message.text,
                                source: false,
                              })
                            }
                          >
                            Save to Library...
                          </button>
                        )}
                        {message.role === 'assistant' && proposedSteps(message.text) && (
                          <button
                            class="btn"
                            disabled={!!pending()[chat()]}
                            onClick={() => {
                              const steps = proposedSteps(message.text);
                              if (!steps || !active() || !chat()) return;
                              if (!model().id) {
                                setPicker(true);
                                return;
                              }
                              void invoke<string>('draft_workflow', {
                                request: {
                                  workspace: active(),
                                  chat: chat(),
                                  provider: model().provider,
                                  model: model().id,
                                  endpoint: model().endpoint || '',
                                  variant: model().variant || '',
                                  plan: false,
                                  team: false,
                                  text: '',
                                },
                                steps,
                              })
                                .then((task) => openActivity('needs_attention', task))
                                .catch(fail);
                            }}
                          >
                            Review proposed workflow
                          </button>
                        )}
                        {message.role === 'assistant' && parseActions(message.text) && (
                          <button
                            class="btn"
                            onClick={() => {
                              const steps = parseActions(message.text);
                              if (!steps || !active()) return;
                              setProposal({ workspace: active()!, steps });
                              setWidget(false);
                              navigate('files');
                            }}
                          >
                            Review file actions
                          </button>
                        )}
                      </article>
                    ))}
                    {pending()[chat()] && (
                      <>
                        {messages().at(-1)?.text !== pending()[chat()] && (
                          <article class="message user">
                            <strong>You</strong>
                            <p>{pending()[chat()]}</p>
                          </article>
                        )}
                        <p class="small">Waiting for a reply…</p>
                      </>
                    )}
                  </div>
                ) : (
                  <div class="new-intro">
                    <div class="intro-mark">
                      <Icon name="logo" />
                    </div>
                    <h2>
                      What should we work on in <span>{projectName()}</span>?
                    </h2>
                  </div>
                )}
                <div class="compose-wrap">
                  <div class="chat-context">
                    <Button
                      glyph="laptop"
                      action={() => setExtra(chatExtra() === 'execution' ? '' : 'execution')}
                    >
                      This computer
                    </Button>
                    <Button glyph="folder" action={() => setShowRail(!showRail())}>
                      {projectName()}
                    </Button>
                    {plan() && (
                      <Button glyph="check" action={() => setPlan(false)}>
                        Plan mode
                      </Button>
                    )}
                  </div>
                  {chatExtra() && (
                    <div class="inline-form composer-extra">
                      {chatExtra() === 'execution' && (
                        <p class="small">
                          {draft().startsWith('/files')
                            ? 'Describe a task and relative paths. Only your prompt goes to the model. Review returned actions in Files.'
                            : draft().startsWith('/agent')
                              ? 'Describe a goal. The model proposes steps. Review the workflow before running it.'
                              : draft().startsWith('/team')
                                ? 'Describe the task after /team. Only this request and its team replies go to the selected model.'
                                : 'Use /steps followed by one model instruction per line. Press Ctrl+Enter to review up to 12 steps in Activity.'}
                        </p>
                      )}
                      {chatExtra() === 'permissions' && !nvidiaModel() && (
                        <>
                          <strong>
                            {label(model().provider)} · {model().id}
                          </strong>
                          <p class="small">
                            {model().provider === 'custom'
                              ? model().endpoint
                              : data().providers.find((p) => p.id === model().provider)?.destination}
                          </p>
                          {!modelAllowed() ? (
                            <Button action={() => navigate('security')}>Manage workspace access</Button>
                          ) : (
                            model().provider !== 'ollama' && (
                              <label>
                                <input
                                  type="checkbox"
                                  checked={permission() === modelRoute()}
                                  onInput={(e) => setPermission(e.target.checked ? modelRoute() : '')}
                                />{' '}
                                Allow this model to receive messages, included file text and eligible context
                                from this chat
                              </label>
                            )
                          )}
                        </>
                      )}
                      {chatExtra() === 'add' && (
                        <div class="row">
                          <Button glyph="paperclip" action={() => fileInput?.click()}>
                            Review files...
                          </Button>
                          <label>
                            Public page{' '}
                            <input
                              type="url"
                              maxLength={1024}
                              placeholder="https://example.org/"
                              value={pageUrl()}
                              disabled={readingPage()}
                              onInput={(e) => setPageUrl(e.target.value)}
                            />
                          </label>
                          <button
                            type="button"
                            class="btn"
                            disabled={!pageUrl().trim() || readingPage()}
                            onClick={() => void reviewPage()}
                          >
                            {readingPage() ? 'Reading…' : 'Review web page'}
                          </button>
                          <Button
                            glyph="check"
                            action={() => {
                              setPlan(!plan());
                              setExtra('');
                            }}
                          >
                            {plan() ? 'Turn off Plan mode' : 'Turn on Plan mode'}
                          </Button>
                          <Button
                            action={() => {
                              setDrafts((values) => ({
                                ...values,
                                [channel()]: /^\/steps(?:\s|$)/.test(draft())
                                  ? draft()
                                  : '/steps\n' + draft(),
                              }));
                              setExtra('execution');
                              prompt?.focus();
                            }}
                          >
                            Create workflow
                          </Button>
                          <Button
                            action={() => {
                              setDrafts((values) => ({
                                ...values,
                                [channel()]: '/agent ' + draft().replace(/^\/(steps|team|agent)\s*/, ''),
                              }));
                              setPlan(false);
                              setExtra('execution');
                              prompt?.focus();
                            }}
                          >
                            Plan with agent
                          </Button>
                          <Button
                            action={() => {
                              setDrafts((values) => ({
                                ...values,
                                [channel()]:
                                  '/files ' + draft().replace(/^\/(files|steps|team|agent)\s*/, ''),
                              }));
                              setPlan(false);
                              setExtra('execution');
                              prompt?.focus();
                            }}
                          >
                            Plan file actions
                          </Button>
                          <Button
                            action={() => {
                              setDrafts((values) => ({
                                ...values,
                                [channel()]: '/team ' + draft().replace(/^\/(steps|team)\s*/, ''),
                              }));
                              setPlan(false);
                              setExtra('execution');
                              prompt?.focus();
                            }}
                          >
                            Team review
                          </Button>
                          <Button glyph="search" action={() => searchControl?.open('references')}>
                            Add Wayfinder reference
                          </Button>
                        </div>
                      )}
                      {chatExtra() === 'dictate' && (
                        <p class="small">Use Windows voice typing in the message field with Win+H.</p>
                      )}
                    </div>
                  )}
                  <form class="composer" onSubmit={send}>
                    <input
                      hidden
                      type="file"
                      accept=".txt,.md,.markdown,.pdf,.docx,.pptx,.xlsx,.html,.htm"
                      multiple
                      ref={(el) => {
                        fileInput = el;
                      }}
                      onInput={(e) => {
                        const files = Array.from(e.currentTarget.files || []);
                        e.currentTarget.value = '';
                        if (files.length) void reviewFiles(files).catch(fail);
                      }}
                    />
                    <div class="attachments">
                      {(references()[channel()] || []).map((name) => (
                        <button
                          class="badge"
                          type="button"
                          onClick={() =>
                            setReferences((items) => ({
                              ...items,
                              [channel()]: (items[channel()] || []).filter((item) => item !== name),
                            }))
                          }
                          title="Remove staged reference"
                        >
                          <Icon name="link" size="sm" />
                          {name} ×
                        </button>
                      ))}
                    </div>
                    <textarea
                      ref={(el) => {
                        prompt = el;
                      }}
                      aria-label="Message"
                      placeholder="Ask Wayfinder to work on this project…"
                      rows={3}
                      value={draft()}
                      onInput={(e) => setDrafts((values) => ({ ...values, [channel()]: e.target.value }))}
                      onKeyDown={(e) => {
                        if (
                          e.key === 'Enter' &&
                          !e.shiftKey &&
                          (!/^\/steps(?:\s|$)/.test(draft()) || e.ctrlKey || e.metaKey) &&
                          !e.isComposing
                        ) {
                          e.preventDefault();
                          e.currentTarget.form?.requestSubmit();
                        }
                      }}
                    />
                    <div class="compose-controls">
                      <div class="row">
                        <Square
                          label="Add to chat"
                          glyph="plus"
                          action={() => setExtra(chatExtra() === 'add' ? '' : 'add')}
                        />
                        {nvidiaModel() ? (
                          !nvidiaAllowed() && (
                            <Button ghost glyph="shield" action={openNvidiaSettings}>
                              Set up NVIDIA
                            </Button>
                          )
                        ) : (
                          <Button
                            ghost
                            glyph="shield"
                            action={() => setExtra(chatExtra() === 'permissions' ? '' : 'permissions')}
                          >
                            {model().provider === 'ollama'
                              ? 'Local model'
                              : permission() === modelRoute()
                                ? 'Provider allowed'
                                : 'Review permissions'}
                            <Icon name="down" size="sm" />
                          </Button>
                        )}
                      </div>
                      <div class="row">
                        <Button ghost glyph="chip" action={() => setPicker(true)}>
                          {modelLabel(model())}
                          <Icon name="down" size="sm" />
                        </Button>
                        <Square
                          label="Dictate message"
                          glyph="mic"
                          action={() => {
                            setExtra(chatExtra() === 'dictate' ? '' : 'dictate');
                            prompt?.focus();
                          }}
                        />
                        {pending()[chat()] ? (
                          <Square
                            label="Stop response"
                            glyph="close"
                            action={() =>
                              void invoke('stop', { workspace: active(), id: chat() }).catch(fail)
                            }
                          />
                        ) : (
                          <button
                            class="icon-btn primary send"
                            type="submit"
                            aria-label="Send message"
                            disabled={!draft().trim()}
                          >
                            <Icon name="send" />
                          </button>
                        )}
                      </div>
                    </div>
                  </form>
                  <p class="composer-footer">
                    <Icon name="lock" size="sm" />
                    {model().provider === 'ollama'
                      ? 'Local model'
                      : model().provider
                        ? 'Send to ' + label(model().provider)
                        : 'Select a model'}
                    {(references()[channel()] || []).length ? ' · Reference labels stay local' : ''}
                  </p>
                </div>
              </div>
              {details() && (
                <aside class="chat-details">
                  <h3>Chat details</h3>
                  <dl class="details-list">
                    <dt>Workspace</dt>
                    <dd>{workspace()?.name}</dd>
                    <dt>Project</dt>
                    <dd>{projectName()}</dd>
                    <dt>Environment</dt>
                    <dd>This computer</dd>
                    <dt>Model</dt>
                    <dd>{modelLabel(model())}</dd>
                    <dt>Provider</dt>
                    <dd>{label(model().provider)}</dd>
                  </dl>
                  {chat() && data().tasks.filter((task) => task.conversation === chat()).length > 0 && (
                    <ul class="items">
                      {data()
                        .tasks.filter((task) => task.conversation === chat())
                        .map((task) => taskItem(task, taskTab(task.state)))}
                    </ul>
                  )}
                </aside>
              )}
            </div>
          )}
        </section>
      </div>
    );
  }

  function renderConnections() {
    return (
      <>
        <section class="settings-section">
          <h2>Verified connections</h2>
          {!data().connections.length ? (
            <p class="card-empty">No verified connections in {workspace()?.name || 'this workspace'}.</p>
          ) : (
            data().connections.map((c) => (
              <div class="setting">
                <div>
                  <strong>
                    {c.service} · {c.account}
                  </strong>
                  <p>
                    {workspace()?.name} · {date(c.verified)}
                  </p>
                </div>
              </div>
            ))
          )}
        </section>
        <section class="settings-section">
          <h2>Google Workspace</h2>
          <Button action={() => void configure('google_status')} disabled={providerBusy()}>
            Check Google setup
          </Button>
          <div class="inline-form">
            <label>
              Google account email
              <input type="email" value={account()} onInput={(e) => setAccount(e.target.value)} />
            </label>
            <div class="row">
              <Button
                primary
                disabled={!active() || !account().trim() || providerBusy()}
                action={() => void configure('gmail_connect')}
              >
                Connect Gmail
              </Button>
              <Button
                disabled={!active() || !account().trim() || providerBusy()}
                action={() => void configure('gmail_check')}
              >
                Check connection
              </Button>
            </div>
            {providerStatus() && <p role="status">{providerStatus()}</p>}
          </div>
        </section>
      </>
    );
  }

  function renderSettings() {
    const editedCategories = createMemo(() =>
      [
        (appearance().mode !== 'system' ||
          appearance().light !== 'base-light' ||
          appearance().dark !== 'base-dark') &&
          'general',
        (!layout().sidebar ||
          layout().inspector !== defaultLayout.inspector ||
          layout().quickChat !== defaultLayout.quickChat) &&
          'layout',
        Object.keys(shortcuts().overrides).length > 0 && 'shortcuts',
        data().preferences.defaultModel && 'models',
      ].filter((value): value is string => typeof value === 'string'),
    );
    return (
      <SettingsFrame
        category={settings()}
        choose={chooseSettings}
        navigate={navigate}
        editedCategories={editedCategories()}
      >
        {settings() === 'general' ? (
          <>
            <ThemeCatalog
              themes={themes()}
              appearance={appearance()}
              preview={themePreview()}
              busy={appearanceBusy()}
              select={setThemePreview}
              chooseMode={setThemeMode}
              apply={applyThemePreview}
              cancel={() => setThemePreview(null)}
            />
            <section class="settings-section">
              <h2>Home</h2>
              <Button glyph="sliders" action={() => navigate('customize')}>
                Customize Home
              </Button>
            </section>
            <section class="settings-section">
              <h2>Workspace setup</h2>
              <div class="row">
                <Button action={() => navigate('connections')}>Connections</Button>
                <Button action={() => navigate('browser')}>Browser sessions</Button>
                <Button action={() => navigate('data')}>Data</Button>
              </div>
            </section>
          </>
        ) : settings() === 'layout' ? (
          <LayoutSettings value={layout()} busy={layoutBusy()} save={(value) => void saveLayout(value)} />
        ) : settings() === 'shortcuts' ? (
          <ShortcutEditor state={shortcuts()} apply={editShortcut} />
        ) : settings() === 'models' ? (
          <section class="settings-section">
            <h2 id="setting-model" tabIndex={-1}>
              Default model
            </h2>
            <p class="small">Used for new chats. The chat can choose a different model.</p>
            <Picker
              providers={data().providers}
              preferences={data().preferences}
              selected={data().preferences.defaultModel || blankModel}
              choose={(value) => void choose(value, 'settings')}
              pref={pref}
              setup={(value) => {
                setSetupModel(value);
                setSettings('providers');
              }}
            />
          </section>
        ) : settings() === 'providers' ? (
          <>
            <section class="settings-section" aria-labelledby="setting-nvidia">
              <h2 id="setting-nvidia" tabIndex={-1}>
                NVIDIA permission
              </h2>
              <p class="small">
                Allow NVIDIA at integrate.api.nvidia.com to receive chat messages and relevant Iron Web notes
                from {workspace()?.name || 'the active workspace'}. This applies to NVIDIA models in this
                workspace.
              </p>
              <div class="row">
                <Button
                  primary={!nvidiaAllowed()}
                  disabled={!active() || scopePolicyBusy()}
                  action={() => void setWorkspacePolicy('nvidiaAllowed', !nvidiaAllowed())}
                >
                  {nvidiaAllowed() ? 'Revoke NVIDIA access' : 'Allow NVIDIA for this workspace'}
                </Button>
                {approvalReturn()?.workspace === active() && (
                  <Button action={returnFromApproval}>Back to chat</Button>
                )}
                <span class="small" role="status">
                  {active()
                    ? nvidiaAllowed()
                      ? 'NVIDIA is allowed'
                      : 'NVIDIA is blocked'
                    : 'Choose a workspace'}
                </span>
              </div>
            </section>
            <section class="settings-section">
              <h2 id="setting-provider" tabIndex={-1}>
                Provider setup
              </h2>
              <div class="inline-form">
                <label>
                  Provider
                  <select
                    value={setupModel().provider}
                    onInput={(e) => {
                      setSetupModel({ provider: e.target.value, id: '' });
                      setProviderStatus('');
                      setKey('');
                    }}
                  >
                    {data().providers.map((p) => (
                      <option value={p.id}>{p.name}</option>
                    ))}
                  </select>
                </label>
                <p class="small">
                  {data().providers.find((p) => p.id === setupModel().provider)?.destination}
                </p>
                {setupModel().provider === 'custom' && (
                  <label>
                    HTTPS endpoint
                    <input
                      value={setupModel().endpoint || ''}
                      onInput={(e) => setSetupModel({ ...setupModel(), endpoint: e.target.value })}
                    />
                  </label>
                )}
                {setupModel().provider !== 'ollama' && (
                  <label>
                    API key
                    <input
                      autocomplete="off"
                      type="password"
                      value={key()}
                      onInput={(e) => setKey(e.target.value)}
                    />
                  </label>
                )}
                <div class="row">
                  <Button disabled={!active() || providerBusy()} action={() => void configure('status')}>
                    Check setup
                  </Button>
                  {setupModel().provider !== 'ollama' && (
                    <>
                      <Button
                        primary
                        disabled={!active() || !key().trim() || providerBusy()}
                        action={() => void configure('save_key')}
                      >
                        Save API key
                      </Button>
                      <Button
                        disabled={!active() || providerBusy()}
                        action={() => void configure('remove_key')}
                      >
                        Remove API key
                      </Button>
                    </>
                  )}
                </div>
                {providerStatus() && <p role="status">{providerStatus()}</p>}
              </div>
            </section>
          </>
        ) : (
          <section class="settings-section">
            <h2 id="setting-archived" tabIndex={-1}>
              Archived chats
            </h2>
            {data()
              .chats.filter((c) => c.archived)
              .map((c) => (
                <div class="setting">
                  <span>{c.title}</span>
                  <Button
                    action={() =>
                      void action('update_chat', {
                        workspace: active(),
                        id: c.id,
                        key: 'archived',
                        value: false,
                      })
                    }
                  >
                    Restore
                  </Button>
                </div>
              ))}
            {!data().chats.some((c) => c.archived) && <p class="card-empty">No archived chats here.</p>}
          </section>
        )}
      </SettingsFrame>
    );
  }

  function renderOther() {
    const home = createMemo(() => homeCards());
    return (
      <div class="page settings-wrap">
        <div class="page-heading">
          <h1>{names[route()]}</h1>
          {route() === 'workspaces' && (
            <Button primary glyph="plus" action={() => navigate('new-workspace')}>
              New workspace
            </Button>
          )}
          {route() === 'customize' && (
            <Button glyph="arrow" action={() => navigate('home')}>
              Back to Home
            </Button>
          )}
        </div>
        {route() === 'new-workspace' ? (
          <form
            class="settings-section inline-form"
            onSubmit={async (e) => {
              e.preventDefault();
              try {
                const id = await invoke<string>('create_workspace', { name: form() });
                await refresh();
                navigate('workspaces');
                setTarget(id);
              } catch (reason) {
                fail(reason);
              }
            }}
          >
            <label>
              Workspace name
              <input
                required
                maxLength={48}
                value={form()}
                onInput={(e) => setForm(e.target.value)}
                autofocus
              />
            </label>
            <div class="row">
              <Button primary type="submit">
                Create workspace
              </Button>
              <Button action={() => navigate('workspaces')}>Cancel</Button>
            </div>
          </form>
        ) : route() === 'files' ? (
          <FilesPanel
            defaultModel={model().provider === 'ollama' ? model().id : ''}
            workspace={active() || ''}
            initial={proposal()?.workspace === active() ? proposal()?.steps : undefined}
            chat={() => navigate('chats')}
          />
        ) : route() === 'browser' ? (
          <section class="settings-section">
            <h2>Browse public pages</h2>
            <p>
              Read page text and collect up to seven additional pages with approval. Scripts, sign-ins and
              form submissions are disabled.
            </p>
            <div class="row">
              <label>
                HTTPS address
                <input
                  type="url"
                  maxLength={1024}
                  value={pageUrl()}
                  disabled={readingPage()}
                  onInput={(e) => setPageUrl(e.target.value)}
                />
              </label>
              <Button
                disabled={!active() || !pageUrl().trim() || readingPage()}
                action={() => void reviewPage()}
              >
                {readingPage() ? 'Reading…' : 'Read page'}
              </Button>
            </div>
            <BrowserPanel workspace={active() || ''} address={pageUrl()} />
            <h2>Reading room test</h2>
            <p>
              Practice a reservation in a separate window using a local test account. No credentials, external
              website or real booking are involved.
            </p>
            <p class="small">{workspace()?.name || 'Choose a workspace'} · Practice session only.</p>
            <div class="row">
              <Button
                primary
                disabled={!active()}
                action={() => void invoke('open_trial', { workspace: active() }).catch(fail)}
              >
                Open test session
              </Button>
              <Button action={() => openActivity('history')}>Open Activity</Button>
            </div>
          </section>
        ) : route() === 'connections' ? (
          renderConnections()
        ) : route() === 'customize' ? (
          <section class="settings-section">
            {home().map((card, index) => (
              <div class="choice-row">
                <label>
                  <input
                    type="checkbox"
                    checked={card.visible}
                    disabled={homeBusy()}
                    onInput={(e) => {
                      e.currentTarget.checked = card.visible;
                      void saveHome(home().map((item) =>
                        item.id === card.id ? { ...item, visible: !card.visible } : item,
                      ));
                    }}
                  />
                  {cards[card.id]?.[0]}
                </label>
                <div class="row">
                  {[-1, 1].map((delta) => (
                    <Button
                      glyph={delta < 0 ? 'up' : 'down'}
                      disabled={homeBusy() || index + delta < 0 || index + delta >= home().length}
                      action={() => {
                        const reordered = [...home()];
                        [reordered[index], reordered[index + delta]] = [
                          reordered[index + delta],
                          reordered[index],
                        ];
                        void saveHome(reordered);
                      }}
                    >
                      {delta < 0 ? 'Move up' : 'Move down'}
                    </Button>
                  ))}
                </div>
              </div>
            ))}
            <Button disabled={homeBusy()} action={() => void saveHome(defaultCards)}>Reset layout</Button>
            <span role="status">{homeBusy() ? 'Saving Home layout…' : ''}</span>
          </section>
        ) : route() === 'profile' ? (
          <form
            class="settings-section inline-form"
            onSubmit={(e) => {
              e.preventDefault();
              pref('profile', form().trim());
              navigate('home');
            }}
          >
            <label>
              Display name
              <input value={form()} onInput={(e) => setForm(e.target.value)} maxLength={48} />
            </label>
            <Button primary type="submit">
              Save profile
            </Button>
          </form>
        ) : route() === 'automations' ? (
          <section class="settings-section">
            <WindowsTimer />
            <Show when={active()} keyed>
              {(workspace) => (
                <Reminder workspace={workspace} tasks={data().tasks} refresh={refresh} fail={fail} />
              )}
            </Show>
            <h2>Scheduled workflows</h2>
            <p>
              Approve a local Ollama workflow or set a reminder in Activity. Keep Wayfinder in the Windows
              notification area to run tasks while the window is hidden.
            </p>
            <div class="row">
              <Button primary action={() => void invoke('background').catch(fail)}>
                Run in background
              </Button>
              <Button action={() => openActivity('needs_attention')}>Review workflows</Button>
              <Button action={() => navigate('security')}>Permissions</Button>
            </div>
            <p class="small">
              Click the tray icon and choose Open Wayfinder to return. Closing the app stops the scheduler
              until the next launch.
            </p>
            {data()
              .tasks.filter((t) => t.state === 'scheduled')
              .map((t) => (
                <div class="setting">
                  <div>
                    <strong>{t.title}</strong>
                    <p>{t.due ? new Date(t.due).toLocaleString() : t.stage}</p>
                  </div>
                  <Button action={() => openActivity('scheduled', t.id)}>Manage</Button>
                </div>
              ))}
            {!data().tasks.some((t) => t.state === 'scheduled') && (
              <p>No scheduled workflows in this workspace.</p>
            )}
          </section>
        ) : ['agents', 'skills', 'tools'].includes(route()) ? (
          <section class="settings-section">
            {route() === 'tools' && (
              <Show when={active()} keyed>
                {(_workspace) => <TextTools />}
              </Show>
            )}
            {library().length ? (
              library().map((item, index) => (
                <div class="setting">
                  <div>
                    <strong>{item.name || item.title || 'Resource'}</strong>
                    <p>{item.description}</p>
                  </div>
                </div>
              ))
            ) : (
              <p class="card-empty">{'No resources found on this device.'}</p>
            )}
          </section>
        ) : route() === 'data' ? (
          <>
            <Recovery />
            <section class="settings-section">
              <h2>Iron Web memory</h2>
              <div class="setting">
                <div>
                  <strong>{workspace()?.name || 'Choose a workspace'}</strong>
                  <p>Save useful facts from chat and retrieve matching notes in this workspace.</p>
                </div>
                <label class="row">
                  <input
                    type="checkbox"
                    checked={automaticMemory()}
                    disabled={!active() || scopePolicyBusy()}
                    onInput={(event) => void setWorkspacePolicy('automaticMemory', event.target.checked)}
                  />{' '}
                  Use Iron Web memory
                </label>
              </div>
            </section>
            <section class="settings-section">
              <p class="card-empty">Workspace records are stored in the live Wayfinder data directory.</p>
              <Button action={() => navigate('activity')}>Open Activity</Button>
            </section>
          </>
        ) : (
          <section class="settings-section">
            {route() === 'security' && (
              <>
                <h2>Task approval</h2>
                <label class="row">
                  <input
                    type="checkbox"
                    checked={!!data().preferences.reviewPlans}
                    disabled={!active() || scopePolicyBusy()}
                    onInput={(event) => void setWorkspacePolicy('reviewPlans', event.target.checked)}
                  />{' '}
                  Review chat instructions before sending to a model
                </label>
                <p>
                  Review each request in Activity for {workspace()?.name || 'the selected workspace'}.
                  Multi-step workflows always require review.
                </p>
                <label class="row">
                  <input
                    type="checkbox"
                    checked={!!data().preferences.publicPages}
                    disabled={!active() || scopePolicyBusy()}
                    onInput={(event) => void setWorkspacePolicy('publicPages', event.target.checked)}
                  />{' '}
                  Allow public page reads after reviewing the requested URLs
                </label>
                <label class="row">
                  <input
                    type="checkbox"
                    checked={!!data().preferences.localSchedules}
                    disabled={!active() || scopePolicyBusy()}
                    onInput={(event) => void setWorkspacePolicy('localSchedules', event.target.checked)}
                  />{' '}
                  Allow individually approved Ollama schedules
                </label>
                <p>Turning off scheduled runs converts pending approvals to review reminders.</p>
                <h2>Hosted model access</h2>
                <p>
                  Choose which services can receive chat content in {workspace()?.name || 'this workspace'}.
                  Each chat or workflow still needs approval. Revoking access blocks future requests.
                </p>
                {data()
                  .providers.filter((p) => !['ollama', 'nvidia', 'llama'].includes(p.id))
                  .map((provider) => (
                    <label class="row">
                      <input
                        type="checkbox"
                        disabled={!active() || scopePolicyBusy()}
                        checked={hostedProviders().includes(provider.id)}
                        onInput={async (event) => {
                          const next = event.target.checked
                            ? [...hostedProviders(), provider.id]
                            : hostedProviders().filter((id) => id !== provider.id);
                          setScopePolicyBusy(true);
                          setPermission('');
                          try {
                            await scopedPref('hostedProviders', next);
                          } finally {
                            setScopePolicyBusy(false);
                          }
                        }}
                      />
                      {provider.name} · {provider.destination}
                    </label>
                  ))}
              </>
            )}
            <p class="card-empty">
              {route() === 'security'
                ? 'Manage NVIDIA access in Settings → Providers. Other hosted models use chat permissions.'
                : 'Workspace records are stored in the live Wayfinder data directory.'}
            </p>
            <Button action={() => navigate(route() === 'security' ? 'connections' : 'activity')}>
              {route() === 'security' ? 'Open Connections' : 'Open Activity'}
            </Button>
          </section>
        )}
      </div>
    );
  }

  return (
    <div class={`app ${!layout().sidebar ? 'collapsed' : ''}`}>
      <aside class="sidebar" aria-label="Wayfinder navigation">
        <nav class="nav" aria-label="Main navigation">
          {routes.map(([id, title, glyph]) => nav(id, title, glyph))}
          <div class="nav-rule">
            <button
              class="nav-button"
              title="Agents, Skills & Tools"
              aria-label="Resources — Agents, Skills & Tools"
              aria-expanded={group()}
              onClick={() => setGroup(!group())}
            >
              <Icon name="box" />
              <span class="nav-label">Resources</span>
              <span class="end">
                <Icon name={group() ? 'down' : 'right'} size="sm" />
              </span>
            </button>
            {group() && (
              <div class="nav sub-nav">{resources.map(([id, title, glyph]) => nav(id, title, glyph))}</div>
            )}
          </div>
        </nav>
        <nav class="nav nav-end" aria-label="App controls">
          <div class="nav-rule">
            {nav('connections', 'Connections', 'link')}
            {nav('data', 'Data', 'layers')}
            {nav('security', 'Security', 'shield')}
            {nav('settings', 'Settings', 'sliders')}
          </div>
        </nav>
      </aside>
      <header class="topbar">
        <div class="top-left">
          <button class="brand" onClick={() => navigate('home')} aria-label="Home">
            <Icon name="logo" size="brand-mark" />
            <span class="brand-name">Wayfinder</span>
          </button>
          <Square
            label="Toggle main sidebar"
            glyph="sidebar"
            action={() => void saveLayout({ ...layout(), sidebar: !layout().sidebar })}
          />
          <Button glyph="layers" action={() => navigate('workspaces')}>
            <strong class="truncate">{workspace()?.name || 'Workspaces'}</strong>
            <Icon name="down" size="sm" />
          </Button>
          <button
            class="btn workspace-new"
            aria-label="New workspace"
            title="New workspace"
            onClick={() => navigate('new-workspace')}
          >
            <Icon name="plus" size="sm" />
            <span class="ws-long">New workspace</span>
          </button>
          <WorkspaceSearch
            binding={searchBinding()}
            control={(value) => {
              searchControl = value;
            }}
            workspace={active()}
            records={searchRecords()}
            shortcuts={data().preferences.searchShortcuts || []}
            saveShortcuts={(value) => scopedPref('searchShortcuts', value)}
            attach={addReference}
          />
        </div>
        <div class="top-right">
          <button
            class="btn quick-chat-button"
            type="button"
            aria-label="Quick Chat"
            title={quickChatBinding() ? `Quick Chat (${keyLabel(quickChatBinding())})` : 'Quick Chat'}
            aria-keyshortcuts={ariaKeys(quickChatBinding())}
            aria-pressed={widget()}
            onClick={toggleWidget}
          >
            <Icon name="chat" size="sm" />
            <span>Quick Chat</span>
          </button>
          <div class="theme-switch" aria-label="Appearance">
            <Square
              label="Light theme"
              glyph="sun"
              pressed={theme() === 'light'}
              action={() => setThemeMode('light')}
            />
            <Square
              label="Dark theme"
              glyph="moon"
              pressed={theme() === 'dark'}
              action={() => setThemeMode('dark')}
            />
          </div>
          <button
            class="avatar"
            aria-label="Profile"
            onClick={() => {
              navigate('profile');
              setForm(data().preferences.profile || '');
            }}
          >
            {(data().preferences.profile || 'WF').slice(0, 2).toUpperCase()}
          </button>
        </div>
      </header>
      <Show when={review()?.channel === channel() && review()}>
        {(item) => (
          <dialog
            ref={(el) => {
              reviewDialog = el;
            }}
            aria-labelledby="copy-heading"
            onCancel={(e) => {
              if (savingCopy()) e.preventDefault();
            }}
            onClose={() => {
              readVersion++;
              setReview(null);
            }}
          >
            <header class="dialog-head">
              <div>
                <h2 id="copy-heading">Review Markdown copy</h2>
                <p>
                  {workspace()?.name} ·{' '}
                  {item().source
                    ? 'Original files stay unchanged. Check for private information before adding text to chat.'
                    : 'Check facts and citations before using this reply.'}
                </p>
              </div>
            </header>
            <div class="dialog-body copy-review">
              <p class="small">
                {item().fingerprint
                  ? 'Save creates one new document in this workspace. Decline discards the pending text. Closing leaves the review pending.'
                  : 'Review later stores this text locally in Activity under Needs Attention.'}
              </p>
              <Show when={item().source}>
                {(source) => (
                  <div role="status" class="batch-result">
                    <strong>
                      {source().sources.length} of {source().sources.length + source().skipped.length} sources
                      ready
                    </strong>
                    {!item().edited &&
                      source().sources.length < 8 &&
                      !!source().sources.at(-1)?.links?.length && (
                        <details>
                          <summary>Select links for the next collection run</summary>
                          {source()
                            .sources.at(-1)
                            ?.links?.map((url) => (
                              <label class="row" style={{ 'overflow-wrap': 'anywhere' }}>
                                <input
                                  type="checkbox"
                                  checked={chosenLinks().includes(url)}
                                  disabled={
                                    readingPage() ||
                                    savingCopy() ||
                                    (!chosenLinks().includes(url) &&
                                      chosenLinks().length + (source() ? source().sources.length : 0) >= 8)
                                  }
                                  onInput={(ev) =>
                                    setChosenLinks(
                                      ev.target.checked
                                        ? [...chosenLinks(), url]
                                        : chosenLinks().filter((link) => link !== url),
                                    )
                                  }
                                />
                                {url}
                              </label>
                            ))}
                          <button
                            type="button"
                            class="btn"
                            disabled={!chosenLinks().length || readingPage() || savingCopy()}
                            onClick={() => {
                              if (source()) void reviewPage(chosenLinks(), source());
                            }}
                          >
                            {readingPage()
                              ? 'Reading pages…'
                              : 'Read selected pages (' + chosenLinks().length + ')'}
                          </button>
                        </details>
                      )}
                    {source().sources.some((source) => /\.(pdf|docx|xlsx|pptx)$/i.test(source.name)) && (
                      <p>
                        Text preview only. Images, scans, formatting and calculations are omitted. Spreadsheet
                        values are raw. Slide and worksheet numbers identify file parts and may differ from
                        display order. Hidden text may be included.
                      </p>
                    )}
                    {source().skipped.length > 0 && (
                      <>
                        <p>
                          Skipped files are excluded from results. Their names and reasons appear in the
                          draft.
                        </p>
                        <ul>
                          {source().skipped.map((file) => (
                            <li>{skippedLine(file)}</li>
                          ))}
                        </ul>
                      </>
                    )}
                  </div>
                )}
              </Show>
              <label>
                Document name
                <input
                  maxLength={120}
                  value={item().title}
                  readOnly={!!item().fingerprint}
                  disabled={readingPage() || savingCopy()}
                  onInput={(e) => setReview({ ...item(), title: e.target.value })}
                />
              </label>
              <Show when={!item().edited && item().source}>
                {(source) => (
                  <div class="row source-actions">
                    <label>
                      Find evidence in selected sources
                      <input
                        maxLength={120}
                        value={phrase()}
                        placeholder="Exact phrase"
                        disabled={readingPage() || savingCopy()}
                        onInput={(e) => setPhrase(e.target.value)}
                      />
                    </label>
                    <button
                      class="btn"
                      disabled={readingPage() || savingCopy()}
                      onClick={() => {
                        if (source()) setReview({ ...item(), text: sourcePacket(source(), phrase()) });
                      }}
                    >
                      {phrase().trim() ? 'Extract matches' : 'Show all text'}
                    </button>
                    {source().sources.length > 1 && (
                      <button
                        class="btn"
                        disabled={readingPage() || savingCopy()}
                        onClick={() => {
                          if (source()) setReview({ ...item(), text: duplicateReport(source()) });
                        }}
                      >
                        Find duplicates
                      </button>
                    )}
                  </div>
                )}
              </Show>
              <label>
                Contents
                <textarea
                  rows={12}
                  value={item().text}
                  readOnly={!!item().fingerprint}
                  disabled={readingPage() || savingCopy()}
                  onInput={(e) => setReview({ ...item(), text: e.target.value, edited: true })}
                />
              </label>
              {item().source && (
                <p class="small">
                  Adding to the draft sends nothing. When you send, the selected model receives the text and
                  it becomes part of chat history. Workspace memory settings apply.
                </p>
              )}
              {copyTooLarge() && <p role="alert">Shorten this copy to 1 MiB or less.</p>}
              {copyError() && <p role="alert">{copyError()}</p>}
            </div>
            <footer class="dialog-foot">
              <button class="btn" disabled={savingCopy()} onClick={() => reviewDialog?.close()}>
                Cancel
              </button>
              {item().source && (
                <button
                  class="btn"
                  disabled={readingPage() || savingCopy() || !item().text.trim() || !!pending()[chat()]}
                  onClick={() => {
                    const combined = [draft().trim(), item().text].filter(Boolean).join('\n\n');
                    if (new TextEncoder().encode(combined).length > 23900) {
                      setCopyError('Shorten the combined draft to 23,900 UTF-8 bytes or save it to Library.');
                      return;
                    }
                    setDrafts((old) => ({ ...old, [channel()]: combined }));
                    setReview(null);
                    requestAnimationFrame(() => prompt?.focus());
                  }}
                >
                  Add to draft
                </button>
              )}
              {item().source && (
                <button
                  type="button"
                  class="btn"
                  disabled={readingPage() || savingCopy() || !item().text.trim() || copyTooLarge()}
                  onClick={async () => {
                    setSavingCopy(true);
                    try {
                      if (await invoke<boolean>('export_report', { text: item().text }))
                        reviewDialog?.close();
                    } catch (reason) {
                      setCopyError(String(reason));
                    } finally {
                      setSavingCopy(false);
                    }
                  }}
                >
                  Export report
                </button>
              )}
              {item().fingerprint ? (
                <button
                  class="btn"
                  disabled={readingPage() || savingCopy()}
                  onClick={() => void saveReviewedCopy('decline')}
                >
                  Decline
                </button>
              ) : (
                <button
                  class="btn"
                  disabled={
                    readingPage() ||
                    savingCopy() ||
                    !item().title.trim() ||
                    !item().text.trim() ||
                    copyTooLarge()
                  }
                  onClick={() => void saveReviewedCopy('later')}
                >
                  Review later
                </button>
              )}
              <button
                class="btn primary"
                disabled={
                  readingPage() ||
                  savingCopy() ||
                  !item().title.trim() ||
                  !item().text.trim() ||
                  copyTooLarge()
                }
                onClick={() => void saveReviewedCopy()}
              >
                {savingCopy() ? 'Saving...' : 'Save to Library'}
              </button>
            </footer>
          </dialog>
        )}
      </Show>
      <main class="surface" aria-label={names[route()]}>
        {!loaded() ? (
          <div class="page">
            <h1>Wayfinder</h1>
            <p class="card-empty" role="status">
              {error() || 'Opening workspace data…'}
            </p>
            {error() && <Button action={() => void refresh().catch(fail)}>Retry</Button>}
          </div>
        ) : route() === 'home' ? (
          renderHome()
        ) : route() === 'chats' ? (
          widget() ? (
            <div class="page">
              <h1>Chats</h1>
              <p class="card-empty">This conversation is open in Quick Chat.</p>
              <Button action={handoffChat}>Open in Chats</Button>
            </div>
          ) : (
            renderChats()
          )
        ) : route() === 'activity' ? (
          renderActivity()
        ) : route() === 'settings' ? (
          renderSettings()
        ) : ['library', 'workspaces'].includes(route()) ? null : (
          renderOther()
        )}
        {loaded() && (
          <div hidden={route() !== 'library'}>
            <LibraryPage
              active={active()}
              workspaces={data().workspaces}
              requested={documentRequest()}
              visible={route() === 'library'}
              changed={refresh}
            />
          </div>
        )}
        {loaded() && (
          <div hidden={route() !== 'workspaces'}>
            <WorkspacesPage
              active={active()}
              workspaces={data().workspaces}
              requested={target()}
              visible={route() === 'workspaces'}
              activate={switchWorkspace}
              create={() => navigate('new-workspace')}
              changed={refresh}
              openDocument={openDocument}
              openTask={(w, id) => void openWorkspaceTask(w, id)}
              openConversation={(w, id) => void openWorkspaceChat(w, id)}
            />
          </div>
        )}
      </main>
      {loaded() && widget() && (
        <section class={'quick-chat-widget' + (widgetWide() ? ' wide' : '')} aria-label="Quick Chat Widget">
          <header class="quick-chat-header">
            <Icon name="logo" />
            <div class="truncate">
              <h2>Quick Chat</h2>
              <span class="small">{workspace()?.name || 'Choose workspace'}</span>
            </div>
            <Button
              glyph="panel"
              action={() =>
                void saveLayout({ ...layout(), quickChat: widgetWide() ? 'compact' : 'expanded' })
              }
            >
              {widgetWide() ? 'Compact' : 'Expand'}
            </Button>
            <Button glyph="arrow" action={handoffChat}>
              Open in Chats
            </Button>
            <button
              type="button"
              class="icon-btn ghost"
              aria-label="Close Quick Chat"
              title="Close Quick Chat"
              ref={(el) => {
                widgetHeader = el;
              }}
              onClick={toggleWidget}
            >
              <Icon name="close" size="sm" />
            </button>
          </header>
          {renderChats(true)}
        </section>
      )}
      {loaded() && error() && (
        <div class="toast" role="alert">
          <span>{error()}</span>
          <button onClick={() => setError('')} aria-label="Dismiss message">
            ×
          </button>
        </div>
      )}
    </div>
  );
}

function Picker(props: {
  providers: Provider[];
  preferences: Preferences;
  selected: Model;
  choose: (model: Model) => void;
  pref: <K extends keyof Preferences>(name: K, value: Preferences[K]) => void;
  setup: (model: Model) => void;
}) {
  const [query, setQuery] = createSignal(''),
    [custom, setCustom] = createSignal<Model>(blankModel),
    [manage, setManage] = createSignal(false);
  const favorites = createMemo(() => props.preferences.favorites || []),
    recent = createMemo(() => props.preferences.recent || []),
    hidden = createMemo(() => props.preferences.hidden || []);
  const providerName = (id: string) => props.providers.find((p) => p.id === id)?.name || id;
  const matching = (item: Model) =>
    `${item.id} ${providerName(item.provider)}`.toLowerCase().includes(query().trim().toLowerCase()) &&
    (manage() || !hidden().some((m) => same(m, item)));

  const groups = createMemo(() => {
    const seen = new Set<string>();
    const sections = [
      ['Favorites', favorites()],
      ['Recent', recent()],
      [providerName(initialModel.provider), [initialModel]],
    ] as const;
    return sections
      .map(([group, items]) => ({
        group,
        rows: items.filter((item) => {
          const key = modelKey(item);
          if (!matching(item) || seen.has(key)) return false;
          seen.add(key);
          return true;
        }),
      }))
      .filter((section) => section.rows.length > 0);
  });
  return (
    <div class="model-inline">
      <div class="page-tabs">
        <label class="dialog-search">
          <Icon name="search" size="sm" />
          <span class="sr-only">Search models</span>
          <input
            aria-label="Search models"
            type="search"
            value={query()}
            placeholder="Search models"
            onInput={(e) => setQuery(e.target.value)}
            autofocus
          />
        </label>
        <Button glyph="sliders" action={() => setManage(!manage())}>
          {manage() ? 'Back to models' : 'Manage models'}
        </Button>
      </div>
      {groups().map(({ group, rows }) => (
        <section>
          <div class="model-section">{group}</div>
          {rows.map((item) => (
            <div class="picker-row">
              <button
                class={`model-row ${same(item, props.selected) ? 'hot' : ''}`}
                aria-pressed={same(item, props.selected)}
                onClick={() => props.choose(item)}
              >
                <span class="item-token">
                  {same(item, props.selected) && <Icon name="check" size="sm" />}
                </span>
                <strong class="model-name truncate">{item.id}</strong>
                <span class="small model-provider">{providerName(item.provider)}</span>
              </button>
              {manage() ? (
                <Square
                  glyph="sliders"
                  label={hidden().some((m) => same(m, item)) ? 'Show model' : 'Hide model'}
                  action={() =>
                    props.pref(
                      'hidden',
                      hidden().some((m) => same(m, item))
                        ? hidden().filter((m) => !same(m, item))
                        : [...hidden(), item],
                    )
                  }
                />
              ) : (
                <Square
                  glyph="star"
                  label={favorites().some((m) => same(m, item)) ? 'Remove favorite' : 'Favorite model'}
                  pressed={favorites().some((m) => same(m, item))}
                  action={() =>
                    props.pref(
                      'favorites',
                      favorites().some((m) => same(m, item))
                        ? favorites().filter((m) => !same(m, item))
                        : [item, ...favorites()],
                    )
                  }
                />
              )}
            </div>
          ))}
        </section>
      ))}
      {!groups().length && <p class="card-empty">No saved models match this search.</p>}
      <form
        class="inline-form picker-manual"
        onSubmit={(e) => {
          e.preventDefault();
          if (custom().id.trim())
            props.choose({ ...custom(), id: custom().id.trim(), endpoint: custom().endpoint?.trim() });
        }}
      >
        <h3>Use a provider model</h3>
        <div class="filters">
          <label>
            Provider
            <select
              value={custom().provider}
              onInput={(e) => setCustom({ provider: e.target.value, id: custom().id })}
            >
              {props.providers.map((p) => (
                <option value={p.id}>{p.name}</option>
              ))}
            </select>
          </label>
          <label>
            Model ID
            <input
              required
              value={custom().id}
              maxLength={180}
              onInput={(e) => setCustom({ ...custom(), id: e.target.value })}
            />
          </label>
        </div>
        {custom().provider === 'custom' && (
          <label>
            HTTPS endpoint
            <input
              required
              type="url"
              value={custom().endpoint || ''}
              onInput={(e) => setCustom({ ...custom(), endpoint: e.target.value })}
            />
          </label>
        )}
        <div class="row">
          {hasVariants(custom()) && (
            <label>
              Variant
              <select
                value={custom().variant || 'default'}
                onInput={(e) => setCustom({ ...custom(), variant: e.target.value })}
              >
                <option value="default">Default</option>
                <option value="no_thinking">No thinking</option>
                <option value="thinking">Thinking</option>
              </select>
            </label>
          )}
          <Button primary type="submit" disabled={!custom().id.trim()}>
            Use model
          </Button>
          <Button glyph="link" action={() => props.setup(custom())}>
            Provider setup
          </Button>
        </div>
      </form>
    </div>
  );
}

const root = document.getElementById('root');
if (root) render(() => <App />, root);
