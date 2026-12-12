import {useEffect,useRef,useState,type FormEvent} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {LibraryItem} from './library';

type Entry={name:string;format:string;text:string};
type Archive={id:string;documents:Entry[]};
const utf8=new TextEncoder();
const magic='WF1';

async function keyFor(password:string,salt:Uint8Array<ArrayBuffer>){
  const base=await crypto.subtle.importKey('raw',utf8.encode(password),'PBKDF2',false,['deriveKey']);
  return crypto.subtle.deriveKey({name:'PBKDF2',hash:'SHA-256',salt,iterations:600000},
    base,{name:'AES-GCM',length:256},false,['encrypt','decrypt']);
}

async function seal(archive:Archive,password:string){
  const salt=crypto.getRandomValues(new Uint8Array(16));
  const iv=crypto.getRandomValues(new Uint8Array(12));
  const key=await keyFor(password,salt);
  const body=await crypto.subtle.encrypt({name:'AES-GCM',iv},key,utf8.encode(JSON.stringify(archive)));
  const bytes=new Uint8Array(body.byteLength+28);
  bytes.set(salt);bytes.set(iv,16);bytes.set(new Uint8Array(body),28);
  const parts:string[]=[];
  for(let i=0;i<bytes.length;i+=16384)parts.push(String.fromCharCode(...bytes.subarray(i,i+16384)));
  return magic+'.'+btoa(parts.join(''));
}

async function unlock(encoded:string,password:string):Promise<Archive>{
  if(!encoded.startsWith(magic+'.')||encoded.length>13000000)throw Error('Unsupported backup format or size.');
  try{
    const bytes=Uint8Array.from(atob(encoded.slice(4)),c=>c.charCodeAt(0));
    const key=await keyFor(password,bytes.slice(0,16));
    const plain=await crypto.subtle.decrypt({name:'AES-GCM',iv:bytes.slice(16,28)},key,bytes.slice(28));
    const archive:Archive=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(plain));
    if(!/^[a-f0-9]{32}$/.test(archive.id)||!Array.isArray(archive.documents)||!archive.documents.length||
       archive.documents.length>100||archive.documents.some(d=>typeof d.name!=='string'||typeof d.text!=='string'||!['md','txt'].includes(d.format)))throw Error();
    return archive;
  }catch{throw Error('Check your password or choose an intact backup.');}
}

type Props={workspace:string;workspaceName:string;items:LibraryItem[];restore:boolean;close:(message?:string)=>void};
export function BackupDialog({workspace,workspaceName,items,restore,close}:Props){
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
          action:'stage_backup',workspace,documents:items.map(item=>[item.id,item.revision])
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
        <p>{restore?'Restore creates new documents. Existing copies and matching names stay intact.':
          'Includes current saved text and titles only. Drafts, history, collections, credentials and permissions are excluded. Deleting originals leaves the backup intact.'}</p>
        {(!restore||preview)&&<ul>{(preview?.documents||items).map((item,index)=><li key={index}>{item.name} · {item.format.toUpperCase()}</li>)}</ul>}
        {!preview&&<>
          {restore&&<label>Backup file<input type="file" required name="backup" accept=".wfbackup"/></label>}
          <label>Password<input type="password" name="password" required minLength={12} maxLength={256} autoComplete={restore?'current-password':'new-password'}/></label>
          {!restore&&<><label>Confirm password<input type="password" name="confirm" required minLength={12} maxLength={256} autoComplete="new-password"/></label>
            <p>Use at least 12 characters. Wayfinder cannot reset your backup password.</p></>}
        </>}
        {error&&<p role="alert">{error}</p>}
      </div>
      <footer className="dialog-foot">
        <button type="button" className="btn" disabled={busy} onClick={()=>close()}>Cancel</button>
        <button className="btn primary" disabled={busy}>{busy?'Working…':preview?'Restore copies':restore?'Preview backup':'Save backup'}</button>
      </footer>
    </form>
  </dialog>;
}
