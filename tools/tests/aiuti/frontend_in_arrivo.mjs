// Una copia del frontend con i prodotti «In arrivo» accesi (it.html, en.html, index.html generati con
// `sezioni_tauri.py --prodotti-in-arrivo-in`; il resto sono collegamenti ai file veri). Le pagine vere
// li tengono spenti (13 dic 2026): i test del codice parcheggiato (Prompticraft, schede «In arrivo» di Explain e AI)
// girano qui, così il codice resta provato per quando tornerà.
import {mkdtempSync, readdirSync, symlinkSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {spawnSync} from 'node:child_process';

const GENERATE = new Set(['it.html', 'en.html', 'index.html']);

export function frontendInArrivo(root) {
  const vero = join(root, 'apps/shiftanything-tauri-proof/frontend');
  const cartella = mkdtempSync(join(tmpdir(), 'frontend-in-arrivo-'));
  for (const nome of readdirSync(vero)) if (!GENERATE.has(nome)) symlinkSync(join(vero, nome), join(cartella, nome));
  const run = spawnSync('python3', [join(root, 'tools/sezioni_tauri.py'), '--prodotti-in-arrivo-in', cartella], {encoding: 'utf8'});
  if (run.status !== 0) throw new Error(`frontend con i prodotti in arrivo: ${run.stderr || run.stdout}`);
  process.on('exit', () => { try { rmSync(cartella, {recursive: true, force: true}); } catch { /* è in /tmp */ } });
  return cartella;
}
