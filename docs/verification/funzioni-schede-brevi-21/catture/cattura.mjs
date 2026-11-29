// Cattura (CDP, nessuna libreria): node cattura.mjs PORTA_SERVER PORTA_CHROME LINGUA ETICHETTA CARTELLA "Prodotto" ...
import { writeFileSync } from 'node:fs';
const [, , serverPort, chromePort, lang, label, outDir, ...products] = process.argv;
const sleep = ms => new Promise(r => setTimeout(r, ms));
const target = await (await fetch(`http://127.0.0.1:${chromePort}/json/new?about:blank`, { method: 'PUT' })).json();
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise(r => ws.addEventListener('open', r));
let id = 0; const pending = new Map();
ws.addEventListener('message', e => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
const send = (method, params = {}) => new Promise(r => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async expression => (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result?.result?.value;
const shim = `window.__TAURI__={core:{invoke:(cmd,args)=>fetch('/invoke',{method:'POST',body:JSON.stringify({cmd,args:args||{}})}).then(r=>r.json()).then(j=>{if('error' in j)throw j.error;return j.ok})},event:{listen:async()=>()=>{}}};`;
await send('Page.enable');
await send('Page.addScriptToEvaluateOnNewDocument', { source: shim });
await send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 1000, deviceScaleFactor: 1, mobile: false });
const shot = async name => {
  const r = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(`${outDir}/${label}-${lang}-${name}.png`, Buffer.from(r.result.data, 'base64'));
};
for (const product of products) {
  const slug = product.toLowerCase().replace(/[^a-z0-9]+/g, '-');
  await send('Page.navigate', { url: `http://127.0.0.1:${serverPort}/${lang}.html` });
  for (let i = 0; i < 240 && !(await ev(`(()=>{const t=document.querySelector('.bar [data-view="shifter"]');return !!t&&!t.disabled&&!!document.getElementById('shifter-view')})()`)); i++) await sleep(500);
  await sleep(500);
  await ev(`document.querySelector('.bar [data-view="shifter"]').click()`);
  await sleep(2000);
  await ev(`(()=>{const s=document.querySelector('[data-software-name]');s.focus();s.value=${JSON.stringify(product)};s.dispatchEvent(new Event('input',{bubbles:true}))})()`);
  await sleep(800);
  await shot(`${slug}-digitato`);
  for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: type === 'keyDown' ? '\r' : undefined });
  await sleep(2000);
  await ev(`[...document.querySelectorAll('#shifter-view button')].find(b=>/seleziona tutte|select all/i.test(b.textContent))?.click()`);
  await sleep(2000);
  await shot(`${slug}-confronto`);
  console.log(label, lang, product, await ev(`document.querySelector('[data-results]')?.innerText.slice(0,200).replace(/\\s+/g,' ')`));
}
await fetch(`http://127.0.0.1:${chromePort}/json/close/${target.id}`);
ws.close();

process.exit(0);
