import {useEffect, useRef, useState} from 'react';
import {invoke} from '@tauri-apps/api/core';

type Workflow = {
  revision: number;
  due: number|null; automatic:number; period:number|null;
  state: string;
  steps: string[];
  outputs: number[];
  route: {provider:string; model:string; endpoint:string; variant:string; plan:boolean; team?:boolean};
};

type Props = {
  workspace:string;
  task:string;
  refresh:()=>Promise<void>;
  fail:(reason:unknown)=>void;
};

export function WorkflowPanel({workspace,task,refresh,fail}:Props) {
  const [flow,setFlow] = useState<Workflow>();
  const [editing,setEditing] = useState<string[]>();
  const [allowed,setAllowed] = useState(false);
  const [busy,setBusy] = useState(false);
  const [notice,setNotice] = useState('');
  const [cadence,setCadence]=useState('schedule');
  const [time,setTime]=useState('');
  const [generation,reload] = useState(0);
  const revision=useRef<number|undefined>(undefined);

  useEffect(()=>{
    let disposed=false;
    let timer:number|undefined;
    async function load(){
      try {
        const next=await invoke<Workflow>('workflow',{workspace,task});
        if(disposed)return;
        if(revision.current!==next.revision){
          if(revision.current!==undefined)void refresh().catch(fail);
          revision.current=next.revision;
          setFlow(next);
        }
        if(next.due){
          timer=window.setTimeout(load,Math.max(1000,Math.min(60000,next.due-Date.now()+300)));
        }else if(next.state==='running'||next.state==='queued'||busy) {
          timer=window.setTimeout(load,750);
        }
      } catch(error){if(!disposed)fail(error);}
    }
    void load();
    return ()=>{disposed=true;window.clearTimeout(timer);};
  },[workspace,task,generation,busy]);

  async function change(action:string) {
    if(!flow)return;
    setNotice('');
    if(action==='run')setBusy(true);
    try {
      await invoke('control_workflow',{request:{
        workspace,task,revision:flow.revision,action,steps:editing||[],allow_remote:allowed,
        due:action.startsWith('schedule')?new Date(time).getTime():null
      }});
      if(action==='pause')setNotice('Pausing after the current reply.');
      if(action==='cancel')setNotice('Cancellation requested.');
      setEditing(undefined);
    } catch(error){fail(error);}
    finally {
      if(action==='run')setBusy(false);
      setAllowed(false);
      reload(value=>value+1);
      void refresh().catch(fail);
    }
  }

  if(!flow)return <p role="status">Loading steps…</p>;
  const {route,state,steps,outputs}=flow;
  const ready=['needs_attention','failed','paused'].includes(state);
  const remote=route.provider!=='ollama';
  return <section className="workflow-panel" aria-label="Workflow steps">
    <h3 role="status">{outputs.length} of {steps.length} replies saved</h3>
    <p>{route.provider} · {route.model} {route.variant} {route.endpoint}</p>
    {route.plan&&<p>Each reply proposes a plan.</p>}
    {route.team&&<p>One model drafts, reviews and edits in three calls. Each call uses only this task’s instructions and earlier team replies.</p>}
    <ol>{steps.map((step,index)=><li key={index}>
      <strong>{outputs[index] ? 'Saved · message '+outputs[index] :
        index===outputs.length && state==='running' ? 'In progress' : 'Unfinished'}</strong>
      <div>{step}</div>
    </li>)}</ol>
    {editing ? <>
      {editing.map((step,index)=><label key={index}>Step {outputs.length+index+1}
        <textarea rows={3} value={step} onChange={event=>setEditing(editing.map((text,i)=>i===index?event.target.value:text))}/>
      </label>)}
      <div className="row">
        {!route.team&&editing.length+outputs.length<12&&<button className="btn" onClick={()=>setEditing([...editing,''])}>Add follow-up</button>}
        {!route.team&&editing.length>1&&<button className="btn" onClick={()=>setEditing(editing.slice(0,-1))}>Remove last step</button>}
        <button className="btn" onClick={()=>setEditing(undefined)}>Discard changes</button>
        <button className="btn primary" disabled={editing.some(s=>!s.trim())} onClick={()=>void change('edit')}>Save steps</button>
      </div>
    </> : <>
      {ready&&<>{!route.team&&<p>Each step sends an instruction with eligible chat context to this model. Replies stay in chat. No tools run.</p>}
        {state==='failed'&&<p>The provider may have received the unfinished step. Retrying can incur another charge.</p>}
        {remote&&<label><input type="checkbox" checked={allowed} onChange={event=>setAllowed(event.target.checked)}/> Allow this provider for the remaining steps</label>}
        <div className="row">
          <button className="btn primary" disabled={busy||(remote&&!allowed)} onClick={()=>void change('run')}>
            {state==='failed'?'Retry unfinished step':state==='paused'?'Resume':'Approve and run'}
          </button>
          <button className="btn" disabled={busy} onClick={()=>setEditing(steps.slice(outputs.length))}>Edit remaining steps</button>
        </div>
        <details><summary>Schedule</summary>
          <p>Schedule a reminder to review these steps at the selected time or when Wayfinder next opens.</p>
          <label>Local date and time<input type="datetime-local" value={time} onChange={event=>setTime(event.target.value)}/></label>
          <label>Review reminder<select value={cadence} onChange={e=>setCadence(e.target.value)}>
            <option value="schedule">Once</option><option value="schedule_daily">Every 24 hours</option><option value="schedule_weekly">Every 7 days</option>
          </select></label>
          {cadence!=='schedule'&&<p>Repeats until you edit, run, cancel or remove it. Missed reminders are combined. Each run requires approval.</p>}
          <button className="btn" disabled={busy||!time} onClick={()=>void change(cadence)}>Schedule review</button>
          {cadence==='schedule'&&!remote&&steps.every(s=>!s.trimStart().startsWith('/'))&&<>
            <p>Or approve all remaining steps now. Ollama will run once at this time or when Wayfinder next opens. If this workspace is inactive or busy, review the task manually.</p>
            <button className="btn" disabled={busy||!time} onClick={()=>void change('schedule_local')}>Approve scheduled local run</button>
          </>}
        </details></>}
      {flow.due&&<><p>{flow.automatic?'Local run scheduled':flow.period===86400000?'Next 24-hour reminder':flow.period?'Next weekly reminder':'Review due'} {new Date(flow.due).toLocaleString()}</p>
        <button className="btn" onClick={()=>void change('unschedule')}>Remove schedule</button></>}
      <div className="row">
        {state==='running'&&outputs.length+1<steps.length&&<button className="btn" disabled={!!notice} onClick={()=>void change('pause')}>Pause after step</button>}
        {(ready||state==='running'||state==='queued')&&<button className="btn" onClick={()=>void change('cancel')}>Cancel task</button>}
      </div>
      {notice&&state==='running'&&<p role="status">{notice}</p>}
    </>}
  </section>;
}
