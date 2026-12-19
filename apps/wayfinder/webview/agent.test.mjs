import test from 'node:test';
import assert from 'node:assert/strict';
import {plannerPrompt,proposedSteps} from './frontend/agent.ts';

test('agent proposals are bounded and never interpreted as slash commands',()=>{
  assert.throws(()=>plannerPrompt('  '));
  assert.ok(plannerPrompt('write a report').includes('write a report'));
  assert.deepEqual(proposedSteps('{"steps":[" draft ","review"]}'),['draft','review']);
  for(const steps of [[],['one'],['a','  /remember note'],['a','b\nc'],['a',{}],Array(9).fill('a'),['a','x'.repeat(24000)]]){
    assert.equal(proposedSteps(JSON.stringify({steps})),null);
  }
  assert.equal(proposedSteps('{"steps":["a","b"],"run":true}'),null);
});

import {filePrompt,parseActions} from './frontend/file-agent.ts';
test('file tools accept bounded action data and reject arbitrary operations',()=>{
  const valid={op:'read',path:'notes.txt',value:''};
  assert.ok(filePrompt('read notes.txt').includes('read notes.txt'));
  assert.deepEqual(parseActions(JSON.stringify({actions:[valid]})),[valid]);
  for(const actions of [[],Array(21).fill(valid),[{...valid,op:'shell'}],[{...valid,run:true}],[null]]){
    assert.equal(parseActions(JSON.stringify({actions})),null);
  }
});

import {investigate} from './frontend/file-agent.ts';
test('agent follows a text hit with a targeted line read',async()=>{
  const tools=[{op:'find_text',path:'notes.txt',value:'Due'},{op:'lines',path:'notes.txt',value:'58'}];
  const final=await investigate(async evidence=>evidence.length===2
    ? {answer:evidence[1].result} : {tool:tools[evidence.length]},
    async tool=>tool.op==='find_text'?'57: Due':'58: Friday',()=>false);
  assert.equal(final.answer,'58: Friday');
});
test('agent uses evidence, stops on writes and returns edits for review',async()=>{
  let reads=0;
  const read=async()=>{reads++;return 'evidence'};
  const tool={op:'read',path:'notes.txt',value:''};
  const write={op:'write',path:'report.md',value:'evidence'};
  const final=await investigate(async obs=>obs.length?{answer:obs[0].result,actions:[write]}:{tool},read,()=>false);
  assert.equal(final.answer,'evidence');
  assert.deepEqual(final.actions,[write]);
  await assert.rejects(investigate(async()=>({tool:write}),read,()=>false));
  await assert.rejects(investigate(async()=>({tool}),read,()=>true));
  assert.equal(reads,1);
  await assert.rejects(investigate(async()=>({tool}),read,()=>false),/repeated/);
});
