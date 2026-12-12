import test from 'node:test';
import assert from 'node:assert/strict';
import {sourcePacket,readSources,duplicateReport} from './frontend/sources.ts';

test('keeps file order, duplicate names and Unicode without truncation', async () => {
  const files = ['Café', '東京'].map(body => new File([body], 'source.md'));
  assert.equal(sourcePacket(await readSources(files)), '# Local sources\n\n## [1] source.md\n\nCafé\n\n## [2] source.md\n\n東京');
});

test('rejects the whole selection for invalid input', async () => {
  const ok = new File(['sample'], 'sample.txt');
  for (const invalid of [new File(['x'], 'x.pdf'), new File([''], 'x.md'),
    new File([Uint8Array.of(255)], 'x.txt'), new File(['x\0'], 'x.txt'),
    new File(['a'.repeat(1000000)], 'long.md')])
    await assert.rejects(readSources([ok, invalid]));
  await assert.rejects(readSources(Array(9).fill(ok)));
});

test('evidence uses original line numbers and reports missing and omitted results', async () => {
  const sources = await readSources([new File(['intro\r\nAlpha.\rBravo'],'a.md'),new File(['Alpha'],'b.md'),new File(['alpha.\n'.repeat(21)],'c.txt')]);
  const result = sourcePacket(sources, 'alpha.');
  assert.match(result, /\[1:2\] Alpha\./);
  assert.match(result, /No matching lines/);
  assert.match(result, /Showing 20 of 21/);
  assert.doesNotMatch(result, /\[3:21\]/);
  assert.equal(sources[1].text, 'Alpha');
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
