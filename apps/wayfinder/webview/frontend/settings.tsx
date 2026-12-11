import {useEffect,useState,type ReactNode} from 'react';
import {Icon,type Glyph} from './icons';

export type Layout={sidebar:boolean;inspector:'side'|'below';quickChat:'compact'|'expanded'};
export const defaultLayout:Layout={sidebar:true,inspector:'side',quickChat:'compact'};

const categories:{id:string;label:string;icon:Glyph}[]=[
  {id:'general',label:'General',icon:'sliders'},{id:'layout',label:'Layout',icon:'panel'},
  {id:'shortcuts',label:'Shortcuts',icon:'search'},{id:'models',label:'Models',icon:'chip'},
  {id:'providers',label:'Providers',icon:'link'},{id:'archived',label:'Archived chats',icon:'chat'},
];
const index=[
  {category:'general',anchor:'setting-appearance',title:'Appearance',terms:'Windows system light dark themes colors palette swatches'},
  {category:'layout',anchor:'setting-layout',title:'Layout',terms:'panel sidebar Activity inspector Quick Chat compact expanded reset'},
  {category:'shortcuts',anchor:'setting-keyboard',title:'Keyboard shortcuts',terms:'keys hotkeys rebind keybindings record conflict reset'},
  {category:'models',anchor:'setting-model',title:'Default model',terms:'AI preferred chat model favorites'},
  {category:'providers',anchor:'setting-provider',title:'Provider setup',terms:'API key model account endpoint Ollama NVIDIA'},
  {category:'providers',anchor:'setting-nvidia',title:'NVIDIA permission',terms:'workspace approve access remote models Iron Web memory'},
  {category:'archived',anchor:'setting-archived',title:'Archived chats',terms:'restore conversations history'},
  {route:'customize',title:'Customize Home',terms:'dashboard cards order visible'},
  {route:'workspaces',title:'Workspaces',terms:'active workspace projects switch create'},
  {route:'connections',title:'Connections',terms:'integrations Google Gmail account verification'},
  {route:'browser',title:'Browser Sessions',terms:'browser profiles'},
  {route:'data',title:'Data',terms:'storage local records'},
  {route:'security',title:'Security',terms:'permissions access approvals'},
];

export function SettingsFrame({category,choose,navigate,editedCategories,children}:{category:string;choose:(value:string)=>void;
  navigate:(route:string)=>void;editedCategories:string[];children:ReactNode}) {
  const [query,setQuery]=useState(''),[active,setActive]=useState(0),[pendingFocus,setPendingFocus]=useState('');
  const [editedOnly,setEditedOnly]=useState(false);
  const text=query.trim().toLowerCase();
  const searching=!!text||editedOnly;
  const results=searching?index.filter(item=>(!editedOnly||(item.category&&editedCategories.includes(item.category)))&&
    text.split(/\s+/).every(word=>`${item.title} ${item.terms}`.toLowerCase().includes(word))):[];
  useEffect(()=>{
    if(!pendingFocus)return;
    const control=document.getElementById(pendingFocus);
    if(control){control.focus({preventScroll:true});control.scrollIntoView({block:'nearest'});}
    setPendingFocus('');
  },[category,pendingFocus]);
  function open(result:(typeof index)[number]) {
    setQuery('');setActive(0);setEditedOnly(false);
    if(result.route){navigate(result.route);return;}
    if(result.category&&result.anchor){choose(result.category);setPendingFocus(result.anchor);}
  }
  return <div className="page settings-wrap settings-workspace"><div className="settings-head"><h1>Settings</h1></div>
    <div className="settings-search-wrap"><div className="row settings-search-tools"><label className="dialog-search"><Icon name="search" size="sm"/><span className="sr-only">Search settings</span>
      <input type="search" placeholder="Search settings" value={query}
        onChange={event=>{setQuery(event.target.value);setActive(0);}} onKeyDown={event=>{
          if(!searching)return;
          if(event.key==='Escape'){event.preventDefault();setQuery('');setEditedOnly(false);return;}
          if(event.key==='Enter'&&results[active]){event.preventDefault();open(results[active]);return;}
          if(results.length&&['ArrowDown','ArrowUp'].includes(event.key)){
            event.preventDefault();setActive((active+results.length+(event.key==='ArrowDown'?1:-1))%results.length);
          }
        }}/></label><button className="btn" type="button" aria-pressed={editedOnly} onClick={()=>{setEditedOnly(!editedOnly);setActive(0);}}>Edited</button></div>
      {searching&&<div className="settings-results" aria-label="Matching settings">
        <span className="sr-only" role="status">{results.length} matches{results[active]?`. ${results[active].title} selected.`:''}</span>
        {results.length?results.map((result,position)=><button type="button" key={result.title} className="action-row" data-current={active===position}
          onMouseEnter={()=>setActive(position)} onClick={()=>open(result)}><span><strong>{result.title}</strong><small>{result.route?'Opens its own page':categories.find(item=>item.id===result.category)?.label}</small></span><Icon name="right" size="sm"/></button>):
          <p className="card-empty">{editedOnly?'No edited settings match.':'No settings match that search.'}</p>}
      </div>}
    </div>
    <div className="settings-columns"><nav className="settings-categories" aria-label="Settings categories">
      {categories.map(item=><button key={item.id} className="btn" type="button" aria-current={category===item.id?'page':undefined} onClick={()=>{setQuery('');setEditedOnly(false);choose(item.id);}}><Icon name={item.icon} size="sm"/>{item.label}</button>)}
    </nav><div className="settings-content">{children}</div></div>
  </div>;
}

export function LayoutSettings({value,busy,save}:{value:Layout;busy:boolean;save:(next:Layout)=>void}) {
  const [reset,setReset]=useState(false);
  const changed=(['sidebar','inspector','quickChat'] as const).some(key=>value[key]!==defaultLayout[key]);
  return <section className="settings-section" aria-labelledby="setting-layout">
    <h2 id="setting-layout" tabIndex={-1}>Layout</h2>
    <div className="setting"><div><strong>Main sidebar</strong><p>Show the app navigation labels.</p></div>
      <label className="row"><input type="checkbox" checked={value.sidebar} disabled={busy} onChange={event=>save({...value,sidebar:event.target.checked})}/> Show sidebar</label></div>
    <div className="setting"><div><strong>Activity inspector</strong><p>Compact windows place the inspector below the list.</p></div>
      <select aria-label="Activity inspector" value={value.inspector} disabled={busy} onChange={event=>save({...value,inspector:event.target.value==='below'?'below':'side'})}><option value="side">Beside the list</option><option value="below">Below the list</option></select></div>
    <div className="setting"><div><strong>Quick Chat size</strong><p>Remember the last size when Quick Chat opens.</p></div>
      <select aria-label="Quick Chat size" value={value.quickChat} disabled={busy} onChange={event=>save({...value,quickChat:event.target.value==='expanded'?'expanded':'compact'})}><option value="compact">Compact</option><option value="expanded">Expanded</option></select></div>
    <button className="btn" type="button" disabled={busy||!changed} aria-expanded={reset} onClick={()=>setReset(!reset)}>Reset layout</button>
    {reset&&<div className="layout-reset"><p>Restore sidebar labels, the side inspector, and compact Quick Chat.</p><div className="row">
      <button className="btn" type="button" onClick={()=>setReset(false)}>Cancel</button>
      <button className="btn primary" type="button" onClick={()=>{save(defaultLayout);setReset(false);}}>Restore defaults</button>
    </div></div>}
  </section>;
}
