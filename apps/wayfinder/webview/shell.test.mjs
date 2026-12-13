// Run after npm run build. The bundled app talks only to this fixture.
import { chromium } from 'playwright-core';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFile } from 'node:fs/promises';

test('desktop shell recovers from a lock and preserves drafts across routes', async (t) => {
  const browser = await chromium.launch({ channel: 'msedge' });
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  page.setDefaultTimeout(4000);
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.route('**/*', async (route) => {
    const url = new URL(route.request().url());
    const files = { '/index.html': 'text/html', '/app.js': 'text/javascript', '/app.css': 'text/css' };
    if (url.host !== 'wayfinder.test' || !Object.hasOwn(files, url.pathname)) return route.abort();
    await route.fulfill({
      contentType: files[url.pathname],
      body: await readFile(new URL('./dist' + url.pathname, import.meta.url)),
    });
  });
  await page.addInitScript(() => {
    let locked = true;
    let rejectLayout = true;
    let home = [null, {id:'obsolete',visible:true}, ...Array(2).fill({id:'running',visible:true})];
    const workspace = { id: 'demo', name: 'Example', description: '', sections: [] };
    window.__TAURI_INTERNALS__ = {
      async invoke(command, args) {
        if (command === 'workflow') return { revision: 3 };
        if (command === 'control_workflow') {
          window.lastAction = args.request;
          return;
        }
        if (command === 'snapshot') {
          if (locked) {
            locked = false;
            throw Error('Another instance holds the workspace');
          }
          return {
            active: 'demo',
            workspaces: [workspace],
            projects: [],
            chats: [],
            tasks: [{ id: 'flow-demo', title: 'Review notes', state: 'needs_attention', recorded: null }],
            events: [],
            globalEvents: [],
            providers: [{ id: 'ollama', name: 'Ollama' }],
            connections: [],
            library: [],
            preferences: {home},
          };
        }
        if (command === 'resources') return [];
        if (command === 'workspace_command') return { workspaces: [workspace], detail: null };
        if (command === 'library_command') return { listing: null };
        if (command === 'preference') {
          if (args.key === 'home') {
            if (rejectLayout) {
              rejectLayout = false;
              throw Error('Layout save failed');
            }
            home = args.value;
          }
          return;
        }
        throw Error('Unexpected IPC: ' + command);
      },
    };
  });
  const button = (name) => page.getByRole('button', { name, exact: true });
  const visit = async (name) => {
    await page.locator('aside.sidebar').getByRole('button', { name, exact: true }).click();
    assert.equal(await page.locator('main').getAttribute('aria-label'), name);
    assert.deepEqual(errors, []);
  };
  await page.goto('https://wayfinder.test/index.html');
  await button('Retry').click();
  await page.locator('.card').first().waitFor();
  await button('Customize Home').click();
  const running = page.getByRole('checkbox', {name:'Running Tasks'});
  assert.equal(await running.count(),1);
  await running.click();
  await page.getByText(/Layout save failed/).waitFor();
  assert.equal(await running.isChecked(),true);
  await running.click();
  await page.locator('.choice-row input:not(:checked)').first().waitFor();
  await button('Back to Home').click();
  assert.equal(await page.locator('.card h3').getByText('Running Tasks').count(),0);
  await button('Customize Home').click();
  await button('Reset layout').click();
  await page.locator('.choice-row input:not(:checked)').waitFor({state:'detached'});
  await button('Back to Home').click();
  await page.locator('.card h3').getByText('Running Tasks').waitFor();
  await visit('Chats');
  const draft = page.getByLabel('Message', { exact: true });
  await draft.pressSequentially('Keep this text');
  assert.equal(await draft.inputValue(), 'Keep this text');
  await visit('Activity');
  await visit('Chats');
  assert.equal(await draft.inputValue(), 'Keep this text');
  await button('Quick Chat').click();
  await page.keyboard.press('Escape');
  await page.locator('.quick-chat-widget').waitFor({ state: 'detached' });
  await button('Select model').click();
  const search = page.getByLabel('Search models', { exact: true }).first();
  await search.fill('no-such-model');
  await page.getByText('No saved models match this search.').waitFor();
  await search.fill('nemotron');
  assert.equal(await page.locator('.model-row').count(), 1);
  await button('Back to chat').click();
  await page.locator('.composer input[type=file]').setInputFiles({
    name: 'notes.txt',
    mimeType: 'text/plain',
    buffer: Buffer.from('Disposable source'),
  });
  const dialog = page.getByRole('dialog');
  await dialog.waitFor();
  const title = dialog.getByLabel('Document name');
  await title.fill('Draft');
  await title.pressSequentially(' title');
  assert.equal(await title.inputValue(), 'Draft title');
  await dialog.getByRole('button', { name: 'Add to draft' }).click();
  assert.match(await draft.inputValue(), /Keep this text[\s\S]*Disposable source/);
  await page.setViewportSize({ width: 700, height: 520 });
  for (const name of [
    'Library',
    'Files',
    'Browser Sessions',
    'Automations',
    'Connections',
    'Security',
    'Settings',
    'Home',
  ])
    await visit(name);
  await visit('Automations');
  await page.locator('input[name=due]').fill('2030-01-01T10:00');
  await button('Schedule review').click();
  await page.getByText(/Review scheduled for/).waitFor();
  const action = await page.evaluate(() => window.lastAction);
  assert.equal(action.action, 'schedule');
  assert.equal(action.allow_remote, false);
  assert.equal(action.revision, 3);
  await button('Resources — Agents, Skills & Tools').click();
  await visit('Tools');
  const source = page.getByLabel('Source text');
  await source.fill('z\na\nz');
  await button('Remove duplicate lines').click();
  await button('Sort lines').click();
  assert.equal(await source.inputValue(), 'a\nz');
  await page.getByText('2 words · 3 characters').waitFor();
  await button('New workspace').click();
  const name = page.getByLabel('Workspace name', { exact: true });
  await name.pressSequentially('Second workspace');
  assert.equal(await name.inputValue(), 'Second workspace');
  assert.deepEqual(errors, []);
});
