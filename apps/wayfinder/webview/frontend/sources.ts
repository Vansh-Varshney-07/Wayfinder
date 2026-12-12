// Read only the files selected in this interaction. Never submit from here.
export type LocalSource = {name:string; text:string; hash:string; bytes:number; readAt:string};

export async function readSources(files: File[]): Promise<LocalSource[]> {
  if (!files.length || files.length > 8 || files.reduce((n, f) => n + f.size, 0) > 1_000_000)
    throw Error('Choose up to eight files totaling 1 MB or less.');
  const sources: LocalSource[] = [];
  for (const file of files) {
    if (!/\.(txt|md|markdown)$/i.test(file.name))
      throw Error(file.name + ' is unsupported. Choose plain text or Markdown files (.txt, .md, .markdown).');
    let text: string;
    let bytes: ArrayBuffer;
    try {
      bytes = await file.arrayBuffer();
      text = new TextDecoder('utf-8', {fatal:true}).decode(bytes);
    } catch {
      throw Error('Could not read ' + file.name + ' as UTF-8 text.');
    }
    if (!text.trim() || /[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]/.test(text))
      throw Error('Choose a nonempty, readable text file in place of ' + file.name + '.');
    const label = file.name.replace(/[\r\n\u202a-\u202e\u2066-\u2069]/g, '_');
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
    const hash=Array.from(digest,b=>b.toString(16).padStart(2,'0')).join('');
    sources.push({name:label,text,hash,bytes:bytes.byteLength,readAt:new Date().toISOString()});
  }
  return sources;
}

function sourceRecord(source:LocalSource):string {
  return source.bytes+' bytes · Read '+source.readAt+' · SHA-256 '+source.hash;
}

export function duplicateReport(sources:LocalSource[]):string {
  const seen=new Map<string,number>();
  const sections=sources.map((source,index)=>{
    const first=seen.get(source.hash);
    if(first===undefined)seen.set(source.hash,index+1);
    const result=first===undefined?'First occurrence':'Matches source ['+first+'] byte for byte';
    return '## ['+(index+1)+'] '+source.name+'\n\n'+result+'\n\n'+sourceRecord(source);
  });
  const duplicates=sources.length-seen.size;
  return ['# Duplicate file report',sources.length+' files checked · '+duplicates+(duplicates===1?' duplicate copy':' duplicate copies')+' · Originals unchanged',...sections].join('\n\n');
}

export function sourcePacket(sources:LocalSource[], phrase=''):string {
  const query = phrase.trim().toLowerCase();
  const sections = sources.map((source,index) => {
    const {name,text}=source;
    const title = '## [' + (index + 1) + '] ' + name;
    if (!query) return title + '\n\n' + text;
    const matches:string[] = [];
    let count = 0;
    for (const [line,body] of text.split(/\r\n?|\n/).entries()) {
      if (!body.toLowerCase().includes(query)) continue;
      if (++count <= 20) matches.push('> [' + (index+1) + ':' + (line+1) + '] ' + body);
    }
    return [title,sourceRecord(source), count ? 'Showing '+matches.length+' of '+count+' matching lines.' : 'No matching lines.', ...matches].join('\n\n');
  });
  if (!query) return ['# Local sources', ...sections].join('\n\n');
  return ['# Local evidence', 'Exact phrase “'+phrase.trim()+'”. References identify the selected file and original line number. Only the first 20 matches per file are shown.', ...sections].join('\n\n');
}
