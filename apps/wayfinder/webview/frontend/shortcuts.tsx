import {useEffect,useRef,useState,type KeyboardEvent as ReactKey} from 'react';
import catalog from '../../keyboard-commands.json';
import {Icon} from './icons';

export const commands=catalog.commands;
export type ShortcutState={revision:number;overrides:Record<string,string|null>};
export type ShortcutEdit={command:string}&(
  {action:'bind';binding:string;replace?:string}|{action:'reset';replace?:string}|{action:'remove'}
);
export const defaultShortcuts:ShortcutState={revision:0,overrides:{}};
export function bindingFor(state:ShortcutState,id:string) {
  return Object.hasOwn(state.overrides,id)?state.overrides[id]:commands.find(command=>command.id===id)?.binding??null;
}
export function keyLabel(binding:string|null) {
  return binding?.replaceAll('+',' + ');
}
export function ariaKeys(binding:string|null) {
  return binding?.replace(/^Ctrl\+/,'Control+');
}
export function pressedBinding(event:KeyboardEvent) {
  if(event.isComposing||event.repeat||event.getModifierState('AltGraph')||
    ['Control','Alt','Shift','Meta','AltGraph','Dead','Process','Unidentified'].includes(event.key)) return null;
  return [event.ctrlKey&&'Ctrl',event.metaKey&&'Win',event.altKey&&'Alt',event.shiftKey&&'Shift',event.key.toUpperCase()].filter(Boolean).join('+');
}
export function bindingProblem(binding:string) {
  if(catalog.reserved.includes(binding))return 'That combination is reserved for text editing, Windows, or the webview.';
  if(!/^Ctrl\+(Alt\+)?(Shift\+)?[A-Z0-9,.]$/.test(binding))return 'Use Ctrl with a letter, number, comma, or period. Shift and Alt are optional.';
  return '';
}

type Command=(typeof commands)[number];
type Mode='bind'|'reset'|'remove';
type Editing={command:Command;mode:Mode;origin:HTMLButtonElement};

function Keycaps({binding}:{binding:string|null}) {
  return binding?<span className="keycaps" aria-label={keyLabel(binding)}>{binding.split('+').map(key=><kbd key={key}>{key}</kbd>)}</span>:<span className="muted">Unassigned</span>;
}

function EditShortcut({editing,state,apply,close}:{editing:Editing;state:ShortcutState;
  apply:(edit:ShortcutEdit,revision:number)=>Promise<void>;close:(saved:boolean)=>void}) {
  const {command,mode}=editing;
  const [candidate,setCandidate]=useState(mode==='reset'?command.binding:'');
  const [recording,record]=useState(mode==='bind');
  const [busy,setBusy]=useState(false),[error,setError]=useState('');
  const dialog=useRef<HTMLDialogElement>(null), recorder=useRef<HTMLButtonElement>(null);
  const collision=commands.find(other=>other.id!==command.id&&bindingFor(state,other.id)===candidate);
  const problem=candidate?bindingProblem(candidate):'';
  useEffect(()=>{dialog.current?.showModal(); if(mode==='bind')recorder.current?.focus();},[mode]);
  function capture(event:ReactKey<HTMLDialogElement>) {
    if(!recording||['Escape','Tab'].includes(event.key)||(!event.ctrlKey&&['Enter',' '].includes(event.key)))return;
    const binding=pressedBinding(event.nativeEvent);
    if(!binding)return;
    event.preventDefault();event.stopPropagation();
    setCandidate(binding);setError('');record(false);
  }
  async function save() {
    const edit:ShortcutEdit=mode==='remove'?{action:'remove',command:command.id}:
      mode==='reset'?{action:'reset',command:command.id,replace:collision?.id}:
      {action:'bind',command:command.id,binding:candidate,replace:collision?.id};
    setBusy(true);setError('');
    try {await apply(edit,state.revision);close(true);}
    catch(reason){setError(String(reason));setBusy(false);}
  }
  return <dialog ref={dialog} className="shortcut-dialog" aria-labelledby="shortcut-title" onKeyDown={capture}
    onCancel={event=>{event.preventDefault();if(!busy)close(false);}}>
    <h2 id="shortcut-title">{mode==='reset'?'Reset':mode==='remove'?'Remove shortcut for':'Edit'} {command.title}</h2>
    <p>{mode==='remove'?'The command will still be available from its button.':recording?'Press the keys together.':mode==='reset'?'Review the default shortcut.':'Review the new shortcut.'}</p>
    {mode==='bind'&&<button className="btn" type="button" ref={recorder} disabled={busy} aria-pressed={recording}
      onClick={()=>{setCandidate('');setError('');record(true);}}>Record shortcut</button>}
    {mode!=='remove'&&<div className="shortcut-candidate" aria-live="polite">{candidate?<Keycaps binding={candidate}/>:<span>Waiting for keys</span>}</div>}
    {problem?<p className="shortcut-warning" role="status">{problem}</p>:collision&&<p className="shortcut-warning" role="status">
      <strong>{collision.title}</strong> uses {keyLabel(candidate)} in Wayfinder. Replacing it leaves that command unassigned. Its button still works.
    </p>}
    {error&&<p role="alert" className="shortcut-warning">{error}</p>}
    <div className="row shortcut-dialog-actions"><button className="btn" disabled={busy} onClick={()=>close(false)} type="button">Cancel</button>
      <button className="btn primary" disabled={busy||(mode!=='remove'&&(!candidate||!!problem))} onClick={()=>void save()} type="button">
        {busy?'Saving…':mode==='remove'?'Remove shortcut':collision?'Save and replace':mode==='reset'?'Reset to default':'Save shortcut'}
      </button></div>
  </dialog>;
}

export function ShortcutEditor({state,apply}:{state:ShortcutState;apply:(edit:ShortcutEdit,revision:number)=>Promise<void>}) {
  const [query,setQuery]=useState(''),[recordSearch,setRecordSearch]=useState(false),[filter,setFilter]=useState('all');
  const [editing,setEditing]=useState<Editing|null>(null),[status,setStatus]=useState('');
  const queryInput=useRef<HTMLInputElement>(null);
  const normalized=(text:string)=>text.trim().toLowerCase().replace(/\s*\+\s*/g,'+');
  const term=normalized(query);
  const shown=commands.filter(command=>{
    const binding=bindingFor(state,command.id), edited=Object.hasOwn(state.overrides,command.id);
    return (filter==='all'||(filter==='edited'&&edited)||(filter==='unassigned'&&!binding))&&
      normalized(`${command.title} ${command.description} ${binding??''}`).includes(term);
  });
  function close(saved:boolean) {
    if(!editing)return;
    const {origin,command}=editing;
    setEditing(null);
    if(saved)setStatus(`${command.title} shortcut updated.`);
    requestAnimationFrame(()=>{
      const next=origin.isConnected?origin:document.getElementById(`edit-shortcut-${command.id}`);
      (next||queryInput.current)?.focus();
    });
  }
  return <section className="settings-section shortcut-editor" aria-labelledby="setting-keyboard">
    <h2 id="setting-keyboard" tabIndex={-1}>Keyboard shortcuts</h2>
    <p>In Wayfinder while its window is focused. Changes apply to every workspace.</p>
    <div className="shortcut-tools row">
      <label className="dialog-search"><Icon name="search" size="sm"/><span className="sr-only">Find shortcuts</span><input ref={queryInput} type="search" value={query} onChange={event=>setQuery(event.target.value)} placeholder="Find a command or key"/></label>
      <button className="btn" type="button" aria-pressed={recordSearch} onBlur={()=>setRecordSearch(false)} onClick={()=>setRecordSearch(!recordSearch)} onKeyDown={event=>{
        if(!recordSearch)return;
        if(event.key==='Escape'){event.preventDefault();setRecordSearch(false);return;}
        if(['Tab','Enter',' '].includes(event.key))return;
        const binding=pressedBinding(event.nativeEvent);
        if(!binding)return;
        event.preventDefault();event.stopPropagation();setQuery(binding);setFilter('all');setRecordSearch(false);queryInput.current?.focus();
      }}>{recordSearch?'Press a shortcut…':'Record keys'}</button>
      <select aria-label="Filter shortcuts" value={filter} onChange={event=>setFilter(event.target.value)}><option value="all">All shortcuts</option><option value="edited">Edited</option><option value="unassigned">Unassigned</option></select>
    </div>
    <div className="shortcut-table-wrap"><table className="shortcut-table"><thead><tr><th>Command</th><th>Keys</th><th>Source</th><th>Actions</th></tr></thead><tbody>
      {shown.map(command=>{
        const binding=bindingFor(state,command.id), edited=Object.hasOwn(state.overrides,command.id);
        return <tr key={command.id}><th scope="row">{command.title}<small>{command.description}</small></th><td><Keycaps binding={binding}/></td>
          <td>{edited?'Custom':'Default'}</td><td><div className="row shortcut-actions">
            <button className="btn" id={`edit-shortcut-${command.id}`} aria-label={`Edit shortcut for ${command.title}`} onClick={event=>setEditing({command,mode:'bind',origin:event.currentTarget})}>Edit</button>
            {edited&&<button className="btn ghost" aria-label={`Reset shortcut for ${command.title}`} onClick={event=>setEditing({command,mode:'reset',origin:event.currentTarget})}>Reset</button>}
            {binding&&<button className="btn ghost" aria-label={`Remove shortcut for ${command.title}`} onClick={event=>setEditing({command,mode:'remove',origin:event.currentTarget})}>Remove</button>}
          </div></td></tr>;
      })}
    </tbody></table></div>
    {!shown.length&&<p className="card-empty">No shortcuts match those filters.</p>}
    <p className="small shortcut-status" role="status">{status}</p>
    {editing&&<EditShortcut editing={editing} state={state} apply={apply} close={close}/>}
  </section>;
}
