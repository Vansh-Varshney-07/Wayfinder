import {useLayoutEffect} from 'react';
import {FilesPanel,Recovery,WindowsTimer,BrowserPanel} from './operations';
import {filePrompt,parseActions,type Step} from './file-agent';
import {plannerPrompt,proposedSteps} from './agent';
import {documentText} from './documents';
import {WorkflowPanel} from './workflow';
import {duplicateReport,readSources,sourcePacket,skippedLine,type SourceBatch} from './sources';
import {useEffect, useRef, useState, type FormEvent, type ReactNode} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import {Icon, type Glyph} from './icons';
import {WorkspaceSearch, type SearchControl, type SearchResult, type Shortcut} from './workspace-search';
import {applyAppearance, builtinThemes, defaultAppearance, ThemeCatalog, type Appearance, type AppearanceMode, type ThemeMode, type ThemePreset} from './theme-catalog';
import {defaultLayout, LayoutSettings, SettingsFrame, type Layout} from './settings';
import {ariaKeys, bindingFor, commands, defaultShortcuts, keyLabel, pressedBinding, ShortcutEditor, type ShortcutEdit, type ShortcutState} from './shortcuts';
import './style.css';
import './workspace.css';
import {LibraryPage, type LibraryItem, type DocumentRequest} from './library';
import {WorkspacesPage, type Workspace} from './workspaces';

type Named = {id: string; name: string};
type Model = {provider: string; id: string; endpoint?: string; variant?: string};
type Chat = {id: string; project: string | null; title: string; model: Model | null; pinned: number; archived: number};
type Message = {role: 'user' | 'assistant'; text: string; at: number};
type Task = {due?:number|null;trial:boolean;copy:boolean;output:string|null;id: string; title: string; state: string; stage: string | null; recorded: string | null; project: string | null; conversation: string | null};
type Event = {id: string; workspace: string; kind: string; summary: string; when: string; task:string|null};
type TaskEvent = Omit<Event,'workspace'|'task'>;
type Connection = {service: string; account: string; verified: number};
type Provider = Named & {destination: string};
type HomeCard = {id: Card; visible: boolean};
type ActivityView = {id:string; name:string; tab:Tab; query:string; global:boolean; mode:'timeline'|'table'; range:number};
type Preferences = {theme?: ThemeMode; appearance?: Appearance; layout?:Layout; keyboardShortcuts?:ShortcutState; home?: HomeCard[]; defaultModel?: Model; favorites?: Model[]; recent?: Model[]; hidden?: Model[]; profile?: string; sidebar?: boolean; searchShortcuts?: Shortcut[]; activityViews?: ActivityView[]; nvidiaAllowed?:boolean; automaticMemory?:boolean;reviewPlans?:boolean;publicPages?:boolean;localSchedules?:boolean;hostedProviders?:string[]};
type Snapshot = {active: string | null; workspaces: Workspace[]; projects: Named[]; chats: Chat[]; tasks: Task[]; events: Event[]; globalEvents: Event[]; providers: Provider[]; connections: Connection[]; library: LibraryItem[]; preferences: Preferences; themePresets?:ThemePreset[]};
const empty: Snapshot = {active:null,workspaces:[],projects:[],chats:[],tasks:[],events:[],globalEvents:[],providers:[],connections:[],library:[],preferences:{}};
const tabs = {history:'History',running:'Running Tasks',needs_attention:'Needs Attention',scheduled:'Scheduled',completed:'Completed',queued:'Queued',paused:'Paused',failed:'Failed',cancelled:'Cancelled'};
type Tab = keyof typeof tabs;
type Card = 'running'|'needs_attention'|'scheduled'|'completed'|'overview'|'connections'|'recent_activity'|'widget';
const cards: Record<Card,[string,Glyph,string]> = {
  running:['Running Tasks','play','No running tasks.'], needs_attention:['Needs Attention','alert','No items need attention.'], scheduled:['Scheduled','calendar','No scheduled tasks.'], completed:['Completed','done','No completed tasks.'], overview:['Workspace Overview','folder','No projects yet.'], connections:['Connections','link','No verified connections in this workspace.'],
  recent_activity:['Recent Activity','activity','No activity recorded in this workspace.'], widget:['Widget','chat','']
};
const defaultCards = (['needs_attention','running','scheduled','completed','widget','overview','connections','recent_activity'] as Card[]).map(id=>({id,visible:true}));
const taskTab=(state:string):Tab=>Object.hasOwn(tabs,state)?state as Tab:'history';
const activityLabel=(state:string)=>tabs[taskTab(state)]||state.replaceAll('_',' ');
const routes = [['home','Home','home'],['chats','Chats','chat'],['activity','Activity','activity'],['library','Library','file'],['files','Files','folder'],['browser','Browser Sessions','globe'],['automations','Automations','automation']] as const;
const resources = [['agents','Agents','shield'],['skills','Skills','layers'],['tools','Tools','sliders']] as const;
const names: Record<string,string> = Object.fromEntries([...routes,...resources,['workspaces','Workspaces'],['new-workspace','New workspace'],['connections','Connections'],['security','Security'],['settings','Settings'],['customize','Customize Home'],['profile','Profile'],['data','Data']].map(([id,name])=>[id,name]));
const initialModel: Model = {provider:'nvidia',id:'nvidia/nemotron-3.5-lightning-30b-a3b'};
const blankModel: Model = {provider:'ollama',id:''};
const modelKey = (m:Model)=>`${m.provider}|${m.id}|${m.endpoint||''}|${m.variant||''}`;
const same = (a:Model,b:Model)=>modelKey(a)===modelKey(b);
const hasVariants = (model:Model)=>model.provider===initialModel.provider&&model.id===initialModel.id;
const isNvidia=(provider:string)=>provider==='nvidia'||provider==='llama';
const date = (stamp:number)=>new Intl.DateTimeFormat(undefined,{dateStyle:'medium',timeStyle:'short'}).format(stamp);

function Button({children,glyph,action,primary=false,ghost=false,type='button',disabled=false}:{children?:ReactNode;glyph?:Glyph;action?:()=>void;primary?:boolean;ghost?:boolean;type?:'button'|'submit';disabled?:boolean}) {
  return <button type={type} disabled={disabled} onClick={action} className={`btn${primary?' primary':''}${ghost?' ghost':''}`}>{glyph&&<Icon name={glyph} size="sm"/>}{children}</button>;
}
function Square({label,glyph,action,pressed}:{label:string;glyph:Glyph;action:()=>void;pressed?:boolean}) {
  return <button type="button" aria-label={label} title={label} aria-pressed={pressed} onClick={action} className="icon-btn ghost"><Icon name={glyph} size="sm"/></button>;
}
function contours(canvas: HTMLCanvasElement | null) {
  if(!canvas) return;
  const width=canvas.clientWidth, height=canvas.clientHeight;
  const scale=devicePixelRatio||1;
  canvas.width=width*scale; canvas.height=height*scale;
  const ctx=canvas.getContext('2d'); if(!ctx)return;
  ctx.scale(scale,scale); ctx.globalAlpha=.24; ctx.strokeStyle=getComputedStyle(document.documentElement).getPropertyValue('--accent');
  for(let i=0;i<15;i++) {
    const y=(i-7)*13;
    ctx.beginPath();ctx.moveTo(0,y+height*.8);ctx.bezierCurveTo(width*.23,y+22,width*.36,y+height*1.1,width*.58,y+height*.58);ctx.bezierCurveTo(width*.77,y+18,width*.8,y+height*.58,width,y+height*.44);ctx.stroke();
  }
}

function App() {
  const [data,setData]=useState(empty), [loaded,setLoaded]=useState(false), [error,setError]=useState('');
  const [proposal,setProposal]=useState<{workspace:string;steps:Step[]}>();
  const [route,go]=useState('home'), [group,setGroup]=useState(false), [tab,setTab]=useState<Tab>('history'), [target,setTarget]=useState('');
  const [settings,setSettings]=useState('general'), [form,setForm]=useState('');
  const [chat,setChat]=useState(''), [project,setProject]=useState<string|null>(null), [messages,setMessages]=useState<Message[]>([]);
  const [drafts,setDrafts]=useState<Record<string,string>>({}), [pending,setPending]=useState<Record<string,string>>({});
  const [rail,setRail]=useState(innerWidth>630), [details,setDetails]=useState(false), [picker,setPicker]=useState(false), [chatOptions,setChatOptions]=useState(false), [adding,setAdding]=useState(false);
  const [modelOverride,setOverride]=useState<Record<string,Model>>({}), [permission,setPermission]=useState(''), [plan,setPlan]=useState(false), [chatExtra,setExtra]=useState('');
  const [approvalReturn,setApprovalReturn]=useState<{route:string;widget:boolean;workspace:string}|null>(null);
  const [scopePolicyBusy,setScopePolicyBusy]=useState(false);
  const [documentRequest,setDocumentRequest]=useState<DocumentRequest|null>(null);
  const [projectFilter,setProjectFilter]=useState('all'), [days,setDays]=useState(7), [global,setGlobal]=useState(false), [historyMode,setHistoryMode]=useState<ActivityView['mode']>('timeline');
  const [activityQuery,setActivityQuery]=useState(''), [activityRange,setActivityRange]=useState(0), [activityView,setActivityView]=useState(''), [viewName,setViewName]=useState<string|null>(null);
  const [taskHistory,setTaskHistory]=useState<{scope:string; items:TaskEvent[]; error?:boolean}|null>(null);
  const [widget,setWidget]=useState(false), [widgetRail,setWidgetRail]=useState(false);
  const [systemDark,setSystemDark]=useState(()=>matchMedia('(prefers-color-scheme: dark)').matches);
  const [themePreview,setThemePreview]=useState<ThemePreset|null>(null);
  const [appearanceBusy,setAppearanceBusy]=useState(false), [layoutBusy,setLayoutBusy]=useState(false);
  const [references,setReferences]=useState<Record<string,string[]>>({});
  const [library,setLibrary]=useState<{name?:string;title?:string;description?:string;id?:string}[]>([]);
  const [googleService,setGoogleService]=useState('gmail');
  const [account,setAccount]=useState(''), [providerStatus,setProviderStatus]=useState(''), [key,setKey]=useState(''), [setupModel,setSetupModel]=useState<Model>(blankModel), [providerBusy,setProviderBusy]=useState(false);
  const searchControl=useRef<SearchControl>(null), prompt=useRef<HTMLTextAreaElement>(null), scroll=useRef<HTMLDivElement>(null), fileInput=useRef<HTMLInputElement>(null), canvas=useRef<HTMLCanvasElement>(null);
  const widgetHeader=useRef<HTMLButtonElement>(null), widgetReturn=useRef<HTMLElement|null>(null);
  const detailReturn=useRef<HTMLElement|null>(null);
  const requestVersion=useRef(0);
  const sending=useRef(new Set<string>());
  const active=data.active, workspace=data.workspaces.find(w=>w.id===active), activeChat=data.chats.find(c=>c.id===chat), projectName=data.projects.find(p=>p.id===project)?.name||'Workspace chats';
  const homeCards=data.preferences.home?[...data.preferences.home,...defaultCards.filter(card=>!data.preferences.home?.some(saved=>saved.id===card.id))]:defaultCards;
  const appearance=data.preferences.appearance||defaultAppearance(data.preferences.theme);
  const mode=appearance.mode==='system'?(systemDark?'dark':'light'):appearance.mode;
  const theme=themePreview?(themePreview.light?'light':'dark'):mode;
  const themes=[...builtinThemes,...(data.themePresets||[])];
  const preset=themePreview||themes.find(item=>item.id===appearance[theme]);
  const layout=data.preferences.layout||{...defaultLayout,sidebar:data.preferences.sidebar!==false};
  const widgetWide=layout.quickChat==='expanded';
  const shortcuts=data.preferences.keyboardShortcuts||defaultShortcuts;
  const searchBinding=bindingFor(shortcuts,'search'), quickChatBinding=bindingFor(shortcuts,'quick-chat');
  const channel=`${active||''}/${chat||project||'new'}`;
  const currentChannel=useRef(channel);
  currentChannel.current=channel;
  const draft=drafts[channel]||'';
  const model=activeChat?.model||modelOverride[channel]||data.preferences.defaultModel||blankModel;
    const modelLabel=(item:Model)=>item.id?`${item.id}${item.variant==='thinking'?' · Thinking':item.variant==='no_thinking'?' · No thinking':''}`:'Select model';
  const label=(p:string)=>data.providers.find(entry=>entry.id===p)?.name||p;
  const modelRoute=`${channel}/${modelKey(model)}`;
  const nvidiaModel=isNvidia(model.provider);
  const nvidiaAllowed=data.preferences.nvidiaAllowed===true;
  const hostedProviders=data.preferences.hostedProviders||[];
  const modelAllowed=model.provider==='ollama'||(nvidiaModel?nvidiaAllowed:hostedProviders.includes(model.provider));
  const automaticMemory=data.preferences.automaticMemory!==false;
  const selectedTask=data.tasks.find(t=>t.id===target);
  const selectedEvent=(global?data.globalEvents:data.events).find(event=>event.id===target);

  async function refresh() {
    const version=++requestVersion.current;
    const next=await invoke<Snapshot>('snapshot');
    if(version===requestVersion.current) {if(!loaded)setError('');setData(next);setLoaded(true);}
  }
  useEffect(()=>{
    const onFocus=()=>{if(loaded)void refresh().catch(fail);};
    window.addEventListener('focus',onFocus);
    return ()=>window.removeEventListener('focus',onFocus);
  },[loaded]);
  useEffect(()=>{
    const times=data.tasks.flatMap(task=>task.due?[task.due]:[]);
    if(!times.length)return;
    const delay=Math.max(1000,Math.min(60000,Math.min(...times)-Date.now()+300));
    const timer=setTimeout(()=>void refresh().catch(fail),delay);
    return ()=>clearTimeout(timer);
  },[data.tasks]);
  useEffect(()=>{
    if(!Object.keys(pending).length)return;
    const timer=setTimeout(()=>void refresh().catch(fail),400);
    return ()=>clearTimeout(timer);
  },[pending]);
  function fail(reason:unknown){ setError(String(reason)); }
  async function action(command:string,args:Record<string,unknown>={}) {
    setError('');
    try {await invoke(command,args);await refresh();return true;} catch(reason) {fail(reason);return false;}
  }
  function pref<K extends keyof Preferences>(name:K,value:Preferences[K]) {
    setData(previous=>({...previous,preferences:{...previous.preferences,[name]:value}}));
    void invoke('preference',{key:name,value}).catch(fail);
  }
  async function savePreference<K extends 'appearance'|'layout'>(name:K,value:Preferences[K]) {
    await invoke('preference',{key:name,value});
    setData(previous=>({...previous,preferences:{...previous.preferences,[name]:value}}));
  }
  async function saveAppearance(value:Appearance) {
    if(appearanceBusy)return;
    setAppearanceBusy(true);setError('');
    try {await savePreference('appearance',value);setThemePreview(null);}
    catch(reason){fail(reason);}
    finally{setAppearanceBusy(false);}
  }
  function setThemeMode(mode:AppearanceMode) {
    setThemePreview(null);
    void saveAppearance({...appearance,mode});
  }
  function applyThemePreview() {
    if(!themePreview)return;
    const slot=themePreview.light?'light':'dark';
    void saveAppearance({...appearance,mode:appearance.mode==='system'?'system':slot,[slot]:themePreview.id});
  }
  async function saveLayout(value:Layout) {
    if(layoutBusy)return;
    setLayoutBusy(true);setError('');
    try{await savePreference('layout',value);}catch(reason){fail(reason);}finally{setLayoutBusy(false);}
  }
  async function editShortcut(edit:ShortcutEdit,revision:number) {
    try {
      const saved=await invoke<ShortcutState>('update_shortcut',{revision,edit});
      setData(previous=>({...previous,preferences:{...previous.preferences,keyboardShortcuts:saved}}));
    } catch(reason) {
      if(String(reason).includes('another window'))await refresh().catch(fail);
      throw reason;
    }
  }
  function chooseSettings(section:string) {
    setSettings(section);setKey('');setProviderStatus('');setThemePreview(null);
  }
  async function scopedPref<K extends 'searchShortcuts'|'activityViews'|'nvidiaAllowed'|'automaticMemory'|'reviewPlans'|'publicPages'|'localSchedules'|'hostedProviders'>(key:K,value:Preferences[K]) {
    if(!active)return false;
    return action('preference',{key:`${key}:${active}`,value});
  }
  async function setWorkspacePolicy(key:'nvidiaAllowed'|'automaticMemory'|'reviewPlans'|'publicPages'|'localSchedules', value:boolean) {
    if(scopePolicyBusy)return;
    setScopePolicyBusy(true);
    try{await scopedPref(key,value);}finally{setScopePolicyBusy(false);}
  }
  function navigate(next:string) {
    if(next!=='files')setProposal(undefined);
    if(next==='artifacts')next='library';
    searchControl.current?.close();setWidget(false);setError('');setTarget('');setForm('');setThemePreview(null);setApprovalReturn(null);
    if(next==='chats'&&route!=='chats') {setChat('');setPicker(false);setExtra('');}
    if(next==='activity') setTab('history');
    go(next);
  }
  function openNvidiaSettings() {
    if(!active)return;
    navigate('settings');chooseSettings('providers');setSetupModel({...model,provider:'nvidia'});setExtra('');
    setApprovalReturn({route,widget,workspace:active});
    requestAnimationFrame(()=>document.getElementById('setting-nvidia')?.focus());
  }
  function returnFromApproval() {
    if(!approvalReturn||approvalReturn.workspace!==active)return;
    go(approvalReturn.route);setWidget(approvalReturn.widget);setApprovalReturn(null);
    requestAnimationFrame(()=>prompt.current?.focus());
  }
  function openActivity(next:Tab,id='') {
    navigate('activity');detailReturn.current=null;setGlobal(false);setActivityQuery('');setActivityRange(0);setActivityView('');setViewName(null);setTab(next);setTarget(id);
  }
  function openChat(item:Chat,withinWidget=false) {
    if(!withinWidget)navigate('chats');
    setProject(item.project);setChat(item.id);setPicker(false);setExtra('');setChatOptions(false);
  }
  function toggleWidget() {
    if(widget) {
      setWidget(false);
      requestAnimationFrame(()=>{const origin=widgetReturn.current;if(origin?.isConnected)origin.focus();});
    }else{
      widgetReturn.current=document.activeElement instanceof HTMLElement?document.activeElement:null;
      searchControl.current?.close();setWidget(true);
    }
  }
  function handoffChat() {
    setWidget(false);go('chats');
    requestAnimationFrame(()=>prompt.current?.focus());
  }
  function addReference(item:SearchResult) {
    setReferences(items=>({...items,[channel]:[...new Set([...(items[channel]||[]),item.title])]}));
    if(route!=='chats'&&!widget)toggleWidget();
    requestAnimationFrame(()=>prompt.current?.focus());
  }
  async function switchWorkspace(id:string) {
    if(!await action('activate_workspace',{id})) return;
    setChat('');setProject(null);setProjectFilter('all');setPicker(false);setPermission('');setProviderStatus('');setActivityView('');setActivityQuery('');setActivityRange(0);navigate('home');
  }
  function newChat(next=project) {setChat('');setProject(next);setPicker(false);setChatOptions(false);setExtra('');setPermission('');setPlan(false);queueMicrotask(()=>prompt.current?.focus());}

  useEffect(()=>{void refresh().catch(fail);},[]);
  useEffect(()=>{
    const system=matchMedia('(prefers-color-scheme: dark)');
    const update=()=>setSystemDark(system.matches);
    system.addEventListener('change',update);
    return()=>system.removeEventListener('change',update);
  },[]);
  useLayoutEffect(()=>{
    applyAppearance(theme,preset);
    contours(canvas.current);
    if(loaded&&!themePreview){
      try { localStorage.setItem('wayfinder.display',JSON.stringify({theme,preset})); } catch { /* Optional practice-window mirror */ }
    }
  },[theme,preset,route,loaded,themePreview]);
  useEffect(()=>{const resize=()=>contours(canvas.current);window.addEventListener('resize',resize);return()=>window.removeEventListener('resize',resize);},[]);
  useEffect(()=>{
    setMessages([]); if(!active||!chat)return;
    let current=true;
    void invoke<Message[]>('messages',{workspace:active,id:chat}).then(value=>{if(current)setMessages(value);}).catch(reason=>{if(current)fail(reason);});
    return()=>{current=false;};
  },[active,chat,data.chats]);
  useEffect(()=>{if(scroll.current) scroll.current.scrollTop=scroll.current.scrollHeight;},[messages,pending]);
  useEffect(()=>{
    setLibrary([]);
    if(!['agents','skills','tools'].includes(route))return;
    let current=true; void invoke<typeof library>('resources',{kind:route}).then(value=>{if(current)setLibrary(value);}).catch(fail);
    return()=>{current=false;};
  },[route]);
  useEffect(()=>{
    setTaskHistory(null);
    if(route!=='activity'||!active||!selectedTask)return;
    let current=true;
    const scope=`${active}/${selectedTask.id}`;
    void invoke<TaskEvent[]>('task_history',{workspace:active,task:selectedTask.id})
      .then(items=>{if(current)setTaskHistory({scope,items});})
      .catch(()=>{if(current)setTaskHistory({scope,items:[],error:true});});
    return()=>{current=false;};
  },[route,active,selectedTask]);
  useEffect(()=>{
    if(widget&&loaded)(prompt.current||widgetHeader.current)?.focus();
  },[widget,loaded]);
  useEffect(()=>{
    const keyboard=(e:KeyboardEvent)=>{
      if(e.defaultPrevented||e.isComposing||document.querySelector('dialog[open]'))return;
      if(e.key==='Escape'){
        if(searchControl.current?.close(true)){e.preventDefault();return;}
        if(widget){e.preventDefault();toggleWidget();return;}
        if(themePreview&&!appearanceBusy){e.preventDefault();setThemePreview(null);}
        return;
      }
      if(!loaded)return;
      const binding=pressedBinding(e);
      if(!binding)return;
      const compatible=e.metaKey&&!e.ctrlKey&&!e.altKey&&e.key.toLowerCase()==='k'?binding.replace('Win+','Ctrl+'):null;
      const match=commands.find(command=>bindingFor(shortcuts,command.id)===binding||
        (compatible===command.binding&&['search','destinations'].includes(command.id)&&!Object.hasOwn(shortcuts.overrides,command.id)));
      if(!match)return;
      e.preventDefault();
      if(match.id==='search'||match.id==='destinations')searchControl.current?.open(match.id==='search'?'all':'pages');
      if(match.id==='quick-chat')toggleWidget();
      if(match.id==='settings')navigate('settings');
    };
    window.addEventListener('keydown',keyboard);return()=>window.removeEventListener('keydown',keyboard);
  },[widget,shortcuts,loaded,themePreview,appearanceBusy,route]);

  const [review,setReview]=useState<{channel:string;title:string;text:string;source:SourceBatch|false;edited?:boolean;request:string;fingerprint?:string}|null>(null);
  const copyTooLarge=!!review&&new TextEncoder().encode(review.text).length>1048576;
  const [phrase,setPhrase]=useState('');
  const [savingCopy,setSavingCopy]=useState(false);
  const [copyError,setCopyError]=useState('');
  const reviewDialog=useRef<HTMLDialogElement>(null);
  useEffect(()=>{
    if(review?.channel!==channel){setReview(null);return;}
    if(review){setCopyError('');reviewDialog.current?.showModal();}
  },[channel,review?.channel]);
  const readVersion=useRef(0);
  const [pageUrl,setPageUrl]=useState('');
  const [readingPage,setReadingPage]=useState(false);
  useEffect(()=>{readVersion.current++;setPageUrl('');},[channel]);
  const [chosenLinks,setChosenLinks]=useState<string[]>([]);
  async function reviewPage(address:string|string[]=pageUrl, previous?:SourceBatch){
    if(!active||readingPage)return;
    const version=++readVersion.current;
    const urls=Array.isArray(address)?address:[address.trim()];
    setReadingPage(true);
    try{
      const results=await invoke<Array<{text:string;links:string[];error?:string}>>('public_pages',{workspace:active,urls});
      const source:SourceBatch={sources:[...(previous?.sources||[])],skipped:[...(previous?.skipped||[])]};
      for(const [index,result] of results.entries()){
        if(version!==readVersion.current||currentChannel.current!==channel)return;
        const url=urls[index],position=source.sources.length+source.skipped.length+1;
        try{
          if(result.error)throw Error(result.error);
          const batch=await readSources([new File([result.text],new URL(url).hostname+'.txt')]);
          source.sources.push({...batch.sources[0],position,url,links:result.links});
        }catch(error){source.skipped.push({name:url,position,reason:String(error)});}
      }
      if(version!==readVersion.current||currentChannel.current!==channel)return;
      if(!source.sources.length)throw Error(source.skipped.map(skippedLine).join('\n'));
      setChosenLinks([]);setExtra('');setPhrase('');setCopyError('');
      setReview({channel,request:crypto.randomUUID().replaceAll('-',''),title:previous&&review?review.title:'Web research',text:sourcePacket(source),source});
      setPageUrl('');
    }catch(reason){if(currentChannel.current===channel)previous?setCopyError(String(reason)):fail(reason);}
    finally{setReadingPage(false);}
  }
  async function reviewFiles(files:File[]) {
    const version=++readVersion.current;
    setError('');
    if(!active)throw Error('Choose a workspace first.');
    const source=await readSources(files,(format,bytes)=>documentText(active,format,bytes)).catch(reason=>{
      if(version===readVersion.current&&currentChannel.current===channel)fail(reason);
    });
    if(!source||version!==readVersion.current||currentChannel.current!==channel)return;
    setExtra('');
    setPhrase('');
    setReview({channel,request:crypto.randomUUID().replaceAll('-',''),title:'Source notes',text:sourcePacket(source),source});
  }
  async function reviewWorkflowCopy(task:string){
    if(!active)return;
    try {
      const result=await invoke<{id:string;document?:{item:LibraryItem}}>('review_workflow_copy',{workspace:active,task});
      if(currentChannel.current!==channel)return;
      if(result.document)openDocument(active,result.document.item.id);
      else await resumeCopy(result.id);
      await refresh();
    }catch(reason){fail(reason);}
  }
  async function resumeCopy(task:string){
    if(!active)return;
    try{
      const result=await invoke<{draft:{name:string;text:string};message:string}>('library_command',{
        request:{action:'review_copy',workspace:active,task}
      });
      if(currentChannel.current===channel)setReview({channel,request:task,fingerprint:result.message,
        title:result.draft.name,text:result.draft.text,source:false});
    }catch{fail('This review is unavailable. Check Activity for the latest decision.');void refresh().catch(fail);}
  }
  async function saveReviewedCopy(mode:'save'|'later'|'decline'='save'){
    if(!active||!review||savingCopy||review.channel!==channel)return;
    setSavingCopy(true);setCopyError('');
    try {
      const request=review.fingerprint?
        {action:'decide_copy',workspace:active,task:review.request,fingerprint:review.fingerprint,approve:mode==='save'}:
        {action:'create_draft_copy',workspace:active,request_id:review.request,defer:mode==='later',name:review.title.trim(),text:review.text};
      const result=await invoke<{document: {item:LibraryItem}|null}>('library_command',{request});
      if(currentChannel.current===channel){
        setReview(null);setWidget(false);
        if(result.document)openDocument(active,result.document.item.id);
        else openActivity(mode==='later'?'needs_attention':'cancelled',review.request);
      }
      void refresh().catch(fail);
    }catch{setCopyError('Could not confirm this change. Check Activity before starting another copy.');void refresh().catch(fail);}
    finally{setSavingCopy(false);}
  }
  async function suggestMode(){
    try {
      const mode=await invoke<'files'|'browser'|'team'|'agent'>('suggest_mode',{goal:draft});
      if(currentChannel.current!==channel)return;
      if(mode==='browser'){navigate('browser');return;}
      setDrafts(old=>old[channel]===draft?{...old,[channel]:'/'+mode+' '+draft}:old);
      setPlan(false);setExtra('execution');prompt.current?.focus();
    }catch(reason){fail(reason);}
  }
  async function send(event:FormEvent) {
    event.preventDefault(); if(!active||!draft.trim()||pending[chat]||sending.current.has(channel))return;
    const workspaceId=active, originalDraft=draft, previous=channel;
    let text=draft.trim();
    if(/^\/agent(?:\s|$)/.test(text)){
      try{text=plannerPrompt(text.slice(6));}catch(reason){fail(reason);return;}
    }
    if(/^\/files(?:\s|$)/.test(text)){
      try{text=filePrompt(text.slice(6));}catch(reason){fail(reason);return;}
    }
    const localCommand=/^\/(remember|recall|forget)(?:\s|$)/.test(text);
    const multi=/^\/steps(?:\s|$)/.test(text);
    const team=/^\/team(?:\s|$)/.test(text);
    const needsReview=team||multi||(!localCommand&&data.preferences.reviewPlans);
    const steps=multi?text.slice(6).split(/\r?\n/).map(line=>line.trim()).filter(Boolean):[text];
    if(multi&&!steps.length){fail('Enter one instruction per line after /steps.');return;}
    if(!model.id&&!localCommand){setPicker(true);fail('Select a model.');return;}
    if(!localCommand&&nvidiaModel&&!nvidiaAllowed){openNvidiaSettings();return;}
    if(!localCommand&&!modelAllowed){setExtra('permissions');fail('Allow this provider in Security for the current workspace first.');return;}
    if(!needsReview&&!localCommand&&!nvidiaModel&&model.provider!=='ollama'&&permission!==modelRoute){setExtra('permissions');fail('Review and allow this provider for the chat.');return;}
    let id=chat, requestChannel=previous;
    sending.current.add(previous);
    try {
      setError('');
      if(!id){
        id=await invoke<string>('create_chat',{workspace:workspaceId,project});
        requestChannel=`${workspaceId}/${id}`;
        sending.current.add(requestChannel);
        if(currentChannel.current===previous)setChat(id);
        const next=requestChannel;

        setReferences(values=>({...values,[next]:values[previous]||[],[previous]:[]}));
        if(model.id)await invoke('update_chat',{workspace:workspaceId,id,key:'model',value:model});
      }
      const next=requestChannel;
      if(needsReview){
        const request={workspace:workspaceId,chat:id,provider:model.provider,model:model.id,endpoint:model.endpoint||'',variant:model.variant||'',plan,team,text:team?text.slice(5).trim():''};
        const task=await invoke<string>('draft_workflow',{request,steps});
        setExtra('');setWidget(false);
        setDrafts(values=>({...values,[previous]:values[previous]===originalDraft?'':values[previous]||''}));
        openActivity('needs_attention',task);
        return;
      }
      setDrafts(values=>{
        const remaining=values[previous]===originalDraft?'':values[previous]||'';
        return {...values,[previous]:'',[next]:next===previous?remaining:values[next]||remaining};
      });
      setPending(values=>({...values,[id]:text}));
      await invoke('send',{request:{workspace:workspaceId,chat:id,provider:model.provider,model:model.id,endpoint:model.endpoint||'',variant:model.variant||'',allow_remote:!nvidiaModel&&permission===modelRoute,plan,text}});
    } catch(reason){const failed=requestChannel;fail(reason);setDrafts(values=>({...values,[failed]:values[failed]||originalDraft}));}
    finally {sending.current.delete(previous);sending.current.delete(requestChannel);if(id){setPending(values=>{const next={...values};delete next[id];return next;});}void refresh().catch(fail);}
  }

  async function choose(item:Model,target:'chat'|'settings') {
    pref('recent',[item,...(data.preferences.recent||[]).filter(m=>!same(m,item))].slice(0,8));
    if(target==='settings'){pref('defaultModel',item);return;}
    if(chat&&active){if(!await action('update_chat',{workspace:active,id:chat,key:'model',value:item}))return;}
    else setOverride(values=>({...values,[channel]:item}));
    setPermission('');setPicker(false);
  }
  async function configure(operation:string, item=setupModel) {
    if(!active||providerBusy)return;
    setProviderBusy(true);setProviderStatus('Checking…');setError('');
    try {
      const response=await invoke<{configured?:boolean;google_configured?:boolean;service?:string}>('provider',{request:{workspace:active,provider:item.provider,endpoint:item.endpoint||'',operation,account,key}});
      const summary=operation==='google_status'?(response.google_configured?'Google Workspace setup is available.':'Google Workspace OAuth client is required.'):
        response.service?response.service+' verified for this workspace.':
        operation==='save_key'?'API key saved in Windows credential storage.':operation==='remove_key'?'API key removed.':response.configured?'Provider credentials are available.':'Provider credentials are required.';
      setProviderStatus(summary);setKey('');await refresh();
    }catch(reason){setProviderStatus('');setKey('');fail(reason);}
    finally{setProviderBusy(false);}
  }
  function openDocument(workspace:string,id:string) {navigate('library');setDocumentRequest({workspace,id,nonce:Date.now()});}
  async function openWorkspaceTask(workspace:string,id:string) {if(workspace!==active)return;openActivity('history',id);}
  async function openWorkspaceChat(workspace:string,id:string) {if(workspace!==active)return;navigate('chats');setProject(null);setChat(id);}

  const routeIcons:Record<string,Glyph>=Object.fromEntries([...routes,...resources,['workspaces','Workspaces','layers'],['connections','Connections','link']].map(([id,,icon])=>[id,icon])) as Record<string,Glyph>;
  const searchRecords:SearchResult[]=[
    ...Object.entries(names).map(([id,title]):SearchResult=>({key:'page-'+id,title,kind:'Page',icon:routeIcons[id]||'sliders',
      pinnable:id==='browser'||id==='automations',open:()=>navigate(id)})),
    {key:'settings-models',title:'Models',kind:'Settings',icon:'chip',open:()=>{navigate('settings');setSettings('models');}},
    {key:'settings-theme',title:'Appearance and themes',kind:'Settings',icon:'sun',open:()=>{navigate('settings');setSettings('general');}},
    {key:'settings-shortcuts',title:'Keyboard shortcuts',kind:'Settings',icon:'sliders',open:()=>{navigate('settings');chooseSettings('shortcuts');}},
    {key:'settings-layout',title:'Panel layout',kind:'Settings',icon:'panel',open:()=>{navigate('settings');chooseSettings('layout');}},
    ...data.workspaces.map((w):SearchResult=>({key:'workspace-'+w.id,title:w.name,kind:'Workspace',icon:'layers',pinnable:true,
      detail:w.id===active?'Active workspace':undefined,open:()=>{navigate('workspaces');setTarget(w.id);}})),
    ...data.projects.map((p):SearchResult=>({key:'project-'+p.id,title:p.name,kind:'Project',icon:'folder',pinnable:true,open:()=>{navigate('chats');newChat(p.id);}})),
    ...data.tasks.map((t):SearchResult=>({key:'task-'+t.id,title:t.title,kind:'Task',icon:t.state==='needs_attention'?'alert':'activity',
      detail:t.stage||activityLabel(t.state),status:activityLabel(t.state),pinnable:true,reference:true,open:()=>openActivity(taskTab(t.state),t.id)})),
    ...data.events.map((e):SearchResult=>({key:'event-'+e.id,title:e.summary,kind:'Activity',icon:'clock',detail:e.when,open:()=>openActivity('history',e.id)})),
    ...data.chats.filter(c=>!c.archived).map((c):SearchResult=>({key:'chat-'+c.id,title:c.title,kind:'Chat',icon:'chat',
      detail:data.projects.find(p=>p.id===c.project)?.name||workspace?.name,pinnable:true,open:()=>openChat(c),
      extra:{label:'Open in Widget',run:()=>{openChat(c,true);if(!widget)toggleWidget();}}})),
    ...data.library.map((a):SearchResult=>({key:'artifact-'+a.id,title:a.name,kind:'Document',icon:'file',
      detail:workspace?.name,pinnable:true,reference:true,open:()=>active&&openDocument(active,a.id)}))
  ];

  const nav=(id:string,title:string,glyph:Glyph)=><button type="button" key={id} className="nav-button" aria-label={title} title={title} aria-keyshortcuts={id==='settings'?ariaKeys(bindingFor(shortcuts,'settings')):undefined} aria-current={route===id?'page':undefined} onClick={()=>navigate(id)}><Icon name={glyph}/><span className="nav-label">{title}</span></button>;
  const agendaTime=(stamp:string|null)=>{
    if(!stamp)return null;
    const instant=new Date(stamp.replace(' ','T'));
    const label=Number.isNaN(instant.getTime())?stamp:instant.toLocaleDateString()===new Date().toLocaleDateString()
      ?instant.toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'})
      :instant.toLocaleDateString(undefined,{month:'short',day:'numeric'});
    return <time className="item-time" title={stamp}>{label}</time>;
  };
  const taskItem=(t:Task,selectedTab:Tab)=><li className="item" key={t.id}><button className="item-btn" onClick={()=>openActivity(selectedTab,t.id)}><span className="item-token"><span className="dot"/></span><span className="truncate"><strong className="item-name truncate">{t.title}</strong><span className="item-sub truncate">{t.stage||workspace?.name}</span></span>{agendaTime(t.recorded)}</button></li>;
  function renderHome() {
    const list=homeCards.filter(card=>card.visible&&Object.hasOwn(cards,card.id));
    const current=new Date(); const greeting=current.getHours()<12?'Good morning':current.getHours()<18?'Good afternoon':'Good evening';
    const visibleTasks=data.tasks.filter(t=>(projectFilter==='all'||t.project===projectFilter)&&(!t.recorded||Date.parse(t.recorded.replace(' ','T'))>=Date.now()-days*86400000));
    const recent=data.events.filter(e=>Date.parse(e.when.replace(' ','T'))>=Date.now()-days*86400000);
    const relatedTask=chat?visibleTasks.find(t=>t.conversation===chat):undefined;
    const section=({id}:HomeCard)=>{
        const [title,glyph,emptyText]=cards[id];
        const items=visibleTasks.filter(task=>task.state===id);
        const projects=data.projects.filter(p=>projectFilter==='all'||p.id===projectFilter);
        const count=id==='overview'?projects.length:id==='connections'?data.connections.length:id==='recent_activity'?recent.length:items.length;
        const activityTab=taskTab(id);
        const latest=id==='connections'?recent.find(event=>/connection|provider|gmail/i.test(event.kind)):undefined;
        const openCard=()=>id==='widget'?toggleWidget():id==='overview'?navigate('workspaces'):id==='connections'?navigate('connections'):openActivity(activityTab);
        return <section className={['card',id==='overview'?'home-wide':id==='connections'?'home-connections':id==='widget'?'home-widget':''].join(' ')} key={id} aria-label={title} data-section={id}>
          <div className="card-heading"><span className={'tile-icon '+(id==='needs_attention'?'attention':id==='completed'?'done':id==='scheduled'?'scheduled':'')}><Icon name={glyph} size="sm"/></span>
            <h3>{id==='widget'?'Quick Chat':title}</h3>{id!=='widget'&&<span className="count">{count}</span>}<Square label={'View '+title} glyph="right" action={openCard}/></div>
          {id==='widget'?<><p className="card-empty">{activeChat?.title||'Open the Chats composer for this workspace.'}</p>
            <div className="row wrap-actions"><Button primary glyph="chat" action={toggleWidget}>Open Quick Chat</Button>{quickChatBinding&&<kbd>{keyLabel(quickChatBinding)}</kbd>}</div>
            {relatedTask&&<ul className="items">{taskItem(relatedTask,taskTab(relatedTask.state))}</ul>}</>:
            count===0?<p className="card-empty">{active?emptyText:'Choose a workspace to see its records.'}</p>:
            <ul className="items">{id==='overview'?projects.map(p=>{const total=data.chats.filter(c=>c.project===p.id&&!c.archived).length;return <li className="item" key={p.id}>
              <button className="item-btn" onClick={()=>{navigate('chats');newChat(p.id);}}><span className="item-token"><Icon name="folder" size="sm"/></span>
                <span className="item-name truncate">{p.name}</span><span className="badge">{total} {total===1?'chat':'chats'}</span></button></li>}):
              id==='connections'?data.connections.map(c=><li className="item" key={c.service+':'+c.account}><button className="item-btn" onClick={()=>navigate('connections')}>
                <span className="item-token"><Icon name="link" size="sm"/></span><span><strong className="item-name">{c.service} · {c.account}</strong><span className="item-sub">{workspace?.name}</span></span>
                <span className="badge badge-done">Verified {date(c.verified)}</span></button></li>):
              id==='recent_activity'?recent.slice(0,3).map(event=><li className="item" key={event.id}>
                <button className="item-btn" onClick={()=>openActivity('history',event.id)}><span className="item-token"><Icon name="clock" size="sm"/></span>
                  <span className="item-name truncate">{event.summary}</span>{agendaTime(event.when)}</button></li>):
              items.slice(0,3).map(t=>taskItem(t,activityTab))}</ul>}
          <div className="home-activity-link" hidden={id==="widget"?!relatedTask:!count}>
            {(id==='overview'||id==='connections')&&latest&&<button type="button" className="truncate" onClick={()=>openActivity('history',latest.id)}>{latest.summary}</button>}
            <button type="button" aria-label={'Open Activity for '+title} onClick={()=>relatedTask&&id==='widget'
              ?openActivity(taskTab(relatedTask.state),relatedTask.id):openActivity(activityTab)}>Open in Activity <Icon name="right" size="sm"/></button>
          </div>
        </section>;

    };
    const split=list.findIndex(({id})=>['overview','connections','recent_activity','widget'].includes(id));
    const columns=split>0&&list.slice(split).every(({id})=>['overview','connections','recent_activity','widget'].includes(id));
    const waiting=visibleTasks.filter(task=>task.state==='needs_attention').length;
    return <div className="page agenda">
      <section className="agenda-intro">
        <canvas ref={canvas} aria-hidden="true"/>
        <div className="agenda-meta"><button onClick={()=>navigate('workspaces')}>{workspace?.name||'Choose workspace'}</button> · <time>{new Intl.DateTimeFormat(undefined,{dateStyle:'full',timeStyle:'short'}).format(current)}</time></div>
        <h1>{greeting}{data.preferences.profile?', '+data.preferences.profile:''}</h1>
        <p>{!active?'Choose a workspace to get started.':waiting?waiting+(waiting===1?' task needs':' tasks need')+' your attention.':'No tasks need attention in this view.'}</p>
      </section>
      <div className="overview-heading"><Button glyph="sliders" action={()=>navigate('customize')}>Customize Home</Button><div className="filters"><label className="select-wrap"><Icon name="folder" size="sm"/><span className="sr-only">Project overview filter</span><select value={projectFilter} onChange={e=>setProjectFilter(e.target.value)}><option value="all">All projects</option>{data.projects.map(p=><option key={p.id} value={p.id}>{p.name}</option>)}</select></label><label className="select-wrap"><Icon name="calendar" size="sm"/><span className="sr-only">History range</span><select value={days} onChange={e=>setDays(Number(e.target.value))}>{[1,7,14,30].map(n=><option key={n} value={n}>{n===1?'Last 24 hours':`Last ${n} days`}</option>)}</select></label></div></div>
      <div className={columns?'agenda-list paired':'agenda-list'}>
        <div>{list.slice(0,columns?split:list.length).map(section)}</div>
        {columns&&<div>{list.slice(split).map(section)}</div>}
      </div>{!list.length&&<p className="card-empty">Show cards in Customize Home.</p>}</div>;
  }

  function chooseActivityItem(id:string, origin:HTMLElement) {
    detailReturn.current=origin;
    setTarget(id);
  }
  function closeActivityItem() {
    setTarget('');
    requestAnimationFrame(()=>{
      const origin=detailReturn.current;
      if(origin?.isConnected)origin.focus();
      else document.getElementById('activity-filter')?.focus();
    });
  }
  function applyActivityView(view:ActivityView) {
    setActivityView(view.id);setActivityQuery(view.query);setGlobal(view.global);setHistoryMode(view.mode);setTab(view.tab);setActivityRange(view.range||0);setTarget('');
  }
  async function saveActivityView(event:FormEvent) {
    event.preventDefault();
    const name=viewName?.trim();
    if(!name)return;
    const views=data.preferences.activityViews||[];
    const prior=views.find(view=>view.name.toLocaleLowerCase()===name.toLocaleLowerCase());
    if(!prior&&views.length>=48){fail('This workspace already has 48 Activity views.');return;}
    const view:ActivityView={id:prior?.id||crypto.randomUUID(),name,tab,query:activityQuery,global,mode:historyMode,range:activityRange};
    if(await scopedPref('activityViews',[...views.filter(item=>item.id!==view.id),view])){
      setViewName(null);applyActivityView(view);
    }
  }

  function renderActivity() {
    const query=activityQuery.trim().toLocaleLowerCase();
    const matches=(...parts:(string|null)[])=>parts.some(part=>part?.toLocaleLowerCase().includes(query));
    const withinRange=(stamp:string|null)=>!activityRange||(stamp!==null&&Date.parse(stamp.replace(' ','T'))>=Date.now()-activityRange*86400000);
    const history=(global?data.globalEvents:data.events).filter(e=>matches(e.summary,e.workspace,e.kind)&&withinRange(e.when));
    const tasks=data.tasks.filter(t=>t.state===tab&&matches(t.title,t.stage,activityLabel(t.state))&&withinRange(t.recorded));
    const live=data.tasks.filter(task=>['running','needs_attention'].includes(task.state)&&matches(task.title,task.stage)&&withinRange(task.recorded));
    const views=data.preferences.activityViews||[];
    const linkedTask=selectedEvent&&data.events.some(e=>e.id===selectedEvent.id)
      ?data.tasks.find(t=>t.id===selectedEvent.task):undefined;
    const linkedChat=selectedTask?.conversation?data.chats.find(item=>item.id===selectedTask.conversation&&!item.archived):undefined;
    const details=selectedTask&&taskHistory?.scope===active+'/'+selectedTask.id?taskHistory:null;
    const taskRow=(task:Task)=><li className="item" key={task.id}><button className="item-btn" type="button" aria-current={target===task.id||undefined}
      onClick={event=>chooseActivityItem(task.id,event.currentTarget)}><span className="tile-icon"><Icon name={task.state==='needs_attention'?'alert':'activity'} size="sm"/></span>
      <span className="truncate"><strong className="item-name truncate">{task.title}</strong><span className="item-sub">{task.due?new Date(task.due).toLocaleString():task.stage||activityLabel(task.state)}</span></span>
      <time className="item-time">{task.recorded}</time></button></li>;
    return <div className="page activity-page">
      <div className="page-heading"><div><h1>Activity</h1><p className="small">{tab==='history'&&global?'All workspaces':workspace?.name||'No workspace selected'}</p></div>
        {target&&<Button action={closeActivityItem}>Show all</Button>}</div>
      <div className="page-tabs" aria-label="Activity sections">{Object.entries(tabs).map(([key,title])=><button type="button" key={key}
        className={'btn '+(tab===key?'selected':'')} aria-pressed={tab===key} onClick={()=>{setTab(key as Tab);setTarget('');setActivityView('');}}>{title}</button>)}</div>
      <div className="activity-toolbar">
        <label className="dialog-search"><Icon name="search" size="sm"/><span className="sr-only">Filter Activity</span><input id="activity-filter" type="search"
          placeholder="Filter Activity" value={activityQuery} onChange={event=>{setActivityQuery(event.target.value);setActivityView('');}}/></label>
        <label className="select-wrap"><Icon name="calendar" size="sm"/><span className="sr-only">Activity date range</span><select value={activityRange} onChange={event=>{setActivityRange(Number(event.target.value));setActivityView('');}}>
          <option value={0}>Any date</option><option value={1}>Last 24 hours</option><option value={7}>Last 7 days</option><option value={30}>Last 30 days</option></select></label>
        {active&&<Button glyph="pin" action={()=>setViewName('')}>Save view</Button>}
      </div>
      {views.length>0&&<div className="page-tabs" aria-label="Saved Activity views">{views.map(view=><button key={view.id} className="btn"
        type="button" aria-pressed={activityView===view.id} onClick={()=>applyActivityView(view)}>{view.name}</button>)}</div>}
      {viewName!==null&&<form className="settings-section inline-form" onSubmit={event=>void saveActivityView(event)}>
        <label>View name<input value={viewName} required maxLength={48} autoFocus onChange={event=>setViewName(event.target.value)}/></label>
        <div className="row"><Button primary type="submit">Save Activity view</Button><Button action={()=>setViewName(null)}>Cancel</Button></div></form>}
      <div className={'activity-workspace'+(target?' has-inspector':'')} data-inspector={layout.inspector}>
        <div className="activity-lists">
          {tab==='history'&&live.length>0&&<section className="settings-section activity-panel"><h2>Running and Needs Attention in {workspace?.name}</h2><ul className="items">{live.map(taskRow)}</ul></section>}
          {tab==='history'?<section className="settings-section activity-panel">
            <div className="page-tabs"><button className={'btn '+(global?'selected':'')} aria-pressed={global} onClick={()=>{setGlobal(true);setTarget('');setActivityView('');}}>All workspaces</button>
              <button className={'btn '+(!global?'selected':'')} aria-pressed={!global} onClick={()=>{setGlobal(false);setTarget('');setActivityView('');}}>Current workspace</button>
              <button className={'btn '+(historyMode==='timeline'?'selected':'')} aria-pressed={historyMode==='timeline'} onClick={()=>{setHistoryMode('timeline');setActivityView('');}}>Timeline</button>
              <button className={'btn '+(historyMode==='table'?'selected':'')} aria-pressed={historyMode==='table'} onClick={()=>{setHistoryMode('table');setActivityView('');}}>Table</button></div>
            {!history.length?<p className="card-empty">No recorded activity in this view.</p>:
              historyMode==='table'?<table><thead><tr><th>Event</th><th>Workspace</th><th>Time</th></tr></thead><tbody>{history.map(e=><tr key={e.id}>
                <td><button type="button" aria-current={target===e.id||undefined} onClick={event=>chooseActivityItem(e.id,event.currentTarget)}>{e.summary}</button></td><td>{e.workspace}</td><td>{e.when}</td></tr>)}</tbody></table>:
              <ul className="items">{history.map(e=><li className="item" key={e.id}><button type="button" className="item-btn" aria-current={target===e.id||undefined}
                onClick={event=>chooseActivityItem(e.id,event.currentTarget)}><span className="item-token"><Icon name="activity" size="sm"/></span>
                <span><strong className="item-name">{e.summary}</strong><span className="item-sub">{e.workspace} · {e.kind.replaceAll('_',' ')}</span></span><time className="item-time">{e.when}</time>
              </button></li>)}</ul>}
          </section>:<section className="settings-section activity-panel"><h2>{tabs[tab]}</h2>
            {tasks.length?<ul className="items">{tasks.map(taskRow)}</ul>:<p className="card-empty">No tasks in this view.</p>}</section>}
        </div>
        {target&&<aside className="settings-section activity-inspector" aria-label={selectedTask?'Task details':'Activity details'}>
          {selectedTask?<><div className="row activity-state"><span className={'badge '+(selectedTask.state==='needs_attention'?'badge-attention':selectedTask.state==='completed'?'badge-done':'')}>{activityLabel(selectedTask.state)}</span>
            <small>{selectedTask.recorded||'Time unavailable'}</small></div>
            <h2>{selectedTask.title}</h2><p className="small">{workspace?.name}</p>
            {selectedTask.stage&&<p className="activity-stage"><strong>{selectedTask.state==='needs_attention'?'What needs attention':'Current stage'}</strong><br/>{selectedTask.stage}</p>}
            {active && selectedTask.state==='running' && /^(reply|plan)-/.test(selectedTask.id) &&
              <Button action={()=>void action('stop_task',{workspace:active,task:selectedTask.id})}>Stop response</Button>}
            {active&&selectedTask.id.startsWith('flow-')&&<WorkflowPanel key={active+'/'+selectedTask.id} workspace={active} task={selectedTask.id} refresh={refresh} fail={fail}/>}
            {selectedTask.id.startsWith('flow-')&&selectedTask.state==='completed'&&<Button action={()=>void reviewWorkflowCopy(selectedTask.id)}>Review final reply for Library</Button>}
            {selectedTask.trial&&selectedTask.state==='needs_attention'&&<Button action={()=>navigate('browser')}>Browser Sessions</Button>}
            {selectedTask.copy&&selectedTask.state==='needs_attention'&&<Button primary action={()=>void resumeCopy(selectedTask.id)}>Review copy</Button>}
            {selectedTask.output&&active&&<Button action={()=>openDocument(active,selectedTask.output!)}>Open saved document</Button>}
            {selectedTask.copy&&selectedTask.state==='completed'&&!selectedTask.output&&<p>The original document is no longer in this Library. Check Trash.</p>}
            {linkedChat&&<Button glyph="chat" action={()=>openChat(linkedChat)}>Open linked chat</Button>}
            <h3>Task history</h3>
            {!details?<p className="small" role="status">Loading recorded history…</p>:details.error?<p className="small">Task history could not be loaded.</p>:
              details.items.length?<ol className="task-timeline">{details.items.map(event=><li key={event.id}><strong>{event.summary}</strong><time>{event.when}</time></li>)}</ol>:
              <p className="small">No events have been recorded for this task.</p>}
          </>:selectedEvent?<><h2>{selectedEvent.summary}</h2><p className="small">{selectedEvent.workspace} · {selectedEvent.when}</p>
            <p className="activity-stage">{selectedEvent.kind.replaceAll('_',' ')}</p>{linkedTask&&<Button glyph="activity" action={()=>setTarget(linkedTask.id)}>Open {linkedTask.title}</Button>}</>:
            <p className="card-empty">This activity is no longer available in the current view.</p>}
        </aside>}
      </div>
    </div>;
  }

  function renderChats(compact=false) {
    const showRail=compact?widgetRail:rail, setShowRail=compact?setWidgetRail:setRail;
    return <div className={`chat-layout ${showRail?'':'hide-projects'}`}><aside className="chat-rail" hidden={!showRail} aria-label="Chat projects">
      <div className="chat-rail-head"><h2>Chats</h2><div className="row"><Square label="Search chats and workspace" glyph="search" action={()=>searchControl.current?.open()}/><Square label="Close projects sidebar" glyph="sidebar" action={()=>setShowRail(false)}/></div></div>
      <button className="btn new-chat" onClick={()=>newChat()}><Icon name="edit" size="sm"/>New chat</button><div className="scope-line"><Icon name="layers" size="sm"/><span className="truncate">{workspace?.name||'No workspace selected'}</span></div>
      <div className="project-heading"><span>Projects</span><Square label="Add project" glyph="plus" action={()=>{if(active)setAdding(value=>!value);else navigate('workspaces');}}/></div>
      {adding&&<form className="inline-form" onSubmit={async e=>{e.preventDefault();if(!active)return;const value=new FormData(e.currentTarget).get('name');try {const id=await invoke<string>('create_project',{workspace:active,name:value});await refresh();setAdding(false);newChat(id);} catch(reason){fail(reason);}}}><label>Project name<input name="name" required maxLength={48} autoFocus/></label><Button type="submit">Add project</Button></form>}
      <ul className="tree">{[{id:null,name:'Workspace chats'},...data.projects].map(p=><li key={p.id||'workspace'}><div className={`tree-project ${project===p.id?'active':''}`}><button className="project-name" onClick={()=>newChat(p.id)} title={`Start a chat in ${p.name}`}><Icon name="folder" size="sm"/><span className="truncate">{p.name}</span></button></div><ul className="chat-list">{data.chats.filter(c=>c.project===p.id&&!c.archived).map(c=><li key={c.id}><button className="chat-link" aria-current={chat===c.id||undefined} onClick={()=>openChat(c,compact)} title={c.title}>{!!c.pinned&&<Icon name="pin" size="sm"/>}<span className="truncate">{c.title}</span></button></li>)}</ul></li>)}</ul>
      <div className="chat-rail-footer">{data.projects.length} projects in this workspace</div></aside>
      <section className="chat-main" aria-label="Conversation" inert={innerWidth<=630&&showRail}><header className="chat-top"><div className="crumb"><Square label={showRail?'Hide chat projects':'Show chat projects'} glyph="sidebar" pressed={showRail} action={()=>setShowRail(!showRail)}/><span className="scope-crumb truncate">{projectName}</span><span className="scope-crumb">/</span><strong className="truncate">{activeChat?.title||'New chat'}</strong></div><div className="row">{activeChat&&<Square label="Chat options" glyph="more" pressed={chatOptions} action={()=>setChatOptions(!chatOptions)}/>}<Square label="Show chat details" glyph="panel" pressed={details} action={()=>setDetails(!details)}/></div></header>
      {!active?<div className="page"><p className="card-empty">Choose a workspace to start a chat.</p><Button action={()=>navigate('workspaces')}>Open Workspaces</Button></div>:picker?<div className="inline-picker"><div className="page-heading"><h2>Select model</h2><Button glyph="arrow" action={()=>setPicker(false)}>Back to chat</Button></div><Picker providers={data.providers} preferences={data.preferences} selected={model} choose={value=>void choose(value,'chat')} pref={pref} setup={value=>{setSetupModel(value);setProviderStatus('');setSettings('providers');navigate('settings');}}/></div>:
      <div className="chat-body"><div className={`chat-stage ${chat||messages.length?'':'empty'}`}>
      {chatOptions&&activeChat&&<div className="inline-form chat-options"><form onSubmit={async e=>{e.preventDefault();const value=new FormData(e.currentTarget).get('title');if(await action('update_chat',{workspace:active,id:chat,key:'title',value}))setChatOptions(false);}}><label>Chat title<input name="title" defaultValue={activeChat.title} maxLength={80} required/></label><Button type="submit">Rename</Button></form><div className="row"><Button glyph="pin" action={()=>void action('update_chat',{workspace:active,id:chat,key:'pinned',value:!activeChat.pinned})}>{activeChat.pinned?'Unpin':'Pin'}</Button><Button glyph="archive" action={async()=>{if(await action('update_chat',{workspace:active,id:chat,key:'archived',value:true}))newChat();}}>Archive</Button></div></div>}
      {chat?<div className="chat-messages" ref={scroll} aria-label="Messages" aria-live="polite">{messages.map((message,index)=><article className={`message ${message.role}`} key={index}><strong>{message.role==='user'?'You':'Wayfinder'}</strong><p>{message.text}</p>{message.role==='assistant'&&<button className="btn" onClick={()=>setReview({channel,request:crypto.randomUUID().replaceAll('-',''),title:'Chat response',text:message.text,source:false})}>Save to Library...</button>}{message.role==='assistant'&&proposedSteps(message.text)&&<button className="btn" disabled={!!pending[chat]} onClick={()=>{
          const steps=proposedSteps(message.text);
          if(!steps||!active||!chat)return;
          if(!model.id){setPicker(true);return;}
          void invoke<string>('draft_workflow',{request:{workspace:active,chat,provider:model.provider,model:model.id,endpoint:model.endpoint||'',variant:model.variant||'',plan:false,team:false,text:''},steps})
            .then(task=>openActivity('needs_attention',task)).catch(fail);
        }}>Review proposed workflow</button>}{message.role==='assistant'&&parseActions(message.text)&&<button className="btn" onClick={()=>{
          const steps=parseActions(message.text);if(!steps||!active)return;
          setProposal({workspace:active,steps});setWidget(false);navigate('files');
        }}>Review file actions</button>}</article>)}{pending[chat]&&<>{messages.at(-1)?.text!==pending[chat]&&<article className="message user"><strong>You</strong><p>{pending[chat]}</p></article>}<p className="small">Waiting for a reply…</p></>}</div>:<div className="new-intro"><div className="intro-mark"><Icon name="logo"/></div><h2>What should we work on in <span>{projectName}</span>?</h2></div>}
      <div className="compose-wrap"><div className="chat-context"><Button glyph="laptop" action={()=>setExtra(chatExtra==='execution'?'':'execution')}>This computer</Button><Button glyph="folder" action={()=>setShowRail(!showRail)}>{projectName}</Button>{plan&&<Button glyph="check" action={()=>setPlan(false)}>Plan mode</Button>}</div>
      {chatExtra&&<div className="inline-form composer-extra">
        {chatExtra==='execution'&&<p className="small">{draft.startsWith('/files')?'Describe a task and relative paths. Only your prompt goes to the model. Review returned actions in Files.':draft.startsWith('/agent')?'Describe a goal. The model proposes steps. Review the workflow before running it.':draft.startsWith('/team')?'Describe the task after /team. Only this request and its team replies go to the selected model.':'Use /steps followed by one model instruction per line. Press Ctrl+Enter to review up to 12 steps in Activity.'}</p>}
        {chatExtra==='permissions'&&!nvidiaModel&&<>
          <strong>{label(model.provider)} · {model.id}</strong>
          <p className="small">{model.provider==='custom'?model.endpoint:data.providers.find(p=>p.id===model.provider)?.destination}</p>
          {!modelAllowed?<Button action={()=>navigate('security')}>Manage workspace access</Button>:
            model.provider!=='ollama'&&<label><input type="checkbox" checked={permission===modelRoute} onChange={e=>setPermission(e.target.checked?modelRoute:'')}/> Allow this model to receive messages, included file text and eligible context from this chat</label>}
        </>}
        {chatExtra==='add'&&<div className="row"><Button glyph="paperclip" action={()=>fileInput.current?.click()}>Review files...</Button><Button disabled={!draft.trim()} action={()=>void suggestMode()}>Choose mode from draft</Button>
          <label>Public page <input type="url" maxLength={1024} placeholder="https://example.org/" value={pageUrl} disabled={readingPage} onChange={e=>setPageUrl(e.target.value)}/></label>
          <button type="button" className="btn" disabled={!pageUrl.trim()||readingPage} onClick={()=>void reviewPage()}>{readingPage?'Reading…':'Review web page'}</button><Button glyph="check" action={()=>{setPlan(!plan);setExtra('');}}>{plan?'Turn off Plan mode':'Turn on Plan mode'}</Button><Button action={()=>{setDrafts(values=>({...values,[channel]:/^\/steps(?:\s|$)/.test(draft)?draft:'/steps\n'+draft}));setExtra('execution');prompt.current?.focus();}}>Create workflow</Button><Button action={()=>{setDrafts(values=>({...values,[channel]:'/agent '+draft.replace(/^\/(steps|team|agent)\s*/, '')}));setPlan(false);setExtra('execution');prompt.current?.focus();}}>Plan with agent</Button><Button action={()=>{setDrafts(values=>({...values,[channel]:'/files '+draft.replace(/^\/(files|steps|team|agent)\s*/, '')}));setPlan(false);setExtra('execution');prompt.current?.focus();}}>Plan file actions</Button><Button action={()=>{setDrafts(values=>({...values,[channel]:'/team '+draft.replace(/^\/(steps|team)\s*/, '')}));setPlan(false);setExtra('execution');prompt.current?.focus();}}>Team review</Button><Button glyph="search" action={()=>searchControl.current?.open('references')}>Add Wayfinder reference</Button></div>}
        {chatExtra==='dictate'&&<p className="small">Use Windows voice typing in the message field with Win+H.</p>}
      </div>}
      <form className="composer" onSubmit={send}><input hidden type="file" accept=".txt,.md,.markdown,.pdf,.docx,.pptx,.xlsx,.csv,.tsv,.html,.htm" multiple ref={fileInput} onChange={e=>{
        const files=Array.from(e.currentTarget.files||[]);
        e.currentTarget.value='';
        if(files.length)void reviewFiles(files).catch(fail);
      }}/>
      <div className="attachments">{(references[channel]||[]).map(name=><button className="badge" key={'reference-'+name} type="button" onClick={()=>setReferences(items=>({...items,[channel]:(items[channel]||[]).filter(item=>item!==name)}))} title="Remove staged reference"><Icon name="link" size="sm"/>{name} ×</button>)}</div>
      <textarea ref={prompt} aria-label="Message" placeholder="Ask Wayfinder to work on this project…" rows={3} value={draft} onChange={e=>setDrafts(values=>({...values,[channel]:e.target.value}))} onKeyDown={e=>{if(e.key==='Enter'&&!e.shiftKey&&(!/^\/steps(?:\s|$)/.test(draft)||e.ctrlKey||e.metaKey)&&!e.nativeEvent.isComposing){e.preventDefault();e.currentTarget.form?.requestSubmit();}}}/>
      <div className="compose-controls"><div className="row"><Square label="Add to chat" glyph="plus" action={()=>setExtra(chatExtra==='add'?'':'add')}/>{nvidiaModel?(!nvidiaAllowed&&<Button ghost glyph="shield" action={openNvidiaSettings}>Set up NVIDIA</Button>):<Button ghost glyph="shield" action={()=>setExtra(chatExtra==='permissions'?'':'permissions')}>{model.provider==='ollama'?'Local model':permission===modelRoute?'Provider allowed':'Review permissions'}<Icon name="down" size="sm"/></Button>}</div><div className="row"><Button ghost glyph="chip" action={()=>setPicker(true)}>{modelLabel(model)}<Icon name="down" size="sm"/></Button><Square label="Dictate message" glyph="mic" action={()=>{setExtra(chatExtra==='dictate'?'':'dictate');prompt.current?.focus();}}/>{pending[chat]?<Square label="Stop response" glyph="close" action={()=>void invoke('stop',{workspace:active,id:chat}).catch(fail)}/>:<button className="icon-btn primary send" type="submit" aria-label="Send message" disabled={!draft.trim()}><Icon name="send"/></button>}</div></div></form>
      <p className="composer-footer"><Icon name="lock" size="sm"/>{model.provider==='ollama'?'Local model':model.provider?'Send to '+label(model.provider):'Select a model'}{(references[channel]||[]).length?' · Reference labels stay local':''}</p></div></div>
      {details&&<aside className="chat-details"><h3>Chat details</h3><dl className="details-list"><dt>Workspace</dt><dd>{workspace?.name}</dd><dt>Project</dt><dd>{projectName}</dd><dt>Environment</dt><dd>This computer</dd><dt>Model</dt><dd>{modelLabel(model)}</dd><dt>Provider</dt><dd>{label(model.provider)}</dd></dl>{chat&&data.tasks.filter(task=>task.conversation===chat).length>0&&<ul className="items">{data.tasks.filter(task=>task.conversation===chat).map(task=>taskItem(task,taskTab(task.state)))}</ul>}</aside>}</div>}</section></div>;
  }

  function renderConnections() {
    return <><section className="settings-section"><h2>Verified connections</h2>{!data.connections.length?<p className="card-empty">No verified connections in {workspace?.name||'this workspace'}.</p>:data.connections.map(c=><div className="setting" key={c.account}><div><strong>{c.service} · {c.account}</strong><p>{workspace?.name} · {date(c.verified)}</p></div></div>)}</section>
    <section className="settings-section"><h2>Google Workspace</h2><Button action={()=>void configure('google_status')} disabled={providerBusy}>Check Google setup</Button><div className="inline-form"><label>Service<select disabled={providerBusy} value={googleService} onChange={e=>{setGoogleService(e.target.value);setProviderStatus('')}}>
      <option value="gmail">Gmail · send mail</option><option value="docs">Google Docs · app-authorized files</option><option value="calendar">Google Calendar · view and edit events</option>
    </select></label><label>Google account email<input type="email" value={account} onChange={e=>setAccount(e.target.value)} /></label><div className="row"><Button primary disabled={!active||!account.trim()||providerBusy} action={()=>void configure(googleService+'_connect')}>Connect account</Button><Button disabled={!active||!account.trim()||providerBusy} action={()=>void configure(googleService+'_check')}>Check connection</Button></div>{providerStatus&&<p role="status">{providerStatus}</p>}</div></section></>;
  }

  function renderSettings() {
    const editedCategories=[
      (appearance.mode!=='system'||appearance.light!=='base-light'||appearance.dark!=='base-dark')&&'general',
      (!layout.sidebar||layout.inspector!==defaultLayout.inspector||layout.quickChat!==defaultLayout.quickChat)&&'layout',
      Object.keys(shortcuts.overrides).length>0&&'shortcuts',data.preferences.defaultModel&&'models',
    ].filter((value):value is string=>typeof value==='string');
    return <SettingsFrame category={settings} choose={chooseSettings} navigate={navigate} editedCategories={editedCategories}>
    {settings==='general'?<><ThemeCatalog themes={themes} appearance={appearance} preview={themePreview} busy={appearanceBusy} select={setThemePreview} chooseMode={setThemeMode} apply={applyThemePreview} cancel={()=>setThemePreview(null)}/><section className="settings-section"><h2>Home</h2><Button glyph="sliders" action={()=>navigate('customize')}>Customize Home</Button></section><section className="settings-section"><h2>Workspace setup</h2><div className="row"><Button action={()=>navigate('connections')}>Connections</Button><Button action={()=>navigate('browser')}>Browser sessions</Button><Button action={()=>navigate('data')}>Data</Button></div></section></>:
      settings==='layout'?<LayoutSettings value={layout} busy={layoutBusy} save={value=>void saveLayout(value)}/>:
      settings==='shortcuts'?<ShortcutEditor state={shortcuts} apply={editShortcut}/>:
      settings==='models'?<section className="settings-section"><h2 id="setting-model" tabIndex={-1}>Default model</h2><p className="small">Used for new chats. The chat can choose a different model.</p><Picker providers={data.providers} preferences={data.preferences} selected={data.preferences.defaultModel||blankModel} choose={value=>void choose(value,'settings')} pref={pref} setup={value=>{setSetupModel(value);setSettings('providers');}}/></section>:
      settings==='providers'?<><section className="settings-section" aria-labelledby="setting-nvidia">
        <h2 id="setting-nvidia" tabIndex={-1}>NVIDIA permission</h2>
        <p className="small">Allow NVIDIA at integrate.api.nvidia.com to receive chat messages and relevant Iron Web notes from {workspace?.name||'the active workspace'}. This applies to NVIDIA models in this workspace.</p>
        <div className="row">
          <Button primary={!nvidiaAllowed} disabled={!active||scopePolicyBusy} action={()=>void setWorkspacePolicy('nvidiaAllowed',!nvidiaAllowed)}>{nvidiaAllowed?'Revoke NVIDIA access':'Allow NVIDIA for this workspace'}</Button>
          {approvalReturn?.workspace===active&&<Button action={returnFromApproval}>Back to chat</Button>}
          <span className="small" role="status">{active?(nvidiaAllowed?'NVIDIA is allowed':'NVIDIA is blocked'):'Choose a workspace'}</span>
        </div>
      </section><section className="settings-section"><h2 id="setting-provider" tabIndex={-1}>Provider setup</h2><div className="inline-form"><label>Provider<select value={setupModel.provider} onChange={e=>{setSetupModel({provider:e.target.value,id:''});setProviderStatus('');setKey('');}}>{data.providers.map(p=><option key={p.id} value={p.id}>{p.name}</option>)}</select></label><p className="small">{data.providers.find(p=>p.id===setupModel.provider)?.destination}</p>{setupModel.provider==='custom'&&<label>HTTPS endpoint<input value={setupModel.endpoint||''} onChange={e=>setSetupModel({...setupModel,endpoint:e.target.value})}/></label>}{setupModel.provider!=='ollama'&&<label>API key<input autoComplete="off" type="password" value={key} onChange={e=>setKey(e.target.value)}/></label>}<div className="row"><Button disabled={!active||providerBusy} action={()=>void configure('status')}>Check setup</Button>{setupModel.provider!=='ollama'&&<><Button primary disabled={!active||!key.trim()||providerBusy} action={()=>void configure('save_key')}>Save API key</Button><Button disabled={!active||providerBusy} action={()=>void configure('remove_key')}>Remove API key</Button></>}</div>{providerStatus&&<p role="status">{providerStatus}</p>}</div></section></>:
      <section className="settings-section"><h2 id="setting-archived" tabIndex={-1}>Archived chats</h2>{data.chats.filter(c=>c.archived).map(c=><div className="setting" key={c.id}><span>{c.title}</span><Button action={()=>void action('update_chat',{workspace:active,id:c.id,key:'archived',value:false})}>Restore</Button></div>)}{!data.chats.some(c=>c.archived)&&<p className="card-empty">No archived chats here.</p>}</section>}</SettingsFrame>;
  }

  function renderOther() {
    const home=homeCards;
    return <div className="page settings-wrap"><div className="page-heading"><h1>{names[route]}</h1>{route==='workspaces'&&<Button primary glyph="plus" action={()=>navigate('new-workspace')}>New workspace</Button>}{route==='customize'&&<Button glyph="arrow" action={()=>navigate('home')}>Back to Home</Button>}</div>
    {route==='new-workspace'?<form className="settings-section inline-form" onSubmit={async e=>{e.preventDefault();try{const id=await invoke<string>('create_workspace',{name:form});await refresh();navigate('workspaces');setTarget(id);}catch(reason){fail(reason);}}}><label>Workspace name<input required maxLength={48} value={form} onChange={e=>setForm(e.target.value)} autoFocus/></label><div className="row"><Button primary type="submit">Create workspace</Button><Button action={()=>navigate('workspaces')}>Cancel</Button></div></form>:
      route==='files'?<FilesPanel defaultModel={model.provider==='ollama'?model.id:''} key={active} workspace={active||''} initial={proposal?.workspace===active?proposal?.steps:undefined} chat={()=>navigate('chats')}/>:
      route==='browser'?<section className="settings-section">
        <h2>Browse public pages</h2>
        <p>Read page text and collect up to seven additional pages with approval. Scripts, sign-ins and form submissions are disabled.</p>
        <div className="row"><label>HTTPS address<input type="url" maxLength={1024} value={pageUrl} disabled={readingPage} onChange={e=>setPageUrl(e.target.value)}/></label>
        <Button disabled={!active||!pageUrl.trim()||readingPage} action={()=>void reviewPage()}>{readingPage?'Reading…':'Read page'}</Button></div>
        <BrowserPanel key={active} workspace={active||''} address={pageUrl}/>
        <h2>Reading room test</h2>
        <p>Practice a reservation in a separate window using a local test account. No credentials, external website or real booking are involved.</p>
        <p className="small">{workspace?.name||'Choose a workspace'} · Practice session only.</p>
        <div className="row"><Button primary disabled={!active} action={()=>void invoke('open_trial',{workspace:active}).catch(fail)}>Open test session</Button>
        <Button action={()=>openActivity('history')}>Open Activity</Button></div>
      </section>:
      route==='connections'?renderConnections():route==='customize'?<section className="settings-section">{home.map((card,index)=><div className="choice-row" key={card.id}><label><input type="checkbox" checked={card.visible} onChange={e=>pref('home',home.map(item=>item.id===card.id?{...item,visible:e.target.checked}:item))}/>{cards[card.id]?.[0]}</label><div className="row">{[-1,1].map(delta=><Button key={delta} glyph={delta<0?'up':'down'} disabled={index+delta<0||index+delta>=home.length} action={()=>{const reordered=[...home];[reordered[index],reordered[index+delta]]=[reordered[index+delta],reordered[index]];pref('home',reordered);}}>{delta<0?'Move up':'Move down'}</Button>)}</div></div>)}<Button action={()=>pref('home',defaultCards)}>Reset layout</Button></section>:
      route==='profile'?<form className="settings-section inline-form" onSubmit={e=>{e.preventDefault();pref('profile',form.trim());navigate('home');}}><label>Display name<input value={form} onChange={e=>setForm(e.target.value)} maxLength={48}/></label><Button primary type="submit">Save profile</Button></form>:
      route==='automations'?<section className="settings-section">
        <WindowsTimer/>
        <h2>Scheduled workflows</h2>
        <p>Approve a local Ollama workflow or set a reminder in Activity. Keep Wayfinder in the Windows notification area to run tasks while the window is hidden.</p>
        <div className="row"><Button primary action={()=>void invoke('background').catch(fail)}>Run in background</Button><Button action={()=>openActivity('needs_attention')}>Review workflows</Button><Button action={()=>navigate('security')}>Permissions</Button></div>
        <p className="small">Click the tray icon and choose Open Wayfinder to return. Closing the app stops the scheduler until the next launch.</p>
        {data.tasks.filter(t=>t.state==='scheduled').map(t=><div className="setting" key={t.id}><div><strong>{t.title}</strong><p>{t.due?new Date(t.due).toLocaleString():t.stage}</p></div><Button action={()=>openActivity('scheduled',t.id)}>Manage</Button></div>)}
        {!data.tasks.some(t=>t.state==='scheduled')&&<p>No scheduled workflows in this workspace.</p>}
      </section>:
      ['agents','skills','tools'].includes(route)?<section className="settings-section">{library.length?library.map((item,index)=><div className="setting" key={item.id||index}><div><strong>{item.name||item.title||'Resource'}</strong><p>{item.description}</p></div></div>):<p className="card-empty">{'No resources found on this device.'}</p>}</section>:
      route==='data'?<><Recovery/><section className="settings-section"><h2>Iron Web memory</h2><div className="setting"><div><strong>{workspace?.name||'Choose a workspace'}</strong><p>Save useful facts from chat and retrieve matching notes in this workspace.</p></div>
        <label className="row"><input type="checkbox" checked={automaticMemory} disabled={!active||scopePolicyBusy} onChange={event=>void setWorkspacePolicy('automaticMemory',event.target.checked)}/> Use Iron Web memory</label></div></section>
        <section className="settings-section"><p className="card-empty">Workspace records are stored in the live Wayfinder data directory.</p><Button action={()=>navigate('activity')}>Open Activity</Button></section></>:
      <section className="settings-section">
        {route==='security'&&<>
          <h2>Task approval</h2>
          <label className="row"><input type="checkbox" checked={!!data.preferences.reviewPlans} disabled={!active||scopePolicyBusy} onChange={event=>void setWorkspacePolicy('reviewPlans',event.target.checked)}/> Review chat instructions before sending to a model</label>
          <p>Review each request in Activity for {workspace?.name||'the selected workspace'}. Multi-step workflows always require review.</p>
          <label className="row"><input type="checkbox" checked={!!data.preferences.publicPages} disabled={!active||scopePolicyBusy} onChange={event=>void setWorkspacePolicy('publicPages',event.target.checked)}/> Allow public page reads after reviewing the requested URLs</label>
          <label className="row"><input type="checkbox" checked={!!data.preferences.localSchedules} disabled={!active||scopePolicyBusy} onChange={event=>void setWorkspacePolicy('localSchedules',event.target.checked)}/> Allow individually approved Ollama schedules</label>
          <p>Turning off scheduled runs converts pending approvals to review reminders.</p>
          <h2>Hosted model access</h2>
          <p>Choose which services can receive chat content in {workspace?.name||'this workspace'}. Each chat or workflow still needs approval. Revoking access blocks future requests.</p>
          {data.providers.filter(p=>!['ollama','nvidia','llama'].includes(p.id)).map(provider=>
            <label key={provider.id} className="row">
              <input type="checkbox" disabled={!active||scopePolicyBusy} checked={hostedProviders.includes(provider.id)}
                onChange={async event=>{
                  const next=event.target.checked?[...hostedProviders,provider.id]:hostedProviders.filter(id=>id!==provider.id);
                  setScopePolicyBusy(true);
                  setPermission('');
                  try{await scopedPref('hostedProviders',next);}finally{setScopePolicyBusy(false);}
                }}/>
              {provider.name} · {provider.destination}
            </label>)}
        </>}
        <p className="card-empty">{route==='security'?'Manage NVIDIA access in Settings → Providers. Other hosted models use chat permissions.':'Workspace records are stored in the live Wayfinder data directory.'}</p><Button action={()=>navigate(route==='security'?'connections':'activity')}>{route==='security'?'Open Connections':'Open Activity'}</Button></section>}</div>;
  }

  return <div className={`app ${!layout.sidebar?'collapsed':''}`}><aside className="sidebar" aria-label="Wayfinder navigation"><nav className="nav" aria-label="Main navigation">{routes.map(([id,title,glyph])=>nav(id,title,glyph))}<div className="nav-rule"><button className="nav-button" title="Agents, Skills & Tools" aria-label="Resources — Agents, Skills & Tools" aria-expanded={group} onClick={()=>setGroup(!group)}><Icon name="box"/><span className="nav-label">Resources</span><span className="end"><Icon name={group?'down':'right'} size="sm"/></span></button>{group&&<div className="nav sub-nav">{resources.map(([id,title,glyph])=>nav(id,title,glyph))}</div>}</div></nav><nav className="nav nav-end" aria-label="App controls"><div className="nav-rule">{nav("connections","Connections","link")}{nav("data","Data","layers")}{nav('security','Security','shield')}{nav('settings','Settings','sliders')}</div></nav></aside>
    <header className="topbar"><div className="top-left"><button className="brand" onClick={()=>navigate('home')} aria-label="Home"><Icon name="logo" size="brand-mark"/><span className="brand-name">Wayfinder</span></button><Square label="Toggle main sidebar" glyph="sidebar" action={()=>void saveLayout({...layout,sidebar:!layout.sidebar})}/><Button glyph="layers" action={()=>navigate('workspaces')}><strong className="truncate">{workspace?.name||'Workspaces'}</strong><Icon name="down" size="sm"/></Button><button className="btn workspace-new" aria-label="New workspace" title="New workspace" onClick={()=>navigate('new-workspace')}><Icon name="plus" size="sm"/><span className="ws-long">New workspace</span></button><WorkspaceSearch binding={searchBinding} control={searchControl} workspace={active} records={searchRecords} shortcuts={data.preferences.searchShortcuts||[]} saveShortcuts={value=>scopedPref('searchShortcuts',value)} attach={addReference}/></div><div className="top-right"><button className="btn quick-chat-button" type="button" aria-label="Quick Chat" title={quickChatBinding?`Quick Chat (${keyLabel(quickChatBinding)})`:'Quick Chat'} aria-keyshortcuts={ariaKeys(quickChatBinding)} aria-pressed={widget} onClick={toggleWidget}><Icon name="chat" size="sm"/><span>Quick Chat</span></button><div className="theme-switch" aria-label="Appearance"><Square label="Light theme" glyph="sun" pressed={theme==='light'} action={()=>setThemeMode('light')}/><Square label="Dark theme" glyph="moon" pressed={theme==='dark'} action={()=>setThemeMode('dark')}/></div><button className="avatar" aria-label="Profile" onClick={()=>{navigate('profile');setForm(data.preferences.profile||'');}}>{(data.preferences.profile||'WF').slice(0,2).toUpperCase()}</button></div></header>
    {review&&review.channel===channel&&<dialog ref={reviewDialog} aria-labelledby="copy-heading" onCancel={e=>{if(savingCopy)e.preventDefault();}} onClose={()=>{readVersion.current++;setReview(null)}}>
      <header className="dialog-head"><div><h2 id="copy-heading">Review Markdown copy</h2>
      <p>{workspace?.name} · {review.source?'Original files stay unchanged. Check for private information before adding text to chat.':'Check facts and citations before using this reply.'}</p></div></header>
      <div className="dialog-body copy-review">
        <p className="small">{review.fingerprint?'Save creates one new document in this workspace. Decline discards the pending text. Closing leaves the review pending.':'Review later stores this text locally in Activity under Needs Attention.'}</p>
        {review.source&&<div role="status" className="batch-result">
          <strong>{review.source.sources.length} of {review.source.sources.length+review.source.skipped.length} sources ready</strong>
          {!review.edited&&review.source.sources.length<8&&!!review.source.sources.at(-1)?.links?.length&&<details>
            <summary>Select links for the next collection run</summary>
            {review.source.sources.at(-1)?.links?.map(url=><label key={url} className="row" style={{overflowWrap:'anywhere'}}>
              <input type="checkbox" checked={chosenLinks.includes(url)} disabled={readingPage||savingCopy||(!chosenLinks.includes(url)&&chosenLinks.length+(review.source?review.source.sources.length:0)>=8)}
                onChange={ev=>setChosenLinks(ev.target.checked?[...chosenLinks,url]:chosenLinks.filter(link=>link!==url))}/>{url}
            </label>)}
            <button type="button" className="btn" disabled={!chosenLinks.length||readingPage||savingCopy} onClick={()=>{if(review.source)void reviewPage(chosenLinks,review.source)}}>{readingPage?'Reading pages…':'Read selected pages ('+chosenLinks.length+')'}</button>
          </details>}
          {review.source.sources.some(source=>/\.(pdf|docx|xlsx|pptx)$/i.test(source.name))&&
            <p>Text preview only. Images, scans, formatting and calculations are omitted. Spreadsheet values are raw. Slide and worksheet numbers identify file parts and may differ from display order. Hidden text may be included.</p>}
          {review.source.skipped.length>0&&<><p>Skipped files are excluded from results. Their names and reasons appear in the draft.</p>
            <ul>{review.source.skipped.map(file=><li key={file.position}>{skippedLine(file)}</li>)}</ul></>}
        </div>}
        <label>Document name<input maxLength={120} value={review.title} readOnly={!!review.fingerprint} disabled={readingPage||savingCopy} onChange={e=>setReview({...review,title:e.target.value})}/></label>
        {review.source&&!review.edited&&<div className="row source-actions">
          <label>Find evidence in selected sources<input maxLength={120} value={phrase} placeholder="Exact phrase" disabled={readingPage||savingCopy} onChange={e=>setPhrase(e.target.value)}/></label>
          <button className="btn" disabled={readingPage||savingCopy} onClick={()=>{
            if(review.source)setReview({...review,text:sourcePacket(review.source,phrase)});
          }}>{phrase.trim()?'Extract matches':'Show all text'}</button>
          {review.source.sources.length>1&&<button className="btn" disabled={readingPage||savingCopy} onClick={()=>{
            if(review.source)setReview({...review,text:duplicateReport(review.source)});
          }}>Find duplicates</button>}
        </div>}
        <label>Contents<textarea rows={12} value={review.text} readOnly={!!review.fingerprint} disabled={readingPage||savingCopy} onChange={e=>setReview({...review,text:e.target.value,edited:true})}/></label>
        {review.source&&<p className="small">Adding to the draft sends nothing. When you send, the selected model receives the text and it becomes part of chat history. Workspace memory settings apply.</p>}
        {copyTooLarge&&<p role="alert">Shorten this copy to 1 MiB or less.</p>}
        {copyError&&<p role="alert">{copyError}</p>}
      </div>
      <footer className="dialog-foot"><button className="btn" disabled={savingCopy} onClick={()=>reviewDialog.current?.close()}>Cancel</button>
        {review.source&&<button className="btn" disabled={readingPage||savingCopy||!review.text.trim()||!!pending[chat]} onClick={()=>{
          const combined=[draft.trim(),review.text].filter(Boolean).join('\n\n');
          if(new TextEncoder().encode(combined).length>23900){setCopyError('Shorten the combined draft to 23,900 UTF-8 bytes or save it to Library.');return;}
          setDrafts(old=>({...old,[channel]:combined}));setReview(null);requestAnimationFrame(()=>prompt.current?.focus());
        }}>Add to draft</button>}
        {review.source&&<button type="button" className="btn" disabled={readingPage||savingCopy||!review.text.trim()||copyTooLarge} onClick={async()=>{
          setSavingCopy(true);
          try{if(await invoke<boolean>('export_report',{text:review.text}))reviewDialog.current?.close();}
          catch(reason){setCopyError(String(reason));}finally{setSavingCopy(false);}
        }}>Export report</button>}
        {review.fingerprint?<button className="btn" disabled={readingPage||savingCopy} onClick={()=>void saveReviewedCopy('decline')}>Decline</button>:
          <button className="btn" disabled={readingPage||savingCopy||!review.title.trim()||!review.text.trim()||copyTooLarge} onClick={()=>void saveReviewedCopy('later')}>Review later</button>}
        <button className="btn primary" disabled={readingPage||savingCopy||!review.title.trim()||!review.text.trim()||copyTooLarge} onClick={()=>void saveReviewedCopy()}>{savingCopy?'Saving...':'Save to Library'}</button>
      </footer>
    </dialog>}
    <main className="surface" aria-label={names[route]}>{!loaded?<div className="page"><h1>Wayfinder</h1><p className="card-empty" role="status">{error||'Opening workspace data…'}</p>{error&&<Button action={()=>void refresh().catch(fail)}>Retry</Button>}</div>:
      route==='home'?renderHome():route==='chats'?(widget?<div className="page"><h1>Chats</h1><p className="card-empty">This conversation is open in Quick Chat.</p><Button action={handoffChat}>Open in Chats</Button></div>:renderChats()):
      route==='activity'?renderActivity():route==='settings'?renderSettings():['library','workspaces'].includes(route)?null:renderOther()}
      {loaded&&<div hidden={route!=='library'}><LibraryPage active={active} workspaces={data.workspaces} requested={documentRequest} visible={route==='library'} changed={refresh}/></div>}
      {loaded&&<div hidden={route!=='workspaces'}><WorkspacesPage active={active} workspaces={data.workspaces} requested={target} visible={route==='workspaces'} activate={switchWorkspace} create={()=>navigate('new-workspace')} changed={refresh} openDocument={openDocument} openTask={(w,id)=>void openWorkspaceTask(w,id)} openConversation={(w,id)=>void openWorkspaceChat(w,id)}/></div>}</main>
    {loaded&&widget&&<section className={'quick-chat-widget'+(widgetWide?' wide':'')} aria-label="Quick Chat Widget">
      <header className="quick-chat-header"><Icon name="logo"/><div className="truncate"><h2>Quick Chat</h2><span className="small">{workspace?.name||'Choose workspace'}</span></div>
        <Button glyph="panel" action={()=>void saveLayout({...layout,quickChat:widgetWide?'compact':'expanded'})}>{widgetWide?'Compact':'Expand'}</Button><Button glyph="arrow" action={handoffChat}>Open in Chats</Button>
        <button type="button" className="icon-btn ghost" aria-label="Close Quick Chat" title="Close Quick Chat" ref={widgetHeader} onClick={toggleWidget}><Icon name="close" size="sm"/></button>
      </header>{renderChats(true)}
    </section>}
    {loaded&&error&&<div className="toast" role="alert"><span>{error}</span><button onClick={()=>setError('')} aria-label="Dismiss message">×</button></div>}</div>;
}

function Picker({providers,preferences,selected,choose,pref,setup}:{providers:Provider[];preferences:Preferences;selected:Model;choose:(model:Model)=>void;pref:<K extends keyof Preferences>(name:K,value:Preferences[K])=>void;setup:(model:Model)=>void}) {
  const [query,setQuery]=useState(''),[custom,setCustom]=useState<Model>(blankModel),[manage,setManage]=useState(false);
  const favorites=preferences.favorites||[],recent=preferences.recent||[],hidden=preferences.hidden||[];
  const providerName=(id:string)=>providers.find(p=>p.id===id)?.name||id;
  const matching=(item:Model)=>`${item.id} ${providerName(item.provider)}`.toLowerCase().includes(query.trim().toLowerCase())&&(manage||!hidden.some(m=>same(m,item)));
  const seen=new Set<string>();
  const list=[['Favorites',favorites],['Recent',recent],[providerName(initialModel.provider),[initialModel]]] as const;
  return <div className="model-inline"><div className="page-tabs"><label className="dialog-search"><Icon name="search" size="sm"/><span className="sr-only">Search models</span><input aria-label="Search models" type="search" value={query} placeholder="Search models" onChange={e=>setQuery(e.target.value)} autoFocus/></label><Button glyph="sliders" action={()=>setManage(!manage)}>{manage?'Back to models':'Manage models'}</Button></div>
    {list.map(([group,items])=>{const rows=items.filter(m=>matching(m)&&!seen.has(modelKey(m)));rows.forEach(m=>seen.add(modelKey(m)));return rows.length>0&&<section key={group}><div className="model-section">{group}</div>{rows.map(item=><div className="picker-row" key={modelKey(item)}><button className={`model-row ${same(item,selected)?'hot':''}`} aria-pressed={same(item,selected)} onClick={()=>choose(item)}><span className="item-token">{same(item,selected)&&<Icon name="check" size="sm"/>}</span><strong className="model-name truncate">{item.id}</strong><span className="small model-provider">{providerName(item.provider)}</span></button>{manage?<Square glyph="sliders" label={hidden.some(m=>same(m,item))?'Show model':'Hide model'} action={()=>pref('hidden',hidden.some(m=>same(m,item))?hidden.filter(m=>!same(m,item)):[...hidden,item])}/>:<Square glyph="star" label={favorites.some(m=>same(m,item))?'Remove favorite':'Favorite model'} pressed={favorites.some(m=>same(m,item))} action={()=>pref('favorites',favorites.some(m=>same(m,item))?favorites.filter(m=>!same(m,item)):[item,...favorites])}/>}</div>)}</section>;})}
    {seen.size===0&&<p className="card-empty">No saved models match this search.</p>}
    <form className="inline-form picker-manual" onSubmit={e=>{e.preventDefault();if(custom.id.trim())choose({...custom,id:custom.id.trim(),endpoint:custom.endpoint?.trim()});}}><h3>Use a provider model</h3><div className="filters"><label>Provider<select value={custom.provider} onChange={e=>setCustom({provider:e.target.value,id:custom.id})}>{providers.map(p=><option value={p.id} key={p.id}>{p.name}</option>)}</select></label><label>Model ID<input required value={custom.id} maxLength={180} onChange={e=>setCustom({...custom,id:e.target.value})}/></label></div>{custom.provider==='custom'&&<label>HTTPS endpoint<input required type="url" value={custom.endpoint||''} onChange={e=>setCustom({...custom,endpoint:e.target.value})}/></label>}<div className="row">{hasVariants(custom)&&<label>Variant<select value={custom.variant||"default"} onChange={e=>setCustom({...custom,variant:e.target.value})}><option value="default">Default</option><option value="no_thinking">No thinking</option><option value="thinking">Thinking</option></select></label>}<Button primary type="submit" disabled={!custom.id.trim()}>Use model</Button><Button glyph="link" action={()=>setup(custom)}>Provider setup</Button></div></form></div>;
}

const root=document.getElementById('root');
if(root)createRoot(root).render(<App/>);
