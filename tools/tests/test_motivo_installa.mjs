// Run: node --test tools/tests/test_motivo_installa.mjs   (CHROME_BIN can point at Chromium)
// #465: under a card with no «Installa» the page says the real reason, the one the app's own list gave
// (`install_reasons`); during the check the button is a neutral «Controllo…», never a disabled «Installa».
// #642: an app the list OFFERS «Installa» on this system keeps a disabled «Installa» with the reason when today's release cannot be installed
// (`install_blocked`, or no code at all), never a download elsewhere («GitHub releases», «Official source»): the App section lists all offered apps.
// The Rust side is mocked; its codes are proved by the crate tests (`auto_check::not_offered`).
import {readFileSync, mkdirSync, mkdtempSync} from 'node:fs';
import {createServer} from 'node:http';
import {spawn, spawnSync} from 'node:child_process';
import {join, extname} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {waitFor} from './wait_for.mjs';

const root = new URL('../../', import.meta.url).pathname;
const front = join(root, 'apps/shiftanything-tauri-proof/frontend');
const apps = JSON.parse(readFileSync(join(root, 'crates/core/curated.json'), 'utf8'));
const chrome = [process.env.CHROME_BIN, 'google-chrome', 'chromium', 'chromium-browser'].filter(Boolean)
  .find(name => spawnSync(name, ['--version'], {stdio: 'ignore'}).status === 0);
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const types = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml', '.jpg': 'image/jpeg', '.ttf': 'font/ttf', '.webp': 'image/webp'};

// One app per code of `NotOffered`, plus one that can be installed and one still being checked.
const CODES = ['system', 'unchecked', 'format', 'layout', 'installer_pkg', 'program_without_app', 'nested_archive', 'needs_rule', 'no_identity', 'expired'];
// What this run observed about an offered app (`install_blocked`).
const BLOCKED = ['release_unreadable', 'no_release', 'no_package', 'release_not_checked', 'checked_file_gone', 'flatpak_unavailable', 'github_limit'];
const words = {
  system: ['Install checks are not ready for this system yet.', 'I controlli di installazione non sono ancora pronti per questo sistema.'],
  unchecked: ['No checked package for this system.', 'Nessun pacchetto controllato per questo sistema.'],
  format: ['This package format is not supported yet.', 'Questo formato di pacchetto non è ancora supportato.'],
  installer_pkg: ['It needs a system installer (.pkg), not supported yet.', 'Serve un installatore di sistema (.pkg), non ancora supportato.'],
  program_without_app: ['The package is a bare program, not an app: not supported yet.', 'Il pacchetto è un programma nudo, non un’app: non ancora supportato.'],
  nested_archive: ['The package is an archive inside an archive: not supported yet.', 'Il pacchetto è un archivio dentro un archivio: non ancora supportato.'],
  needs_rule: ['It needs an install step this version does not have.', 'Serve un passo di installazione che questa versione non ha.'],
  layout: ['The check did not record how this package starts the app.', 'Il controllo non ha registrato come si avvia l’app da questo pacchetto.'],
  no_identity: ['The check did not record this app’s identity (macOS).', 'Il controllo non ha registrato l’identità dell’app (macOS).'],
  expired: ['The last check is more than 30 days old.', 'L’ultimo controllo ha più di 30 giorni.'],
  release_unreadable: ['The latest release could not be read now.', 'Non si riesce a leggere ora l’ultima release.'],
  no_release: ['The project has published no release.', 'Il progetto non ha pubblicato nessuna release.'],
  no_package: ['This release has no package this launcher can install on this system.', 'Questa release non ha un pacchetto che questo launcher sa installare per questo sistema.'],
  release_not_checked: ['The latest release has not been checked yet.', 'L’ultima release non è ancora stata controllata.'],
  checked_file_gone: ['The release no longer carries the exact file the check approved.', 'La release non ha più il file esatto approvato dal controllo.'],
  github_limit: ['GitHub’s request limit was reached: try again later, this button turns on by itself when the limit ends.', 'Limite di richieste di GitHub raggiunto: riprova più tardi, questo pulsante si riattiva da solo quando il limite scade.'],
  flatpak_unavailable: ['Flatpak cannot install this app on this system now.', 'Flatpak non può installare questa app su questo sistema ora.'],
};
const desktop = apps.filter(app => app.delivery === 'desktop' && !app.remote && !app.platform_scope_complete).slice(0, CODES.length + BLOCKED.length + 3).map(app => app.id);
const reasonIds = Object.fromEntries(CODES.map((code, i) => [code, desktop[i]]));
const blockedIds = Object.fromEntries(BLOCKED.map((code, i) => [code, desktop[CODES.length + i]]));
const [readyId, checkingId, quietId] = desktop.slice(CODES.length + BLOCKED.length);

let phase = 'checking';
const snapshot = () => {
  const checking = phase === 'checking';
  return {
    lifecycle_enabled: true, platform: {os: 'Linux', arch: 'X64'}, release_assets: {}, pending: null, offer_open_after_install: false,
    progress: {}, favorites: [], open_for_update: [], quitting_for_update: false,
    verified_installs: [readyId], offered_installs: [readyId, checkingId, quietId, ...Object.values(blockedIds)],
    install_checks_pending: checking ? [readyId, checkingId] : [],
    install_reasons: Object.fromEntries(CODES.map(code => [reasonIds[code], code])),
    install_blocked: Object.fromEntries(BLOCKED.map(code => [blockedIds[code], code])),
    inventory: {updated_at: 0, results: {}, apps: [
      {id: readyId, detected: !checking, installed: false, compatible: !checking, installable: !checking, update_available: false},
      {id: checkingId, detected: false, installed: false, compatible: false, installable: false, update_available: false},
    ]},
  };
};
const server = createServer((request, response) => {
  if (request.method === 'POST') {
    let body = '';
    request.on('data', chunk => { body += chunk; });
    request.on('end', () => {
      const {cmd} = JSON.parse(body);
      response.setHeader('Content-Type', 'application/json');
      const out = cmd === 'native_snapshot' ? snapshot() : cmd === 'catalog_snapshot' ? apps : cmd === 'set_favorite' ? [] : null;
      response.end(JSON.stringify({ok: out}));
    });
    return;
  }
  const path = request.url.split('?')[0].replace(/^\/+/, '') || 'index.html';
  try {
    const data = readFileSync(join(front, path));
    response.setHeader('Content-Type', types[extname(path)] || 'application/octet-stream');
    response.end(data);
  } catch { response.statusCode = 404; response.end(); }
});

let browser, profile, debugPort;
async function openPage(language) {
  const target = await (await fetch(`http://127.0.0.1:${debugPort}/json/new?about:blank`, {method: 'PUT'})).json();
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise(resolve => ws.addEventListener('open', resolve));
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', event => { const m = JSON.parse(event.data); if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } });
  const send = (method, params = {}) => new Promise(resolve => { const n = ++id; waiting.set(n, resolve); ws.send(JSON.stringify({id: n, method, params})); });
  const shim = "window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};";
  await send('Page.enable');
  await send('Network.enable');
  await send('Network.setCacheDisabled', {cacheDisabled: true});
  await send('Page.addScriptToEvaluateOnNewDocument', {source: shim});
  await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false});
  await send('Page.navigate', {url: `http://127.0.0.1:${server.address().port}/${language}.html`});
  const run = async expression => {
    const result = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true});
    if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails).slice(0, 400));
    return result.result?.result?.value;
  };
  await waitFor(async () => {
    assert.equal(await run(`document.readyState === 'complete' && ${JSON.stringify(desktop)}.every(id => !!document.querySelector('.catalog-grid .cell[data-app="' + id + '"] [data-native-app]'))`), true);
  }, {timeout: 180000});
  return {run, close: async () => { await fetch(`http://127.0.0.1:${debugPort}/json/close/${target.id}`); ws.close(); }};
}
const card = id => `.catalog-grid .cell[data-app="${id}"]`;
const buttonText = id => `document.querySelector(${JSON.stringify(card(id) + ' [data-native-app]')}).textContent.trim()`;
const reasonText = id => `(document.querySelector(${JSON.stringify(card(id) + ' .install-reason')})?.textContent ?? '').trim()`;

test.before(async () => {
  if (!chrome) return;
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  mkdirSync(join(root, 'target'), {recursive: true});
  profile = mkdtempSync(join(root, 'target', 'motivo-installa-'));
  debugPort = 9400 + Math.floor(Math.random() * 400);
  browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--disable-gpu', `--remote-debugging-port=${debugPort}`, `--user-data-dir=${profile}`, 'about:blank'], {detached: true, stdio: 'ignore'});
  let ready = false;
  for (let i = 0; i < 240 && !ready; i++) { try { await fetch(`http://127.0.0.1:${debugPort}/json/version`); ready = true; } catch { await sleep(250); } }
  if (!ready) throw new Error('DevTools non parte entro 60 s');
});
test.after(async () => {
  server.close();
  await closeChromeProfile(browser, profile);
});
if (!chrome && process.env.REQUIRE_CHROME) throw new Error('REQUIRE_CHROME è impostato ma non c\'è nessun Chrome o Chromium');
const skip = !chrome && 'nessun Chrome o Chromium: prova non eseguita';

test('la prova ha trovato app a sufficienza nel catalogo', () => {
  assert.equal(desktop.length, CODES.length + BLOCKED.length + 3);
});

for (const [index, language] of ['en', 'it'].entries()) {
  test(`${language}: ogni motivo ha la sua frase e durante il controllo non compare «Installa»`, {skip, timeout: 600000}, async () => {
    phase = 'checking';
    const page = await openPage(language);
    try {
      const install = language === 'it' ? 'Installa' : 'Install';
      const checking = language === 'it' ? 'Controllo…' : 'Checking…';
      await waitFor(async () => {
        assert.equal(await page.run(buttonText(checkingId)), checking);
        assert.equal(await page.run(buttonText(readyId)), checking, 'an app not yet known to be installable is not «Installa» either');
      });
      for (const id of [checkingId, readyId]) {
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(card(id) + ' [data-native-app]')}).disabled`), true);
        assert.notEqual(await page.run(buttonText(id)), install);
      }
      // An app the list does not offer: the reason, and not «Installa».
      for (const [code, id] of Object.entries(reasonIds)) {
        await waitFor(async () => assert.equal(await page.run(reasonText(id)), words[code][index]));
        assert.notEqual(await page.run(buttonText(id)), install, `${code}: no «Installa»`);
      }
      // An app the list offers but today's release cannot be installed: «Installa» turned off with the reason, no download elsewhere.
      const offeredButOff = async (id, reason, label) => {
        await waitFor(async () => {
          assert.equal(await page.run(buttonText(id)), install, `${label}: resta «Installa»`);
          assert.equal(await page.run(`document.querySelector(${JSON.stringify(card(id) + ' [data-native-app]')}).disabled`), true, `${label}: spento`);
          assert.equal(await page.run(reasonText(id)), reason, `${label}: dice il motivo`);
          assert.equal(await page.run(`/^(GitHub|Rilasci|Fonte ufficiale|Official source)/.test(document.querySelector(${JSON.stringify(card(id) + ' [data-native-app]')}).textContent.trim())`), false, `${label}: nessun download altrove`);
        });
      };
      // A reason that does not pass by itself takes the card out of the App section (no package, no card); only GitHub's limit keeps it, turned off.
      for (const [code, id] of Object.entries(blockedIds)) {
        if (code === 'github_limit') { await offeredButOff(id, words[code][index], code); continue; }
        await waitFor(async () => assert.equal(await page.run(`document.querySelector(${JSON.stringify(card(id))}).hidden`), true, `${code}: la scheda esce da App`));
      }
      // No code from the backend, no sentence of the backend: the page words a plain «not ready now», and deduces no cause.
      const notReady = language === 'it' ? 'Il pacchetto di questa release non è pronto ora.' : 'The package of this release is not ready now.';
      await offeredButOff(quietId, notReady, 'quiet');
      phase = 'ready';
      await waitFor(async () => {
        assert.equal(await page.run(buttonText(readyId)), install);
        assert.equal(await page.run(`document.querySelector(${JSON.stringify(card(readyId) + ' [data-native-app]')}).disabled`), false);
      });
      await offeredButOff(checkingId, notReady, 'offered, nothing found for it');
    } finally { await page.close(); }
  });
}
