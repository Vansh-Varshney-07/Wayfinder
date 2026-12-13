export type Entry={favorite?:boolean;paths?:string[][];name:string;format:string;text:string};
export type Archive={id:string;documents:Entry[]};
const utf8=new TextEncoder();
const magic='WF1';

async function keyFor(password:string,salt:Uint8Array<ArrayBuffer>){
  const base=await crypto.subtle.importKey('raw',utf8.encode(password),'PBKDF2',false,['deriveKey']);
  return crypto.subtle.deriveKey({name:'PBKDF2',hash:'SHA-256',salt,iterations:600000},
    base,{name:'AES-GCM',length:256},false,['encrypt','decrypt']);
}

export async function seal(archive:Archive,password:string){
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

export async function unlock(encoded:string,password:string):Promise<Archive>{
  if(!encoded.startsWith(magic+'.')||encoded.length>13000000)throw Error('Unsupported backup format or size.');
  try{
    const bytes=Uint8Array.from(atob(encoded.slice(4)),c=>c.charCodeAt(0));
    const key=await keyFor(password,bytes.slice(0,16));
    const plain=await crypto.subtle.decrypt({name:'AES-GCM',iv:bytes.slice(16,28)},key,bytes.slice(28));
    const archive:Archive=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(plain));
    if(typeof archive.id!=='string'||!/^[a-f0-9]{32}$/.test(archive.id)||!Array.isArray(archive.documents)||!archive.documents.length||
       archive.documents.length>100||archive.documents.some(d=>typeof d.name!=='string'||typeof d.text!=='string'||!['md','txt'].includes(d.format)))throw Error();
    if(archive.documents.reduce((n,d)=>n+utf8.encode(d.text).length,0)>4*1024*1024)
      throw Error();
    for(const doc of archive.documents){
      if(doc.favorite!==undefined&&typeof doc.favorite!=='boolean')throw Error();
      if(doc.paths!==undefined&&(!Array.isArray(doc.paths)||doc.paths.length>100||doc.paths.some(path=>
        !Array.isArray(path)||!path.length||path.length>33||path.some(name=>typeof name!=='string'||!name.trim()||[...name].length>64))))throw Error();
    }
    return archive;
  }catch{throw Error('Check your password or choose an intact backup.');}
}

