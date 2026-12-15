// Run: node --test tools/tests/test_ai_install.mjs   (CHROME_BIN can point at the Chrome app)
// The «dove installare» window of the AI install (#211, Doop board 04) in a real browser: the card button opens it,
// scope and programs decide what the Rust command receives, install/remove/undo/open go through the registered commands,
// the empty states say their reason, Esc closes and returns focus. The Rust side is mocked here; its own writes are
// proved by the crate tests and the live Linux proof. The page is the generator's AI-active fixture (the shipped bar
// keeps AI «coming soon» until Pampa turns it on): same harness as test_sezioni_ai.mjs.
import {readFileSync, writeFileSync, mkdirSync, mkdtempSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const read = path => JSON.parse(readFileSync(join(root, path), 'utf8'));
const apps = read('crates/core/curated.json');
const ai = read('crates/core/ai.json');
const programs = read('crates/core/ai-programmi.json').programs;
const categories = read('crates/core/ai-categorie.json').categories;
const installSpecs = new Map(read('crates/core/ai-install.json').entries.map(entry => [entry.id, entry]));
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf'};

// The mocked native side: what the window can ask, and what it remembers.
const CHOSEN = '/tmp/progetto-di-prova';
let found = new Set(['claude-code', 'cursor']);
let lifecycle = true;
let records = [];
let installErrors = [];
let calls = [];
let repoBehind = false;
let repoNoHash = false;
let repoGone = false;
let updateKeepsOld = false;
let updateNotes = [];
let slowRemove = false;
let updateStatesFail = false;
let removeError = null;
const PIN = {tag: 'v1.2.3', sha256: 'ab'.repeat(32)};
const OLD_TAG = 'v1.0.0';
const entryById = id => ai.entries.find(entry => entry.id === id);
const mcpEntry = ai.entries.find(entry => entry.kind === 'mcp' && installSpecs.has(entry.id));
const skillEntry = ai.entries.find(entry => entry.kind === 'skill' && installSpecs.has(entry.id));
const repoEntry = ai.entries.find(entry => entry.kind === 'repo' && installSpecs.has(entry.id));
const toolViews = entry => programs.filter(program => ['claude-code', 'codex', 'cursor', 'vscode'].includes(program.id)
    && entry.compatible.some(compatible => compatible.program === program.id))
  .map(program => ({
    id: program.id, name: program.name, found: found.has(program.id),
    state: records.some(record => record.entry === entry.id && record.tool === program.id && record.live === 'installed') ? 'installed' : 'not_installed',
    file: entry.kind === 'skill' ? `.${program.id === 'claude-code' ? 'claude' : program.id}/skills` : program.id === 'claude-code' ? '.mcp.json' : `.${program.id}/mcp.json`,
  }));
function invoke(cmd, args) {
  calls.push({cmd, args});
  // Match the native boundary: an unchosen folder is null, never a relative empty path.
  if (['ai_install_overview', 'ai_install', 'ai_remove', 'ai_undo'].includes(cmd) && args.project === '')
    return {__error: 'the project folder must be an absolute path'};
  if (cmd === 'catalog_snapshot') return apps;
  if (cmd === 'ai_snapshot') return {checked_on: ai.checked_on, entries: ai.entries, programs, categories};
  if (cmd === 'native_snapshot') return {lifecycle_enabled: lifecycle, platform: {os: 'Linux'}, inventory: {apps: [], results: {}, updated_at: 0},
    release_assets: {}, pending: null, offer_open_after_install: false, progress: {}, favorites: [], verified_installs: [],
    install_checks_pending: [], open_for_update: false, quitting_for_update: false};
  if (cmd === 'set_favorite') return [];
  if (cmd === 'discovery_data') return {intents: [], work: {kits: [], rankings: [], confirmed: {checked_on: ai.checked_on, rows: []}}};
  if (cmd === 'ai_install_states') return Object.fromEntries([...installSpecs.keys()].map(id => [id, records.some(record => record.entry === id && record.live === 'installed')]));
  if (cmd === 'ai_install_overview') {
    const entry = entryById(args.entryId);
    const spec = installSpecs.get(args.entryId);
    return {entry: entry.id, name: entry.name, kind: entry.kind, repo: entry.repo, installable: Boolean(spec),
      pin: entry.id === repoEntry.id ? PIN : null,
      env: spec?.mcp?.env ?? [], tools: toolViews(entry),
      recorded: records.filter(record => record.entry === args.entryId).map(record => ({...record})),
      lifecycle_enabled: lifecycle, isolated_profile: false, project_ok: args.project ? true : null};
  }
  if (cmd === 'ai_install') {
    const entry = entryById(args.entryId);
    const installed = [];
    if (!installErrors.length) {
      const tools = entry.kind === 'repo' ? [null] : args.tools;
      for (const tool of tools) {
        const record = {entry: args.entryId, kind: entry.kind, tool, scope: args.scope, project: args.project,
          path: entry.kind === 'repo' ? `${args.project}/${entry.repo.split('/').pop()}` : tool === 'claude-code' ? (args.scope === 'global' ? '~/.claude.json' : `${args.project}/.mcp.json`) : `${args.project || '~'}/.claude/skills/${entry.id.split('--').pop()}`,
          live: 'installed'};
        if (entry.kind === 'repo') Object.assign(record,
        repoBehind ? {tag: OLD_TAG, sha256: 'cd'.repeat(32), update: true}
        : repoNoHash ? {tag: OLD_TAG, sha256: null, update: false}
        : repoGone ? {tag: PIN.tag, sha256: PIN.sha256, update: false, live: 'gone'}
        : {tag: PIN.tag, sha256: PIN.sha256, update: false});
        records.push(record);
        installed.push(record);
      }
    }
    return {installed, removed: [], errors: installErrors};
  }
  if (cmd === 'ai_remove') {
    if (removeError) return {__error: removeError};
    const before = records.length;
    records = records.filter(record => !(record.entry === args.entryId && record.tool === args.tool && record.scope === args.scope && record.project === args.project));
    return {installed: [], removed: Array(before - records.length).fill({}), errors: []};
  }
  if (cmd === 'ai_update_states') {
    if (updateStatesFail) return {__error: 'the records file cannot be read'};
    return Object.fromEntries(records.filter(record => record.update).map(record => [record.entry, true]));
  }
  if (cmd === 'ai_update') {
    for (const record of records.filter(record => record.entry === args.entryId)) Object.assign(record, {tag: PIN.tag, sha256: PIN.sha256, update: false});
    if (updateKeepsOld) return {installed: [], removed: [], errors: [],
      state: `completed: updated ${args.entryId} to ${PIN.tag}; the previous version could not be deleted completely, and what is left of it is in /tmp/.shiftanything-old-1`,
      notes: updateNotes};
    return {installed: [], removed: [], errors: []};
  }
  if (cmd === 'ai_undo') return null;
  if (cmd === 'ai_choose_folder') return CHOSEN;
  if (cmd === 'ai_open_folder') return null;
  return null;
}
let fixture = null;
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd, args} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      const out = invoke(cmd, args || {});
      const payload = JSON.stringify(out?.__error ? {error: out.__error} : {ok: out});
      // A slow Elimina, so the test can read the button while it works.
      if (slowRemove && cmd === 'ai_remove') { setTimeout(() => response.end(payload), 800); return; }
      response.end(payload);
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(fixture && (path === 'it-ai.html' || path === 'en-ai.html') ? join(fixture, path) : join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});

let browser, profile, debugPort;
async function openPage(language, width = 1440, keepStorage = false) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  const shim = (keepStorage ? '' : "try{localStorage.clear()}catch{};") + "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Network.enable');
  await send('Network.setCacheDisabled', {cacheDisabled: true});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}-ai.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  // Allow the full catalog to load while Cargo competes for resources.
  await waitFor(async () => {
    assert.equal(await run("document.readyState === 'complete' && !!document.querySelector('.ai-install-dialog') && !!document.querySelector('[data-catalog-info]') && !!document.querySelector('[data-section-tab=ai]') && !!document.querySelector('.cell[data-section=ai] [data-ai-install]')"), true);
  }, {timeout: 180000});
  await run(`document.querySelector('[data-section-tab="ai"]').click()`);
  await waitFor(async () => {
    assert.equal(await run("document.querySelector('.app').dataset.section"), 'ai');
    assert.equal(await run("document.querySelector('[data-section-tab=ai]').getAttribute('aria-current')"), 'page');
  });
  return {run, send, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}
// With AI_CAPTURES=<folder> the window is also saved as a PNG, for the reader of the PR.
const shoot = async (page, name) => {
  if (!process.env.AI_CAPTURES) return;
  mkdirSync(process.env.AI_CAPTURES, {recursive: true});
  const shot = await page.send('Page.captureScreenshot', {format: 'png'});
  writeFileSync(join(process.env.AI_CAPTURES, `${name}.png`), Buffer.from(shot.result.data, 'base64'));
};
const click = selector => `document.querySelector(${JSON.stringify(selector)}).click()`;
const cardButton = id => `.cell[data-section="ai"][data-app="${id}"] [data-ai-install]`;
const dialogState = `(() => { const d = document.querySelector('.ai-install-dialog'); const visible = e => e.getClientRects().length > 0; return {
  open: d.open, title: d.querySelector('#ai-install-title').textContent,
  error: d.querySelector('.ai-install-error').hidden ? null : d.querySelector('.ai-install-error').textContent,
  scope: d.querySelector('input[name="ai-scope"]:checked')?.value ?? null,
  scopeVisible: visible(d.querySelector('.ai-install-scope')) && [...d.querySelectorAll('.ai-install-scope label')].some(visible),
  folderVisible: visible(d.querySelector('.ai-install-folder')),
  path: d.querySelector('.ai-install-path').value,
  tools: [...d.querySelectorAll('input[data-ai-tool]')].map(i => ({id: i.dataset.aiTool, checked: i.checked, disabled: i.disabled})),
  noPrograms: d.querySelector('.ai-install-noprograms').hidden ? null : d.querySelector('.ai-install-noprograms').textContent,
  summary: d.querySelector('[data-ai-summary]').textContent,
  env: d.querySelector('.ai-install-env').hidden ? null : d.querySelector('.ai-install-env').textContent,
  confirm: {text: d.querySelector('[data-ai-confirm]').textContent, disabled: d.querySelector('[data-ai-confirm]').disabled, title: d.querySelector('[data-ai-confirm]').title},
  status: document.querySelector('.status > span').textContent,
  records: [...d.querySelectorAll('.ai-install-record')].map(r => ({text: r.querySelector('span').textContent, buttons: [...r.querySelectorAll('button')].map(b => ({text: b.textContent, disabled: b.disabled}))})),
}; })()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'ai-install-'));
  fixture = mkdtempSync(join(root, 'target', 'ai-install-fixture-'));
  const generate = spawnSync('python3', ['-c', `
import pathlib, sys
sys.path.insert(0, 'tools')
import sezioni_tauri
sezioni_tauri.SEZIONI = tuple((i, n, True) if i == 'ai' else (i, n, a) for i, n, a in sezioni_tauri.SEZIONI)
app, ai, programmi = sezioni_tauri.carica()
out = pathlib.Path(sys.argv[1])
for lingua in ('it', 'en'):
    pagina = (sezioni_tauri.FRONTEND / f'{lingua}.html').read_text(encoding='utf-8')
    (out / f'{lingua}-ai.html').write_text(sezioni_tauri.apply(pagina, lingua, app, ai, programmi), encoding='utf-8')
`, fixture], {cwd: root, encoding: 'utf8'});
  if (generate.status !== 0) throw new Error('fixture AI attiva: ' + generate.stderr);
  debugPort = 9400 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {detached: true, stdio: 'ignore'});
  let pronto = false;
  for (let i = 0; i < 240 && !pronto; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); pronto = true; } catch { await sleep(250); } }
  if (!pronto) throw new Error('DevTools non parte entro 60 s');
});
test.after(async () => {
  server.close();
  await closeChromeProfile(browser, profile, fixture);
});
if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';
const reset = () => { repoBehind = false; repoNoHash = false; repoGone = false; updateKeepsOld = false; updateNotes = []; slowRemove = false; updateStatesFail = false; removeError = null; found = new Set(['claude-code', 'cursor']); lifecycle = true; records = []; installErrors = []; calls = []; };

for (const language of ['it', 'en']) {
  const words = language === 'it'
    ? {install: 'Installa', installed: 'Installato · Gestisci', global: 'Installa globale', choose: 'Scegli una cartella', noPrograms: 'Installa prima uno di questi programmi', remove: 'Rimuovi', undo: 'Annulla ultima scrittura', open: 'Apri', readOnly: 'Prova di sola lettura',
      update: 'Aggiorna', updated: 'Aggiornato', erase: 'Elimina', removing: 'Eliminazione in corso…', updateManage: 'Aggiorna · Gestisci', unverified: 'Codice non verificato da noi', replaced: 'l’aggiornamento rifiuta', tag: 'al tag', cancel: 'Annulla',
      deleteWarn: 'tutto quello che contiene', statesFailed: 'Non si possono leggere gli aggiornamenti disponibili', nothingToRemove: 'Niente da togliere: il programma non ha installato nulla qui'}
    : {install: 'Install', installed: 'Installed · Manage', global: 'Install globally', choose: 'Choose a folder', noPrograms: 'Install one of these apps first', remove: 'Remove', undo: 'Undo last write', open: 'Open', readOnly: 'Read-only proof',
      update: 'Update', updated: 'Up to date', erase: 'Delete', removing: 'Deleting…', updateManage: 'Update · Manage', unverified: 'Code not verified by us', replaced: 'the update refuses', tag: 'at tag', cancel: 'Cancel',
      deleteWarn: 'everything inside it', statesFailed: 'Available updates cannot be read', nothingToRemove: 'Nothing to remove: the launcher installed nothing here'};

  test(`${language}: Installa apre la finestra, sceglie progetto e programmi, installa e diventa Gestisci`, {skip, timeout: 900000}, async () => {
    reset();
    const page = await openPage(language);
    try {
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.ok(state.title.includes(mcpEntry.name), state.title);
        assert.equal(state.scope, 'project');
        assert.equal(state.folderVisible, true);
        // i programmi trovati sono scelti, gli altri restano visibili ma spenti con «Non trovato»
        assert.deepEqual(state.tools.map(tool => [tool.id, tool.checked, tool.disabled]),
          [['claude-code', true, false], ['codex', false, true], ['cursor', true, false], ['vscode', false, true]]);
        assert.ok(state.summary.includes('.mcp.json'), state.summary);
        assert.equal(state.confirm.disabled, true, 'senza cartella non si installa');
        assert.equal(state.confirm.title, words.choose);
      });
      // «Scegli cartella» chiede al comando nativo e abilita Installa
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.path, CHOSEN);
        assert.equal(state.confirm.disabled, false);
        assert.ok(state.confirm.text.includes(CHOSEN.split('/').pop()), state.confirm.text);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const install = calls.filter(call => call.cmd === 'ai_install');
        assert.equal(install.length, 1);
        assert.deepEqual(install[0].args, {entryId: mcpEntry.id, scope: 'project', project: CHOSEN, tools: ['claude-code', 'cursor']});
        const state = await page.run(dialogState);
        assert.equal(state.open, false, 'una installazione pulita chiude la finestra');
        const button = await page.run(`(() => { const b = document.querySelector(${JSON.stringify(cardButton(mcpEntry.id))}); return {text: b.textContent, installed: b.classList.contains('ai-installed'), label: b.getAttribute('aria-label')}; })()`);
        assert.equal(button.text, words.installed);
        assert.equal(button.installed, true);
        assert.ok(button.label.startsWith(words.installed), button.label);
      });
      // Gestisci: la finestra mostra il record con Rimuovi e Annulla; Rimuovi toglie e il tasto torna Installa
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.records.length, 2);
        assert.ok(state.records[0].text.includes(CHOSEN));
        assert.deepEqual(state.records[0].buttons.map(b => b.text), [words.remove, words.undo]);
      });
      await page.run(click('.ai-install-record button'));
      await waitFor(async () => {
        const remove = calls.filter(call => call.cmd === 'ai_remove');
        assert.equal(remove.length, 1);
        assert.equal(remove[0].args.entryId, mcpEntry.id);
        // un programma resta installato: il tasto dice ancora Gestisci; via anche quello, torna Installa
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(cardButton(mcpEntry.id))}).textContent`), words.installed);
        assert.equal((await page.run(dialogState)).records.length, 1);
        assert.equal((await page.run(dialogState)).confirm.disabled, false);
      });
      await page.run(click('.ai-install-record button'));
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_remove').length, 2);
        assert.equal((await page.run(dialogState)).records.length, 0);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(cardButton(mcpEntry.id))}).textContent`), words.install);
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: globale, skill e repo: la finestra dice cosa scrive e dove`, {skip, timeout: 900000}, async () => {
    reset();
    const page = await openPage(language);
    try {
      // globale: niente cartella, il tasto dice «Installa globale»
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, true);
      });
      await page.run(`document.querySelector('.ai-install-dialog input[name="ai-scope"][value="global"]').click()`);
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.scope, 'global');
        assert.equal(state.folderVisible, false);
        assert.equal(state.confirm.disabled, false);
        assert.equal(state.confirm.text, words.global);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_install').length, 1);
        assert.deepEqual(calls.filter(call => call.cmd === 'ai_install').at(-1).args, {entryId: mcpEntry.id, scope: 'global', project: null, tools: ['claude-code', 'cursor']});
        assert.equal((await page.run(dialogState)).open, false);
      });
      // skill: il riepilogo parla di cartelle skill, non di configurazioni
      await page.run(click(cardButton(skillEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.ok(state.summary.includes('skills'), state.summary);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, false);
      });
      // repo: niente scelta di programmi né globale, solo la cartella; dopo l'installazione «Apri»
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.scopeVisible, false);
        assert.equal(state.folderVisible, true);
        assert.equal(state.tools.length, 0);
        assert.ok(state.summary.includes(repoEntry.repo), state.summary);
      });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).path, CHOSEN);
        assert.equal((await page.run(dialogState)).confirm.disabled, false);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const repoInstall = calls.filter(call => call.cmd === 'ai_install' && call.args.entryId === repoEntry.id);
        assert.equal(repoInstall.length, 1);
        assert.equal(repoInstall[0].args.scope, 'project');
        assert.equal((await page.run(dialogState)).open, false);
      });
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.records.length, 1);
        assert.deepEqual(state.records[0].buttons.map(b => b.text), [words.open, words.updated, words.erase]);
      });
      await page.run(click('.ai-install-record button'));
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_open_folder').length, 1);
        assert.equal((await page.run(dialogState)).confirm.disabled, false);
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: stati vuoti, sola lettura, errore parziale, Esc e finestra stretta`, {skip, timeout: 900000}, async () => {
    reset();
    const page = await openPage(language);
    try {
      // nessun programma trovato: le caselle restano visibili e spente, il motivo è scritto, Installa è spento
      found = new Set();
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.ok(state.tools.every(tool => tool.disabled && !tool.checked));
        assert.equal(state.noPrograms, words.noPrograms);
        assert.equal(state.confirm.disabled, true);
        assert.equal(state.confirm.title, words.noPrograms);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, false);
      });
      // sola lettura: il motivo è sul tasto
      found = new Set(['claude-code']);
      lifecycle = false;
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.confirm.disabled, true);
        assert.equal(state.open, true);
        assert.equal(state.confirm.title, words.readOnly);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, false);
      });
      lifecycle = true;
      // errore parziale: la finestra resta aperta e lo dice nel riquadro role=alert
      installErrors = ['Codex: the configuration is not valid JSON; it is left unchanged'];
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, true);
        assert.ok((await page.run(dialogState)).title.includes(mcpEntry.name));
      });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).path, CHOSEN);
        assert.equal((await page.run(dialogState)).confirm.disabled, false);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.notEqual(state.error, null);
        assert.ok(state.error.includes('Codex'), state.error);
        assert.equal(await page.run(`document.querySelector('.ai-install-error').getAttribute('role')`), 'alert');
      });
      // Esc chiude e il fuoco torna al tasto della scheda
      await page.send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27});
      await page.send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27});
      await waitFor(async () => {
        assert.equal(await page.run(dialogState).then(s => s.open), false);
        assert.equal(await page.run(`document.activeElement === document.querySelector(${JSON.stringify(cardButton(mcpEntry.id))})`), true);
      });
      // finestra stretta: la finestra di dialogo entra, niente scorre di lato
      await page.send('Emulation.setDeviceMetricsOverride', {width: 900, height: 1000, deviceScaleFactor: 1, mobile: false});
      await waitFor(async () => {
        assert.equal(await page.run('innerWidth'), 900, 'la finestra ha la larghezza richiesta');
      });
      await page.run(click(cardButton(mcpEntry.id)));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).open, true);
        assert.equal(await page.run('innerWidth'), 900);
        const layout = await page.run(`(() => { const r = document.querySelector('.ai-install-dialog').getBoundingClientRect(); return {
          inside: r.left >= 0 && r.right <= innerWidth, scroll: document.documentElement.scrollWidth <= innerWidth}; })()`);
        assert.equal(layout.inside, true);
        assert.equal(layout.scroll, true);
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: conferma con tag e hash, avviso «non verificato», cartella ricordata dopo il riavvio`, {skip, timeout: 900000}, async () => {
    reset();
    let page = await openPage(language);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.path, '', 'prima volta: nessuna cartella ricordata');
        assert.ok(state.summary.includes(`${words.tag} ${PIN.tag}`), state.summary);
        assert.ok(state.summary.includes(PIN.sha256), 'la conferma mostra l’hash intero');
        assert.ok(state.summary.includes(words.unverified), state.summary);
      });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).path, CHOSEN); });
      await shoot(page, `ai-installa-repo-conferma-${language}`);
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
    } finally {
      await page.close();
    }
    // «riavvio»: una finestra nuova con la stessa memoria della pagina; la cartella è già lì e Installa è pronto
    page = await openPage(language, 1440, true);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.path, CHOSEN);
        assert.equal(state.confirm.disabled, false);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const install = calls.filter(call => call.cmd === 'ai_install' && call.args.entryId === repoEntry.id);
        assert.equal(install.length, 1);
        assert.equal(install[0].args.project, CHOSEN);
      });
    } finally {
      await page.close();
    }
    // senza la memoria di prima (profilo nuovo) la cartella non c'è: non si inventa
    page = await openPage(language);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).path, ''); });
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: «Aggiorna · Gestisci» sul tasto, conferma con l’avviso dei file sostituiti, Elimina`, {skip, timeout: 900000}, async () => {
    reset();
    repoBehind = true;
    const page = await openPage(language);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, true); });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).confirm.disabled, false); });
      await page.run(click('[data-ai-confirm]'));
      // il catalogo ha un tag più nuovo di quello installato: il tasto lo dice
      await waitFor(async () => {
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(cardButton(repoEntry.id))}).textContent`), words.updateManage);
      });
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.records.length, 1);
        assert.ok(state.records[0].text.includes(OLD_TAG), state.records[0].text);
        assert.deepEqual(state.records[0].buttons.map(b => [b.text, b.disabled]), [[words.open, false], [words.update, false], [words.erase, false]]);
      });
      await shoot(page, `ai-repo-gestisci-${language}`);
      // Aggiorna chiede prima: avviso dei file sostituiti, tag e hash nuovi; Annulla torna indietro senza scrivere
      await page.run(`document.querySelectorAll('.ai-install-record button')[1].click()`);
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.ok(state.summary.includes(words.replaced), state.summary);
        assert.ok(state.summary.includes(PIN.tag) && state.summary.includes(PIN.sha256), state.summary);
        assert.ok(state.summary.includes(words.unverified), state.summary);
        assert.ok(state.confirm.text.startsWith(words.update), state.confirm.text);
        assert.equal(state.confirm.disabled, false);
        assert.equal(await page.run(`document.querySelector('.ai-install-recorded').hidden`), true);
      });
      await shoot(page, `ai-repo-aggiorna-conferma-${language}`);
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true, 'Annulla nella conferma non chiude la finestra');
        assert.equal(state.records.length, 1);
      });
      assert.equal(calls.filter(call => call.cmd === 'ai_update').length, 0);
      await page.run(`document.querySelectorAll('.ai-install-record button')[1].click()`);
      await waitFor(async () => { assert.ok((await page.run(dialogState)).summary.includes(words.replaced)); });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const update = calls.filter(call => call.cmd === 'ai_update');
        assert.equal(update.length, 1);
        assert.deepEqual(update[0].args, {entryId: repoEntry.id, project: CHOSEN});
        const state = await page.run(dialogState);
        assert.ok(state.records[0].text.includes(PIN.tag), state.records[0].text);
        assert.deepEqual(state.records[0].buttons.map(b => [b.text, b.disabled]), [[words.open, false], [words.updated, true], [words.erase, false]]);
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(cardButton(repoEntry.id))}).textContent`), words.installed);
      });
      // Elimina chiede conferma come Aggiorna: la domanda nomina la cartella e dice che
      // tutto dentro viene cancellato, Annulla non toglie nulla
      await page.run(`document.querySelectorAll('.ai-install-record button')[2].click()`);
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.ok(state.summary.includes(words.erase), state.summary);
        assert.ok(state.summary.includes(CHOSEN), state.summary);
        assert.ok(state.summary.includes(words.deleteWarn), state.summary);
        assert.equal(state.confirm.text, words.erase);
        assert.equal(state.confirm.disabled, false);
        assert.equal(await page.run(`document.querySelector('.ai-install-recorded').hidden`), true);
      });
      assert.equal(calls.filter(call => call.cmd === 'ai_remove').length, 0, 'la conferma chiede prima di togliere');
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true, 'Annulla nella conferma non chiude la finestra');
        assert.equal(state.records.length, 1);
      });
      assert.equal(calls.filter(call => call.cmd === 'ai_remove').length, 0);
      await page.run(`document.querySelectorAll('.ai-install-record button')[2].click()`);
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.ok(state.summary.includes(words.erase), state.summary);
        assert.ok(state.summary.includes(words.deleteWarn), state.summary);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const remove = calls.filter(call => call.cmd === 'ai_remove');
        assert.equal(remove.length, 1);
        assert.deepEqual(remove[0].args, {entryId: repoEntry.id, tool: null, scope: 'project', project: CHOSEN});
        assert.equal((await page.run(dialogState)).records.length, 0);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => {
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(cardButton(repoEntry.id))}).textContent`), words.install);
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: Aggiorna spento senza hash e con cartella sparita, stato vero con note, Elimina che si dice`, {skip, timeout: 900000}, async () => {
    reset();
    repoNoHash = true;
    const page = await openPage(language);
    try {
      // Installa una clone 0.28/0.29: il marcatore non ha hash, quindi niente «Aggiorna».
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, true); });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).confirm.disabled, false); });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_install' && call.args.entryId === repoEntry.id).length, 1);
      });
      // Una installazione pulita chiude la finestra: si riapre solo dopo.
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, false); });
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.records.length, 1);
        // Senza hash il tasto non dice «Aggiornato» e non si preme.
        assert.deepEqual(state.records[0].buttons.map(b => [b.text, b.disabled]), [[words.open, false], [words.update, true], [words.erase, false]]);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, false); });
      // Cartella sparita: il tasto non dice «Aggiornato» accanto a «Non più presente».
      records[0].live = 'gone';
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.deepEqual(state.records[0].buttons.map(b => [b.text, b.disabled]), [[words.open, true], [words.update, true], [words.erase, false]]);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, false); });
      // Il catalogo ha un tag più nuovo: Aggiorna si preme, e lo stato vero resta nella barra.
      records[0].live = 'installed';
      Object.assign(records[0], {tag: OLD_TAG, sha256: 'cd'.repeat(32), update: true});
      updateKeepsOld = true;
      updateNotes = ['the new copy is in /tmp/progetto/repo-2'];
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        // Texts AND enabled state: the stale paint has the same texts with Aggiorna off.
        assert.deepEqual(state.records[0].buttons.map(b => [b.text, b.disabled]), [[words.open, false], [words.update, false], [words.erase, false]]);
      });
      await page.run(`document.querySelectorAll('.ai-install-record button')[1].click()`);
      await waitFor(async () => { assert.ok((await page.run(dialogState)).summary.includes(words.replaced)); });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_update').length, 1);
        // The dialog keeps the backend's own verdict: where the kept old folder is,
        // and its notes — never a plain «aggiornato».
        const state = await page.run(dialogState);
        assert.ok(state.summary.includes('could not be deleted completely'), state.summary);
        assert.ok(state.summary.includes('/tmp/progetto/repo-2'), state.summary);
      });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, false); });
      // Elimina lenta: mentre toglie, il tasto dice che sta eliminando.
      updateKeepsOld = false;
      slowRemove = true;
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).records.length, 1); });
      await page.run(`document.querySelectorAll('.ai-install-record button')[2].click()`);
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.ok(state.summary.includes(words.deleteWarn), state.summary);
        assert.ok(state.summary.includes(CHOSEN), state.summary);
      });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        assert.equal((await page.run(dialogState)).confirm.text, words.removing);
      });
      await waitFor(async () => {
        assert.equal(calls.filter(call => call.cmd === 'ai_remove').length, 1);
        assert.equal((await page.run(dialogState)).records.length, 0);
      });
      slowRemove = false;
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: la cartella ricordata si dimentica e "~" non si salva`, {skip, timeout: 900000}, async () => {
    reset();
    let page = await openPage(language);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, true); });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).path, CHOSEN); });
      // Svuotare il campo dimentica la cartella: alla finestra dopo non c'è.
      await page.run(`{ document.querySelector('.ai-install-path').value = ''; document.querySelector('.ai-install-path').dispatchEvent(new Event('change')); }`);
      await waitFor(async () => { assert.equal(await page.run(`window.localStorage.getItem('shiftanything.ai.project')`), null); });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
    } finally {
      await page.close();
    }
    page = await openPage(language, 1440, true);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.path, '', 'dimenticata: la finestra nuova non propone cartelle');
      });
      // `~` non è una cartella e non si salva: alla finestra dopo non c'è.
      await page.run(`{ document.querySelector('.ai-install-path').value = '~'; document.querySelector('.ai-install-path').dispatchEvent(new Event('change')); }`);
      await waitFor(async () => { assert.equal(await page.run(`window.localStorage.getItem('shiftanything.ai.project')`), null); });
      await page.run(click('.ai-install-dialog [data-ai-cancel]'));
    } finally {
      await page.close();
    }
    page = await openPage(language, 1440, true);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(state.open, true);
        assert.equal(state.path, '', '`~` non si è salvato');
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: se gli aggiornamenti non si leggono, la barra lo dice`, {skip, timeout: 900000}, async () => {
    reset();
    updateStatesFail = true;
    const page = await openPage(language);
    try {
      await waitFor(async () => {
        assert.ok((await page.run(dialogState)).status.includes(words.statesFailed), (await page.run(dialogState)).status);
      });
    } finally {
      await page.close();
    }
  });

  test(`${language}: Repo: un errore del backend in Elimina arriva in barra tradotto`, {skip, timeout: 900000}, async () => {
    reset();
    const page = await openPage(language);
    try {
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, true); });
      await page.run(click('.ai-install-choose'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).confirm.disabled, false); });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).open, false); });
      removeError = 'nothing the launcher installed here to remove';
      await page.run(click(cardButton(repoEntry.id)));
      await waitFor(async () => { assert.equal((await page.run(dialogState)).records.length, 1); });
      await page.run(`document.querySelectorAll('.ai-install-record button')[2].click()`);
      await waitFor(async () => { assert.ok((await page.run(dialogState)).summary.includes(words.deleteWarn)); });
      await page.run(click('[data-ai-confirm]'));
      await waitFor(async () => {
        const state = await page.run(dialogState);
        assert.equal(calls.filter(call => call.cmd === 'ai_remove').length, 1);
        assert.notEqual(state.error, null);
        assert.ok(state.error.includes(words.nothingToRemove), state.error);
        assert.ok(state.status.includes(words.nothingToRemove), state.status);
      });
    } finally {
      await page.close();
    }
  });
}
