// Draws the real it.html / en.html in headless Chromium with a simulated launcher-update state and saves a PNG.
import {spawn} from 'node:child_process';
import {writeFileSync} from 'node:fs';
const [, , language, state, out] = process.argv;
const chrome = process.env.HOME + '/.cache/ms-playwright/chromium_headless_shell-1228/chrome-headless-shell-linux64/chrome-headless-shell';
const root = '/mnt/dati/orca/workspaces/shiftanything/messaggi-aggiornamento-e-numeri/apps/shiftanything-tauri-proof/frontend/';
const port = 9340 + Math.floor(Math.random() * 50);
const proc = spawn(chrome, [`--remote-debugging-port=${port}`, '--no-sandbox', '--disable-gpu', '--window-size=1440,900', `--user-data-dir=${process.env.TMPDIR || '/tmp'}/chrome-banner-${port}`, 'about:blank'], {stdio: 'ignore'});
await new Promise(r => setTimeout(r, 2500));
const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, {method: 'PUT'})).json();
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise(r => ws.addEventListener('open', r));
let id = 0; const waiting = new Map();
ws.addEventListener('message', e => { const m = JSON.parse(e.data); waiting.get(m.id)?.(m); });
const send = (method, params = {}) => new Promise(r => { const n = ++id; waiting.set(n, r); ws.send(JSON.stringify({id: n, method, params})); });
const mock = `window.__TAURI__ = {event: {listen: async () => () => {}}, core: {invoke: async (command) => {
  if (command === 'launcher_update_state') return ${state};
  if (command === 'catalog_snapshot') return new Promise(() => {});
  return null; }}};`;
await send('Page.enable');
await send('Page.addScriptToEvaluateOnNewDocument', {source: mock});
await send('Emulation.setDeviceMetricsOverride', {width: 1440, height: 420, deviceScaleFactor: 1, mobile: false});
await send('Page.navigate', {url: `file://${root}${language}.html`});
await new Promise(r => setTimeout(r, 4000));
const shot = await send('Page.captureScreenshot', {format: 'png'});
writeFileSync(out, Buffer.from(shot.result.data, 'base64'));
const text = await send('Runtime.evaluate', {expression: "document.querySelector('.launcher-update')?.innerText"});
console.log(JSON.stringify(text.result.result.value));
ws.close(); proc.kill();
