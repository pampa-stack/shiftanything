// One-off check of the card text of #105, read from frontend/native.js.
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
const src = readFileSync(process.argv[2], 'utf8');
const fn = src.slice(src.indexOf('function standInNote'), src.indexOf('function primaryAction'));
for (const it of [true, false]) {
  const ctx = {it, platformLabels: {MacOs: 'macOS', Windows: 'Windows', Linux: 'Linux'}};
  vm.runInNewContext(fn + '; this.note = standInNote;', ctx);
  const snapshot = {platform: {os: 'MacOs'}};
  const cases = {
    'installata 11.10, aggiornamento disponibile': {installed: true, update_available: true, installed_version: '2026.11.10', latest_version: '2026.11.11', newer_without_package: '2026.11.12'},
    'installata 11.11, nessun aggiornamento': {installed: true, update_available: false, installed_version: '2026.11.11', latest_version: '2026.11.11', newer_without_package: '2026.11.12'},
    'installata 11.10, gestione spenta (nessun aggiornamento offerto)': {installed: true, update_available: false, installed_version: '2026.11.10', latest_version: '2026.11.11', newer_without_package: '2026.11.12'},
    'non installata': {installed: false, latest_version: '2026.11.11', newer_without_package: '2026.11.12'},
    'release normale (nessun segno)': {installed: true, update_available: true, installed_version: '2026.11.10', latest_version: '2026.11.11'},
  };
  for (const [name, app] of Object.entries(cases)) console.log(`${it ? 'it' : 'en'} | ${name} | ${ctx.note(snapshot, app) ?? '(nessuna nota)'}`);
}
