import test from 'node:test';
import assert from 'node:assert/strict';
import {sourcePacket,readSources,duplicateReport} from './frontend/sources.ts';

test('keeps file order, duplicate names and Unicode without truncation', async () => {
  const files = ['Café', '東京'].map(body => new File([body], 'source.md'));
  assert.equal(sourcePacket(await readSources(files)), '# Local sources\n\n## [1] source.md\n\nCafé\n\n## [2] source.md\n\n東京');
});

test('mixed selections retain original file references across every report', async ()=>{
  const bad=new File([Uint8Array.of(255)],'broken.txt');
  const good=new File(['valid line'],'good.md');
  const batch=await readSources([bad,good,new File([''],'empty.txt'),good]);
  assert.deepEqual(batch.skipped.map(f=>f.position),[1,3]);
  for(const report of [sourcePacket(batch),sourcePacket(batch,'line'),duplicateReport(batch)]){
    assert.match(report,/\[1\] broken.txt .*Invalid UTF-8/);
    assert.match(report,/\[3\] empty.txt .*Empty file/);
    assert.match(report,/\[4\] good.md/);
  }
  assert.match(sourcePacket(batch,'line'),/\[2:1\] valid line/);
  assert.match(duplicateReport(batch),/Matches source \[2\]/);
});

test('no output for invalid selections or over-limit batches',async()=>{
  const denied={name:'a.txt',size:1,arrayBuffer:async()=>{throw Error('private path')}};
  await assert.rejects(readSources([denied,new File(['x'],'b.pdf'),new File(['x\0'],'c.md')]),e=>
    /a.txt.*Could not open.*b.pdf.*Unsupported.*c.md.*binary/.test(e.message)&&!e.message.includes('private path'));
  await assert.rejects(readSources(Array(9).fill(denied)),/eight/);
  await assert.rejects(readSources([new File(['x'.repeat(1000001)],'big.md')]),/1 MB/);
});

test('evidence uses original line numbers and reports missing and omitted results', async () => {
  const sources = await readSources([new File(['intro\r\nAlpha.\rBravo'],'a.md'),new File(['Alpha'],'b.md'),new File(['alpha.\n'.repeat(21)],'c.txt')]);
  const result = sourcePacket(sources, 'alpha.');
  assert.match(result, /\[1:2\] Alpha\./);
  assert.match(result, /No matching lines/);
  assert.match(result, /Showing 20 of 21/);
  assert.doesNotMatch(result, /\[3:21\]/);
  assert.equal(sources.sources[1].text, 'Alpha');
  assert.match(result,/SHA-256 [0-9a-f]{64}/);
  assert.doesNotMatch(result,/undefined/);
});

test('detects renamed duplicates but distinguishes different bytes and Unicode BOM', async ()=>{
  const files=[new File(['abc'],'a.txt'),new File(['abc'],'b.txt'),new File(['def'],'a.txt'),new File(['\ufeffabc'],'bom.txt')];
  const report=duplicateReport(await readSources(files));
  assert.match(report,/4 files checked · 1 duplicate copy/);
  assert.match(report,/b.txt\n\nMatches source \[1\]/);
  assert.match(report,/ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad/);
});

test('web evidence retains origin, timestamp and digest across filtering',async()=>{
  const batch=await readSources([new File(['first\nsecond'],'example.org.txt')]);
  batch.sources[0].url='https://example.org/docs';
  for(const text of [sourcePacket(batch),sourcePacket(batch,'second')]){
    assert.ok(text.includes(batch.sources[0].url));
    assert.ok(text.includes(batch.sources[0].hash));
    assert.ok(text.includes(batch.sources[0].readAt));
  }
});
