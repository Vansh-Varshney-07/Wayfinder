export const tools=['list','search','read','find_text','lines','hash','mkdir','write','edit','copy','move','trash','history','restore'] as const;
export type Step={op:typeof tools[number];path:string;value:string};
export function filePrompt(goal:string){
  if(!goal.trim())throw Error('Add a file task after /files.');
  return [
    'Propose 1–20 local file actions. Respond only with JSON like {"actions":[{"op":"list","path":"","value":""}]}.',
    'Every action has op, path and value strings. Paths are relative to a folder the user selects later. No absolute paths, shell commands or parent traversal.',
    'list shows a directory. search recursively finds names containing value. read loads a UTF-8 text file. find_text searches one file for an exact case-sensitive phrase in value. lines reads up to 40 lines starting at the positive line number in value. hash computes SHA-256. mkdir creates a folder.',
    'copy or move uses path as source and value as new relative destination. write creates a text file. edit replaces text with recovery. The value for write or edit is literal text or {{previous}} to use the last result. trash is reversible. history lists backups. restore takes a recovery ID as path and a new name with the original extension as value.',
    'Use only paths explicitly supplied by the user. No destructive action unless explicitly requested. Do not claim completion. If paths are missing use list or search only.',
    'Goal:',goal.trim()
  ].join('\n');
}
export function parseActions(text:string):Step[]|null{
  if(text.length>65536)return null;
  try{
    const obj=JSON.parse(text.trim().replace(/^```(?:json)?\s*/i,'').replace(/\s*```$/,''));
    const steps=obj.actions;
    if(Object.keys(obj).length!==1||!Array.isArray(steps)||steps.length<1||steps.length>20)return null;
    if(steps.some(s=>!s||!tools.includes(s.op)||typeof s.path!=='string'||typeof s.value!=='string'||Object.keys(s).length!==3))return null;
    return steps;
  }catch{return null;}
}

type Observation={tool:Step;result:string};
type Decision={tool?:Step;answer?:string;actions?:Step[]};
export async function investigate(decide:(evidence:Observation[])=>Promise<Decision>,read:(tool:Step)=>Promise<string>,stopped:()=>boolean){
  const evidence:Observation[]=[];
  const check=()=>{if(stopped())throw Error('Stopped before the next action.')};
  while(evidence.length<=8){
    check();
    const next=await decide(evidence);
    check();
    if(typeof next.answer==='string'&&next.answer.trim()){
      const actions=next.actions===undefined||Array.isArray(next.actions)&&!next.actions.length?[]:parseActions(JSON.stringify({actions:next.actions}));
      if(!actions)throw Error('Invalid proposed actions.');
      return {answer:next.answer,actions};
    }
    const tool=parseActions(JSON.stringify({actions:[next.tool]}))?.[0];
    if(!tool||!['list','search','read','find_text','lines','hash'].includes(tool.op))throw Error('Agent may only inspect the selected folder. Changes require a reviewed plan.');
    if(evidence.length===8)break;
    if(evidence.some(item=>item.tool.op===tool.op&&item.tool.path===tool.path&&item.tool.value===tool.value))throw Error('Stopped a repeated tool call.');
    const result=await read(tool);
    check();
    let excerpt=result.slice(0,1800);
    while(new TextEncoder().encode(JSON.stringify(excerpt)).length>1700)excerpt=excerpt.slice(0,Math.floor(excerpt.length*.85));
    evidence.push({tool,result:excerpt+(excerpt.length<result.length?' [excerpt]':'')});
  }
  throw Error('Reached the eight-read limit.');
}
