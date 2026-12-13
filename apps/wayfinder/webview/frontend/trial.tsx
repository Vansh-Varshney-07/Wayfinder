import {applyAppearance} from './theme-catalog';
import {useEffect,useState} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';

type Trial = {
  phase:''|'handoff'|'review'|'unknown'|'complete'|'declined';
  workspace:string;site:string;account:string;slot:string;alternate:string;task:string;fingerprint:string;
};

function mirrorAppearance(){
  try {
    const display=JSON.parse(localStorage.getItem('wayfinder.display')||'null');
    if(display && ['light','dark'].includes(display.theme))applyAppearance(display.theme,display.preset);
  } catch { /* Keep the default when local storage is unavailable. */ }
}
mirrorAppearance();
window.addEventListener('storage',event=>{if(event.key==='wayfinder.display')mirrorAppearance()});

function TrialSite(){
  const [state,setState]=useState<Trial|null>(null);
  const [busy,setBusy]=useState(false),[error,setError]=useState('');
  async function step(action:string) {
    if(busy)return;
    setBusy(true);setError('');
    try {
      const next=await invoke<Trial>('trial_step',{action,expected:state?.fingerprint||''});
      setState(next);
    }catch(reason){
      setError('Check the active workspace and refresh this session. '+String(reason));
    }finally{setBusy(false);}
  }
  useEffect(()=>{void step('status');},[]);
  const button=(action:string,label:string,primary=true)=>
    <button className={'btn'+(primary?' primary':'')} disabled={busy} onClick={()=>void step(action)}>{label}</button>;
  return <main className="trial-site" aria-busy={busy}>
    <p className="small">Wayfinder / Browser Sessions / {state?.workspace}</p>
    <h1>{state?.site||'Reading room'}</h1>
    <p>Private practice session. This form stays on this computer. No real reservation is made.</p>
    {error?<p role="alert">{error}</p>:state&&<section className="settings-section" aria-live="polite">
      {state.phase==='handoff'?<>
        <h2>Your turn</h2><p>Automation is paused. Choose the test account to continue. No password is required.</p>
        <div className="row">{button('identify','Continue as '+state.account)}{button('decline','Cancel',false)}</div>
      </>:state.phase==='review'?<>
        <h2>Review reservation</h2>
        <dl><dt>Account</dt><dd>{state.account}</dd><dt>Reservation</dt><dd>{state.slot}</dd></dl>
        {button('change_slot','Change to '+state.alternate,false)}
        <p>Approval records one local request. Check the receipt before treating it as complete.</p>
        <div className="row">{button('approve','Approve test reservation')}{button('decline','Decline',false)}</div>
      </>:state.phase==='unknown'?<>
        <h2>Needs reconciliation</h2><p>The result has not been verified. Check the receipt without sending another request.</p>
        {button('verify','Check receipt')}
      </>:<>
        <h2>{state.phase==='complete'?'Receipt verified':state.phase==='declined'?'Reservation declined':'Reserve a reading room'}</h2>
        {state.phase==='complete'&&<><p>{state.account} · {state.slot}</p><p>Local receipt <code>{state.task}</code></p></>}
        {button('start',state.phase?'Start another test':'Start test')}
      </>}
    </section>}
    {button('status','Refresh session',false)}
  </main>;
}
createRoot(document.getElementById('root')!).render(<TrialSite/>);
