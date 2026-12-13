import {useEffect,useRef,useState,type FormEvent} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {LibraryItem} from './library';

import {seal,unlock,type Entry,type Archive} from './archive';
const utf8=new TextEncoder();

type Props={workspace:string;workspaceName:string;items:LibraryItem[];all?:boolean;restore:boolean;close:(message?:string)=>void};
export function BackupDialog({workspace,workspaceName,items,all,restore,close}:Props){
  const dialog=useRef<HTMLDialogElement>(null);
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const [preview,setPreview]=useState<Archive>();
  useEffect(()=>{dialog.current?.showModal();},[]);
  async function submit(event:FormEvent<HTMLFormElement>){
    event.preventDefault();
    if(busy)return;
    const form=event.currentTarget;
    const fields=new FormData(form);
    const password=String(fields.get('password')||'');
    setBusy(true);setError('');
    try{
      if(preview){
        const result=await invoke<{message:string}>('library_command',{request:{
          action:'restore_backup',workspace,archive:preview.id,documents:preview.documents
        }});
        close(result.message);
      }else if(restore){
        const file=fields.get('backup');
        if(!(file instanceof File)||!file.size||file.size>13000000)throw Error('Choose a .wfbackup file under 13 MB.');
        const archive=await unlock(await file.text(),password);
        form.reset();
        setPreview(archive);
      }else{
        if(password!==fields.get('confirm'))throw Error('Passwords must match.');
        const result=await invoke<{backup:Entry[]}>('library_command',{request:{
          ...(all?{action:'stage_library',workspace}:{action:'stage_backup',workspace,documents:items.map(item=>[item.id,item.revision])})
        }});
        const archive={id:crypto.randomUUID().replaceAll('-',''),documents:result.backup};
        const encoded=await seal(archive,password);
        if(JSON.stringify(await unlock(encoded,password))!==JSON.stringify(archive))throw Error('Backup verification failed.');
        if(await invoke<boolean>('save_backup',{encoded}))close('Password-protected backup saved and verified.');
      }
    }catch(reason){setError(reason instanceof Error?reason.message:String(reason));}
    finally{setBusy(false);}
  }
  return <dialog ref={dialog} aria-labelledby="backup-heading" onCancel={e=>{e.preventDefault();if(!busy)close();}}>
    <form onSubmit={submit}>
      <header className="dialog-head"><h2 id="backup-heading">{restore?'Restore documents':'Back up documents'}</h2></header>
      <div className="dialog-body copy-review">
        <strong>{workspaceName}</strong>
        <p>{restore?'Restore creates new documents and reuses matching collection paths. Existing copies and matching names stay intact.':
          'Includes saved text, titles, favourites and collection paths. Drafts, history, credentials and permissions are excluded. Deleting originals leaves the backup intact.'}</p>
        {all&&<p>All saved documents in this workspace except Trash, regardless of filters. Up to 100 documents and 4 MiB of text.</p>}
        {(!restore||preview)&&<ul>{(preview?.documents||items).map((item,index)=><li key={index}>{item.name} · {item.format.toUpperCase()}
          {preview&&<details><summary>{preview.documents[index].favorite?'★ · ':''}Inspect saved text · {utf8.encode(preview.documents[index].text).length.toLocaleString()} bytes</summary>
            <p>{preview.documents[index].paths?.map(path=>path.join(' / ')).join(', ')}</p><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere',maxHeight:240,overflow:'auto'}}>{preview.documents[index].text}</pre>
          </details>}</li>)}</ul>}
        {!preview&&<>
          {restore&&<label>Backup file<input type="file" required name="backup" accept=".wfbackup"/></label>}
          <label>Password<input type="password" name="password" required minLength={12} maxLength={256} autoComplete={restore?'current-password':'new-password'}/></label>
          {!restore&&<><label>Confirm password<input type="password" name="confirm" required minLength={12} maxLength={256} autoComplete="new-password"/></label>
            <p>Use at least 12 characters. Wayfinder cannot reset your backup password.</p></>}
        </>}
        {error&&<p role="alert">{error}</p>}
      </div>
      <footer className="dialog-foot">
        <button type="button" className="btn" disabled={busy} onClick={()=>close()}>{preview?'Close without restoring':'Cancel'}</button>
        <button className="btn primary" disabled={busy}>{busy?'Working…':preview?'Restore copies':restore?'Preview backup':'Save backup'}</button>
      </footer>
    </form>
  </dialog>;
}
