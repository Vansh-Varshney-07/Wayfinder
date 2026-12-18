import {useEffect,useState,useRef} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {tools,investigate,type Step} from './file-agent';

function useOperation(){
  const [busy,setBusy]=useState(false),[notice,setNotice]=useState('');
  async function run(work:()=>Promise<string>){
    if(busy)return;
    setBusy(true);setNotice('');
    try{setNotice(await work())}catch(e){setNotice(String(e))}finally{setBusy(false)}
  }
  return {busy,run,notice:<p role="status" style={{overflowWrap:'anywhere'}}>{busy?'Working…':notice}</p>};
}
const blank=():Step=>({op:'list',path:'',value:''});
export function FilesPanel({workspace,initial,chat,defaultModel}:{defaultModel:string;workspace:string;initial?:Step[];chat:()=>void}){
  const [folder,setFolder]=useState(''),[steps,setSteps]=useState(initial||[blank()]);
  const [output,setOutput]=useState<{step:number;result?:string;error?:string;truncated?:boolean}[]>([]);
  const {busy,run,notice}=useOperation();
  const [model,setModel]=useState(defaultModel),[goal,setGoal]=useState(''),[answer,setAnswer]=useState('');
  const [exploring,setExploring]=useState(false);
  const stop=useRef(false);
  useEffect(()=>()=>{stop.current=true},[]);
  function explore(){
    stop.current=false;setOutput([]);setAnswer('');setExploring(true);
    void run(async()=>{
      try{
        const final=await investigate(
          observations=>invoke('local_decision',{workspace,folder,goal,model,observations}),
          async tool=>{
            const [result]=await invoke<typeof output>('file_plan',{workspace,folder,steps:[tool]});
            const text=result.error||result.result||'No entries';
            setOutput(rows=>[...rows,{step:rows.length+1,result:tool.op+' '+tool.path+' · '+text.slice(0,300)}]);
            return text;
          },()=>stop.current);
        setAnswer(final.answer);
        setSteps(final.actions.length?final.actions:[blank()]);
        return final.actions.length?'Proposed changes are ready to review.':'Investigation complete.';
      }finally{setExploring(false)}
    });
  }
  function choose(forget:boolean){
    void run(async()=>{
      setFolder('');setOutput([]);setAnswer('');
      const picked=await invoke<string>('choose_folder',{workspace,forget});
      setFolder(picked);return picked?'Folder selected.':'Folder access cleared.';
    });
  }
  function update(index:number,change:Partial<Step>){
    setSteps(steps.map((step,i)=>i===index?{...step,...change}:step));setOutput([]);
  }
  return <section className="settings-section">
    <h2>Folder workspace</h2>
    <p>Choose a working folder. Enter paths relative to it. Files stay on this computer. Use <strong>/files</strong> in chat to propose actions from a description.</p>
    <div className="row"><button className="btn" disabled={busy||!workspace} onClick={()=>choose(false)}>Choose folder</button>
    {folder&&<button className="btn" disabled={busy} onClick={()=>choose(true)}>Disconnect</button>}
    <button className="btn" disabled={busy} onClick={chat}>Open chats</button></div>
    <p style={{overflowWrap:'anywhere'}}>{folder||'No folder selected'}</p>
    <h2>Local agent</h2>
    <p>Let an installed Ollama model choose up to eight reads, searches or file checks. It receives excerpts from the selected folder. Review proposed changes below.</p>
    <label>Installed Ollama model<input value={model} disabled={busy} onChange={e=>setModel(e.target.value)} placeholder="Model name"/></label>
    <label>Goal<textarea style={{width:'100%'}} rows={3} maxLength={2000} disabled={busy} value={goal} onChange={e=>setGoal(e.target.value)} placeholder="Find my meeting notes and propose a summary in report.md"/></label>
    <button className="btn" disabled={busy||!folder||!goal.trim()||!model.trim()} onClick={explore}>Start local agent</button>
    {exploring&&<button className="btn" onClick={()=>{stop.current=true}}>Stop after current call</button>}
    {answer&&<pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{answer}</pre>}
    <h2>{initial?'Review proposed actions':'File actions'}</h2>
    <p>Steps run in order. A failure stops the remaining steps. Use History to find recovery IDs for edits and trash.</p>
    {steps.map(({op,path,value},i)=><div key={i} className="setting"><div style={{width:'100%'}}>
      <div className="row"><strong>{i+1}</strong><select aria-label={'Action '+(i+1)} disabled={busy} value={op} onChange={e=>update(i,{op:e.target.value as Step['op'],value:''})}>
        {tools.map(item=><option key={item} value={item}>{item[0].toUpperCase()+item.slice(1)}</option>)}</select>
        {op!=='history'&&<input aria-label={'Path '+(i+1)} style={{flex:1}} disabled={busy} placeholder={op==='restore'?'Recovery ID':['list','search'].includes(op)?'Folder (blank for root)':'Relative path'} value={path} onChange={e=>update(i,{path:e.target.value})}/>}
        <button className="btn" disabled={busy} onClick={()=>{setSteps(steps.length===1?[blank()]:steps.filter((_,n)=>n!==i));setOutput([])}}>{steps.length===1?'Reset':'Remove'}</button>
      </div>
      {['copy','move','search','restore'].includes(op)&&<input aria-label={'Destination or query '+(i+1)} placeholder={op==='search'?'Name contains':'Destination path'} disabled={busy} value={value} onChange={e=>update(i,{value:e.target.value})}/>}
      {['edit','write'].includes(op)&&<textarea aria-label={'Contents '+(i+1)} rows={4} style={{width:'100%'}} placeholder="Text or {{previous}} for the previous result" disabled={busy} value={value} onChange={e=>update(i,{value:e.target.value})}/>}
    </div></div>)}
    <div className="row"><button className="btn" disabled={busy||steps.length>=20} onClick={()=>setSteps([...steps,blank()])}>Add action</button>
    <button className="btn primary" disabled={busy||!folder} onClick={()=>void run(async()=>{
      setOutput([]);
      const results=await invoke<typeof output>('file_plan',{workspace,folder,steps});
      setOutput(results);return results.some(r=>r.error)?'Stopped at the first error.':'Completed '+results.length+' actions.';
    })}>Run reviewed actions</button></div>{notice}
    {output.map(r=><div key={r.step}><strong>Step {r.step}{r.truncated?' · first 32,000 characters':''}</strong><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere',maxHeight:320,overflow:'auto'}}>{r.error||r.result||'No entries'}</pre></div>)}
  </section>;
}

export function Recovery(){
  const {busy,run,notice}=useOperation();
  const [ids,setIds]=useState<string[]>([]);
  const [copies,setCopies]=useState<string[]>([]);
  const load=async()=>{
    setIds(await invoke<string[]>('profile',{action:'list',id:''}));
    setCopies(await invoke<string[]>('profile',{action:'copies',id:''}));
  };
  useEffect(()=>{void run(async()=>{await load();return ''})},[]);
  return <section className="settings-section"><h2>Profile recovery</h2>
    <p>Save all local workspace databases, chats, settings, Library versions, meeting artifacts and memory. Snapshots are unencrypted on this device. Browser sessions and credential values are excluded.</p>
    <button className="btn primary" disabled={busy} onClick={()=>void run(async()=>{await invoke('profile',{action:'save',id:''});await load();return 'Snapshot saved.'})}>Save profile snapshot</button>{notice}
    {ids.map(id=><div className="setting" key={id}><span>{new Date(Number(id)).toLocaleString()}</span>
      <button className="btn" disabled={busy} onClick={()=>void run(async()=>{const path=await invoke<string>('profile',{action:'recover',id});await load();return 'Recovered copy launched from '+path})}>Verify and open copy</button></div>)}
    {!!copies.length&&<h2>Recovered profiles</h2>}
    {copies.map(id=><div className="setting" key={id}><span>{new Date(Number(id.split('-')[1])).toLocaleString()}</span><button className="btn" disabled={busy} onClick={()=>void run(async()=>{await invoke('profile',{action:'reopen',id});return 'Opening copy…'})}>Reopen profile</button></div>)}
  </section>;
}

export function WindowsTimer(){
  const {busy,run,notice}=useOperation();
  const [enabled,setEnabled]=useState<boolean|null>(null);
  function change(action:string){void run(async()=>{const status=await invoke<boolean>('windows_timer',{action});setEnabled(status);return status?'Windows task enabled.':'Windows task disabled.'})}
  useEffect(()=>change('status'),[]);
  return <><h2>While Wayfinder is closed</h2><p>Check for approved local runs every minute while signed in to Windows. Keep this development folder in place. Disable before moving the EXE.</p>
    {enabled!==null&&<button className="btn" disabled={busy} onClick={()=>change(enabled?'disable':'enable')}>{enabled?'Disable Windows task':'Enable Windows task'}</button>}{notice}</>;
}

export function BrowserPanel({workspace,address}:{workspace:string;address:string}){
  const {busy,run,notice}=useOperation();
  const [target,setTarget]=useState(''),[value,setValue]=useState('');
  const [queue,setQueue]=useState<{action:string;target:string;value:string;address:string}[]>([]);
  const [pending,setPending]=useState(false);
  const send=(action:string)=>void run(async()=>{
    const result=await invoke<string>('browser_action',{workspace,action,address,target,value});
    if(action==='close'){setQueue([]);setPending(false);setValue('');setTarget('');}
    return result;
  });
  const next=()=>void run(async()=>{
    const result=await invoke<string>('browser_action',{workspace,...queue[0]});
    setPending(true);
    return result;
  });
  return <><h2>Interactive session</h2>
    <p>Use the HTTPS address above to open a private browser. Scripts and external resources can load. Top-level navigation stays on the same origin. Handle sign-in and sensitive fields manually.</p>
    <div className="row">{['open','show','back','reload','close'].map(action=><button key={action} className="btn" disabled={!workspace||busy||(action==='open'&&!address.trim())} onClick={()=>send(action)}>{action[0].toUpperCase()+action.slice(1)}</button>)}</div>
    <div className="row"><label>Visible label or text<input value={target} onChange={e=>setTarget(e.target.value)}/></label>
    <label>Non-sensitive field value<input autoComplete="off" value={value} onChange={e=>setValue(e.target.value)}/></label></div>
    <div className="row">{['find','fill','click'].map(action=><button className="btn" key={action} disabled={!workspace||busy||!target.trim()} onClick={()=>send(action)}>{action[0].toUpperCase()+action.slice(1)}</button>)}</div>{notice}
    <details><summary>Review a sequence of browser actions</summary>
      <p>Queue up to 12 steps for this HTTPS address. Confirm each step and check its result in the browser before continuing.</p>
      <div className="row">{['find','fill','click'].map(action=><button className="btn" key={action} disabled={busy||pending||!target.trim()||!address.trim()||queue.length>=12||!!queue.length&&address!==queue[0].address}
        onClick={()=>{setQueue([...queue,{action,target,value:action==='fill'?value:'',address}]);setTarget('');setValue('')}}>Queue {action}</button>)}</div>
      {queue.length>0&&<><p>{queue[0].address}</p><ol>{queue.map((step,i)=><li key={i}>{step.action} · {step.target}{step.action==='fill'?' · '+step.value:''}</li>)}</ol>
        <button className="btn primary" disabled={busy} onClick={()=>pending?(setQueue(queue.slice(1)),setPending(false)):next()}>{pending?'I verified this step':'Review next action'}</button>
        <button className="btn" disabled={busy} onClick={()=>{setPending(false);setQueue([])}}>Clear sequence</button></>}
    </details></>;
}
