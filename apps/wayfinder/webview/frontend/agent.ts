export function plannerPrompt(goal:string){
  if(!goal.trim())throw Error('Describe a goal after /agent.');
  return [
    'Create an executable plan for a text-only assistant. Respond with JSON only, in the form {"steps":["instruction","instruction"]}.',
    'Use two to eight self-contained instructions, one line each. Include the goal in the first instruction. Later steps may use prior replies. End with verification and a final answer.',
    'Do not request tools, file changes, account access or external actions. State missing evidence in the final answer.',
    'Goal:',goal.trim()
  ].join('\n');
}

export function proposedSteps(reply:string):string[]|null{
  if(reply.length>30000)return null;
  try{
    const plan=JSON.parse(reply.trim().replace(/^```(?:json)?\s*/i,'').replace(/\s*```$/,''));
    if(!plan||Object.keys(plan).length!==1||!Array.isArray(plan.steps)||plan.steps.length<2||plan.steps.length>8)return null;
    if(plan.steps.some((step:unknown)=>typeof step!=='string'||!step.trim()||step.trimStart().startsWith('/')||/[\x00-\x1f\u2028\u2029]/.test(step)))return null;
    if(new TextEncoder().encode(plan.steps.join('\n')).length>23000)return null;
    return plan.steps.map((step:string)=>step.trim());
  }catch{return null;}
}
