import {invoke} from '@tauri-apps/api/core';

async function pdfText(bytes:ArrayBuffer):Promise<string> {
  const {getDocument,GlobalWorkerOptions}=await import('pdfjs-dist');
  GlobalWorkerOptions.workerSrc=new URL('pdf.worker.js',document.baseURI).href;
  // PDF.js transfers this buffer. Preserve the source for the original-byte hash.
  const loading=getDocument({data:new Uint8Array(bytes.slice(0)),useWorkerFetch:false,
    useWasm:false,disableFontFace:true,stopAtErrors:true});
  let timer:number|undefined;
  async function read(){
    const pdf=await loading.promise;
    if(pdf.numPages>100)throw Error('PDF exceeds 100 pages.');
    const pages:string[]=[];
    let length=0;
    let readable=false;
    for(let index=1;index<=pdf.numPages;index++){
      const page=await pdf.getPage(index);
      const content=await page.getTextContent();
      const parts:string[]=[];
      for(const item of content.items){
        if(!('str' in item))continue;
        length+=item.str.length+1;
        if(length>300000)throw Error('PDF text exceeds the review limit.');
        parts.push(item.str+(item.hasEOL?'\n':' '));
      }
      const body=parts.join('').trim();
      if(body)readable=true;
      pages.push('### Page '+index+'\n\n'+(body||'[No extractable text on this page]'));
      page.cleanup();
    }
    if(!readable)throw Error('No extractable PDF text. Scanned pages require OCR.');
    return pages.join('\n\n');
  }
  try{
    return await Promise.race([read(),new Promise<never>((_,reject)=>{
      timer=window.setTimeout(()=>reject(Error('PDF extraction timed out.')),15000);
    })]);
  }catch(reason){
    if(reason instanceof Error&&reason.name==='PasswordException')throw Error('Password-protected PDF.');
    if(reason instanceof Error&&/^(PDF (exceeds|text exceeds|extraction timed)|No extractable PDF)/.test(reason.message))throw reason;
    throw Error('Unable to read PDF text. Check the document format.');
  }finally{
    window.clearTimeout(timer);
    await loading.destroy().catch(()=>{});
  }
}

export async function documentText(workspace:string,format:string,bytes:ArrayBuffer){
  if(format==='pdf')return pdfText(bytes);
  const data=new Uint8Array(bytes);
  const chunks:string[]=[];
  for(let offset=0;offset<data.length;offset+=16384){
    chunks.push(String.fromCharCode(...data.subarray(offset,offset+16384)));
  }
  return invoke<string>('office_text',{workspace,format,encoded:btoa(chunks.join(''))});
}
