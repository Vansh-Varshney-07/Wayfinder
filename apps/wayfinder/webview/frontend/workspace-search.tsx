import {useEffect, useImperativeHandle, useRef, useState, type KeyboardEvent, type Ref} from 'react';
import {Icon, type Glyph} from './icons';

export type Shortcut = {key: string; alias: string};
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
  extra?: {label: string; run: () => void};
};
export type SearchControl = {
  open: (mode?: SearchMode) => void;
  close: (restore?: boolean) => boolean;
};

const normalized = (value:string) => value.trim().replace(/\s+/g, ' ').toLocaleLowerCase();

function matchingResults(results:SearchResult[], shortcuts:Shortcut[], query:string, kind:string, state:string, mode:SearchMode) {
  const terms = query.split(' ');
  const aliases = new Map(shortcuts.map(shortcut => [shortcut.key, normalized(shortcut.alias)]));
  return results.flatMap(result => {
    if ((kind && result.kind !== kind) || (state && result.status !== state) || (mode === 'pages' && !['Page','Settings'].includes(result.kind)) || (mode === 'references' && !result.reference)) return [];
    const title = normalized(result.title), searchable = normalized([result.title,result.kind,result.detail].filter(Boolean).join(' '));
    const alias = aliases.get(result.key);
    if (!query) return [{result, rank: aliases.has(result.key) ? 0 : result.kind === 'Page' ? 2 : 1}];
    if (alias === query || title === query) return [{result, rank: alias === query ? 0 : 1}];
    if (alias?.startsWith(query) || title.startsWith(query)) return [{result, rank: 2}];
    return terms.every(term => searchable.includes(term)) ? [{result, rank: 3}] : [];
  }).sort((a,b) => a.rank - b.rank).slice(0,60).map(item => item.result);
}

function highlightedTitle(title:string,query:string) {
  if(!query)return title;
  const match=title.toLocaleLowerCase().indexOf(query);
  if(match<0)return title;
  return <>{title.slice(0,match)}<mark>{title.slice(match,match+query.length)}</mark>{title.slice(match+query.length)}</>;
}

export function WorkspaceSearch({control,workspace,records,shortcuts,saveShortcuts,attach,binding}:{
  control:Ref<SearchControl>;
  workspace:string | null;
  records:SearchResult[];
  shortcuts:Shortcut[];
  saveShortcuts:(value:Shortcut[])=>Promise<boolean>;
  attach:(result:SearchResult)=>void;
  binding:string|null;
}) {
  const [visible,setVisible]=useState(false),[query,setQuery]=useState(''),[kind,setKind]=useState(''),[mode,setMode]=useState<SearchMode>('all');
  const [filters,setFilters]=useState(false),[status,setStatus]=useState('');
  const [selection,setSelection]=useState(''),[actions,setActions]=useState(false),[editing,setEditing]=useState(false);
  const [alias,setAlias]=useState(''),[issue,setIssue]=useState(''),[saving,setSaving]=useState(false);
  const field=useRef<HTMLInputElement>(null), region=useRef<HTMLDivElement>(null), previousFocus=useRef<HTMLElement|null>(null);
  const matches=matchingResults(records,shortcuts,normalized(query),kind,status,mode);
  const selected=matches.find(item=>item.key===selection)||matches[0];
  const kinds=[...new Set(records.filter(item=>mode!=='references'||item.reference).map(item=>item.kind))];
  const optionId=(item:SearchResult)=>'search-result-'+item.key;

  function resetAction(){setActions(false);setEditing(false);setIssue('');}
  function close(restore=false) {
    if(!visible)return false;
    setVisible(false);setQuery('');setSelection('');setKind('');setStatus('');setFilters(false);resetAction();
    if(restore) {
      const target=previousFocus.current;
      if(target?.isConnected && target!==field.current)target.focus();
      else field.current?.blur();
    }
    return true;
  }
  function open(next:SearchMode='all') {
    if(!visible)previousFocus.current=document.activeElement instanceof HTMLElement?document.activeElement:null;
    if(!visible||next!==mode){setKind('');setStatus('');setFilters(false);setSelection('');setQuery('');resetAction();}
    setMode(next);setVisible(true);field.current?.focus();
  }
  useImperativeHandle(control,()=>({open,close}));
  useEffect(()=>{setQuery('');setSelection('');setKind('');setStatus('');setFilters(false);resetAction();setVisible(false);},[workspace]);
  useEffect(()=>{
    if(!visible)return;
    const outside=(event:PointerEvent)=>{if(event.target instanceof Node&&!region.current?.contains(event.target))close();};
    document.addEventListener('pointerdown',outside);
    return()=>document.removeEventListener('pointerdown',outside);
  },[visible]);

  function useResult(result:SearchResult, add=mode==='references') {
    close();
    if(add)attach(result);else result.open();
  }
  function searchKeys(event:KeyboardEvent<HTMLInputElement>) {
    if(event.nativeEvent.isComposing||!['ArrowDown','ArrowUp'].includes(event.key))return;
    event.preventDefault();
    if(!visible){open(mode);return;}
    resetAction();
    const index=selected?matches.indexOf(selected):0;
    const next=matches[Math.min(matches.length-1,Math.max(0,index+(event.key==='ArrowDown'?1:-1)))];
    if(next){setSelection(next.key);document.getElementById(optionId(next))?.scrollIntoView({block:'nearest'});}
  }
  async function updateShortcut(result:SearchResult, remove=false) {
    if(saving)return;
    const value=normalized(alias), next=shortcuts.filter(item=>item.key!==result.key);
    if(!remove&&value&&next.some(item=>normalized(item.alias)===value)){setIssue('That alias is already in use in this workspace.');return;}
    if(!remove&&next.length>=48){setIssue('This workspace has 48 shortcuts. Unpin one to add another.');return;}
    setSaving(true);
    try {
      if(await saveShortcuts(remove?next:[...next,{key:result.key,alias:value}])){
        setEditing(false);setIssue('');
      }
    } finally {setSaving(false);}
  }

  return <div className="workspace-search" ref={region} onKeyDown={event=>{
    if(event.key!=='Escape'||!visible)return;
    event.preventDefault();event.stopPropagation();
    if(editing){setEditing(false);setIssue('');}
    else if(actions){resetAction();field.current?.focus();}
    else close(true);
  }}>
    <form className="btn search-trigger search-box" role="search" onSubmit={event=>{
      event.preventDefault();if(selected)useResult(selected);
    }}>
      <Icon name="search" size="sm"/>
      <input type="search" role="combobox" ref={field} aria-label="Search workspace" placeholder={mode==='references'?'Find a reference':'Search workspace'} autoComplete="off"
        aria-expanded={visible} aria-controls={visible?'workspace-search-results':undefined} aria-activedescendant={visible&&selected?optionId(selected):undefined}
        aria-autocomplete="list" aria-keyshortcuts={binding?.replace(/^Ctrl\+/,'Control+')} value={query} onFocus={()=>{if(!visible)setVisible(true);}} onClick={()=>{if(!visible)open();}}
        onChange={event=>{setQuery(event.target.value);setSelection('');resetAction();setVisible(true);}} onKeyDown={searchKeys}/>
      {binding&&<kbd>{binding.replaceAll('+',' + ')}</kbd>}
    </form>
    {visible&&<section className="workspace-search-panel" aria-label="Workspace results">
      <div className="workspace-search-filters" aria-label="Result types">
        {['',...kinds].map(group=><button type="button" className="btn" aria-pressed={kind===group} key={group}
          onClick={()=>{setKind(group);setStatus('');setSelection('');resetAction();field.current?.focus();}}>{group||'All'}</button>)}
        {mode==='all'&&(!kind||kind==='Task')&&records.some(item=>item.status)&&<button className="btn" type="button" aria-expanded={filters}
          onClick={()=>{setFilters(!filters);if(filters)setStatus('');}}>Filters</button>}
      </div>
      {filters&&(!kind||kind==='Task')&&<div className="workspace-search-filters"><label className="select-wrap"><span className="sr-only">Filter search by task state</span>
        <Icon name="sliders" size="sm"/><select value={status} onChange={event=>{setStatus(event.target.value);setSelection('');resetAction();}}>
          <option value="">Any task state</option>{[...new Set(records.flatMap(item=>item.status?[item.status]:[]))].map(value=><option key={value}>{value}</option>)}
        </select></label></div>}
      <div className="workspace-search-body">
        <div id="workspace-search-results" className="workspace-results" role="listbox" aria-label="Matches">
          {matches.map(item=><button className="workspace-result" type="button" role="option" id={optionId(item)} key={item.key} data-kind={item.kind}
            aria-selected={selected?.key===item.key} onClick={()=>{setSelection(item.key);resetAction();}}
            onDoubleClick={()=>useResult(item)}><span className="tile-icon"><Icon name={item.icon}/></span>
            <span className="truncate"><strong className="item-name truncate">{highlightedTitle(item.title,normalized(query))}</strong><small className="item-sub truncate">{item.kind}{item.detail? ' · '+item.detail:''}</small></span>
            {shortcuts.some(shortcut=>shortcut.key===item.key)&&<Icon name="pin" size="sm"/>}
          </button>)}
          {!matches.length&&<p className="card-empty">No matching results.</p>}
        </div>
        {selected&&<div className="workspace-result-preview">
          <span className="tile-icon"><Icon name={selected.icon}/></span>
          <h2>{selected.title}</h2>
          <p className="small">{selected.kind}{selected.detail?' · '+selected.detail:''}</p>
          <div className="row wrap-actions">
            <button className="btn primary" type="button" onClick={()=>useResult(selected)}>{mode==='references'?'Add to draft':'Open'}</button>
            {mode!=='references'&&(selected.reference||selected.pinnable||selected.extra)&&<button className="btn" type="button" aria-pressed={actions}
              onClick={()=>{if(actions)resetAction();else setActions(true);}}>Actions</button>}
          </div>
          {actions&&<div className="workspace-result-actions">
            {selected.extra&&<button className="btn" type="button" onClick={()=>{close();selected.extra?.run();}}>{selected.extra.label}</button>}
            {selected.reference&&<button className="btn" type="button" onClick={()=>useResult(selected,true)}>Add to chat draft</button>}
            {selected.pinnable&&workspace&&<button className="btn" type="button" onClick={()=>{
              setAlias(shortcuts.find(shortcut=>shortcut.key===selected.key)?.alias||'');setIssue('');setEditing(true);
            }}>{shortcuts.some(shortcut=>shortcut.key===selected.key)?'Edit shortcut':'Save shortcut'}</button>}
            {editing&&<form className="inline-form" onSubmit={event=>{event.preventDefault();void updateShortcut(selected);}}>
              <label>Alias (optional)<input value={alias} maxLength={35} autoFocus onChange={event=>{setAlias(event.target.value);setIssue('');}}/></label>
              {issue&&<p role="alert" className="small">{issue}</p>}
              <div className="row wrap-actions"><button type="submit" className="btn primary" disabled={saving}>Save</button>
              {shortcuts.some(shortcut=>shortcut.key===selected.key)&&<button type="button" className="btn" disabled={saving} onClick={()=>void updateShortcut(selected,true)}>Unpin</button>}</div>
            </form>}
          </div>}
        </div>}
      </div>
      <footer className="workspace-search-footer"><span aria-live="polite">{matches.length} {matches.length===1?'result':'results'}</span><span>↑ ↓ Select · Enter {mode==='references'?'add to draft':'open'}</span></footer>
    </section>}
  </div>;
}
