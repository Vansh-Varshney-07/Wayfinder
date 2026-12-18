// Read only the files selected in this interaction. Never submit from here.
type LocalSource = {url?:string;links?:string[];position:number;name:string;text:string;hash:string;bytes:number;readAt:string};
type Skipped = {position:number;name:string;reason:string};
export type SourceBatch = {sources:LocalSource[];skipped:Skipped[]};

export function skippedLine(file:Skipped):string {
  return '['+file.position+'] '+file.name+' — '+file.reason;
}

export async function readSources(files: File[],extract?:(format:string,bytes:ArrayBuffer)=>Promise<string>): Promise<SourceBatch> {
  if (!files.length || files.length > 8 || files.reduce((n,f)=>n+f.size,0)>1_000_000)
    throw Error('Choose up to eight files totaling 1 MB or less.');
  const sources:LocalSource[]=[], skipped:Skipped[]=[];
  for (const [index,file] of files.entries()) {
    const name=file.name.replace(/[\x00-\x1f\x7f-\x9f\u2028-\u202e\u2066-\u2069]/g,'_');
    const position=index+1;
    const skip=(reason:string)=>skipped.push({name,position,reason});
    const format=/\.(pdf|docx|pptx|xlsx|csv|tsv|html?)$/i.exec(name)?.[1].toLowerCase();
    if (!(format&&extract)&&!/\.(txt|md|markdown)$/i.test(file.name)) {
      skip('Unsupported format. Choose text, Markdown, saved HTML, PDF, DOCX, PPTX, CSV, TSV or XLSX.');
      continue;
    }
    let bytes:ArrayBuffer;
    try { bytes=await file.arrayBuffer(); }
    catch { skip('Could not open file. Check access and select it again.'); continue; }
    let text:string;
    if(format&&extract){
      try { text=await extract(format,bytes); }
      catch(reason){skip(reason instanceof Error?reason.message:String(reason));continue;}
    }else{
      try { text=new TextDecoder('utf-8',{fatal:true}).decode(bytes); }
      catch { skip('Invalid UTF-8. Save a UTF-8 copy.'); continue; }
    }
    if (!text.trim()) { skip('Empty file.'); continue; }
    if (/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/.test(text)) {
      skip('Contains binary or control characters.');
      continue;
    }
    try {
      const digest=new Uint8Array(await crypto.subtle.digest('SHA-256',bytes));
      const hash=Array.from(digest,b=>b.toString(16).padStart(2,'0')).join('');
      sources.push({position,name,text,hash,bytes:bytes.byteLength,readAt:new Date().toISOString()});
    } catch { skip('Could not verify file contents.'); }
  }
  if (!sources.length) throw Error(['No readable files.',...skipped.map(skippedLine)].join(' '));
  return {sources,skipped};
}

function limitations(skipped:Skipped[]):string {
  return skipped.length?'\n\n## Skipped files\n\n'+skipped.map(skippedLine).join('\n\n'):'';
}

function sourceRecord(source:LocalSource):string {
  return source.bytes+' bytes · Read '+source.readAt+' · SHA-256 '+source.hash;
}

export function duplicateReport({sources,skipped}:SourceBatch):string {
  const seen=new Map<string,number>();
  const sections=sources.map(source=>{
    const first=seen.get(source.hash);
    if(first===undefined)seen.set(source.hash,source.position);
    const result=first===undefined?'First occurrence':'Matches source ['+first+'] byte for byte';
    return '## ['+(source.position)+'] '+source.name+'\n\n'+result+'\n\n'+sourceRecord(source);
  });
  const duplicates=sources.length-seen.size;
  return ['# Duplicate file report',sources.length+' files checked · '+duplicates+(duplicates===1?' duplicate copy':' duplicate copies')+' · Originals unchanged',...sections].join('\n\n')+limitations(skipped);
}

export function sourcePacket({sources,skipped}:SourceBatch, phrase=''):string {
  const online=sources.some(s=>s.url);
  const query = phrase.trim().toLowerCase();
  const sections = sources.map(source => {
    const {name,text}=source;
    const title = '## [' + (source.position) + '] ' + name;
    const origin=source.url||(/\.html?$/i.test(name)?text.split('\n',1)[0]:'');
    if (!query) return [title,source.url,origin?sourceRecord(source):'',text].filter(Boolean).join('\n\n');
    const matches:string[] = [];
    let count = 0;
    for (const [line,body] of text.split(/\r\n?|\n/).entries()) {
      if (!body.toLowerCase().includes(query)) continue;
      if (++count <= 20) matches.push('> [' + (source.position) + ':' + (line+1) + '] ' + body);
    }
    return [title,sourceRecord(source),origin, count ? 'Showing '+matches.length+' of '+count+' matching lines.' : 'No matching lines.', ...matches].filter(Boolean).join('\n\n');
  });
  if (!query) return [online?'# Web sources':'# Local sources', ...sections].join('\n\n')+limitations(skipped);
  return [online?'# Web evidence':'# Local evidence', 'Exact phrase “'+phrase.trim()+'”. References identify the selected file and original line number. Only the first 20 matches per file are shown.', ...sections].join('\n\n')+limitations(skipped);
}
