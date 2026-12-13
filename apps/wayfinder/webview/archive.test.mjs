import test from 'node:test';
import assert from 'node:assert/strict';
import {seal,unlock} from './frontend/archive.ts';

test('encrypted recovery verifies password, integrity and document structure',async()=>{
  const record={id:'a'.repeat(32),documents:[{name:'Résumé',format:'md',text:'東京'}]};
  const password='test password 850';
  const data=await seal(record,password);
  assert.deepEqual(await unlock(data,password),record);
  await assert.rejects(unlock(data,'incorrect password'));
  await assert.rejects(unlock(data.slice(0,50)+(data[50]==='X'?'Y':'X')+data.slice(51),password));
  await assert.rejects(unlock(await seal({...record,documents:[]},password),password));
  await assert.rejects(unlock(data.slice(0,20),password));
});
