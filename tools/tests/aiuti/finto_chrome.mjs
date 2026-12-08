// Finto Chrome per i test di chrome_profile.mjs (#350).
// Scrive file nel profilo, ma ha un limite suo di tempo e di file: anche se
// nessuno lo chiude si ferma da solo. Chi lo avvia lo registra: fermaTutti()
// lo chiude (SIGTERM breve, poi SIGKILL al gruppo) e toglie il profilo; all'uscita
// del processo una passata sincrona uccide i superstiti.
import {spawn} from 'node:child_process';
import {mkdtempSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {closeChromeProfile} from '../chrome_profile.mjs';

// Il limite di tempo supera di poco l'attesa di SIGTERM di closeChromeProfile (8 s),
// così il test del SIGKILL vede ancora il finto vivo; i file sono al massimo LIMITE_FILE.
export const LIMITE_MS = 12000;
export const LIMITE_FILE = 50;
const GRAZIA_MS = 300;
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const vivi = new Set();

// Scrive nel profilo ogni 5 ms, su al massimo limiteFile file (poi li riscrive); esce da solo al limite di tempo.
const SCRITTORE = `
  const fs = require('fs');
  const [root, prefisso, ignoraTerm, limiteMs, limiteFile] = process.argv.slice(1);
  if (ignoraTerm === '1') process.on('SIGTERM', () => {});
  const inizio = Date.now();
  let scritti = 0;
  setInterval(() => {
    if (Date.now() - inizio > Number(limiteMs)) process.exit(0);
    try { fs.mkdirSync(root + '/Default', {recursive: true}); } catch (e) {}
    try { fs.writeFileSync(root + '/Default/' + prefisso + (scritti++ % Number(limiteFile)), 'x'); } catch (e) {}
  }, 5);
`;

// Il padre non scrive: lancia il nipote che scrive, come fa Chrome coi suoi processi.
const PADRE = `
  const {spawn} = require('child_process');
  const [root, ignoraTerm, limiteMs, limiteFile] = process.argv.slice(1);
  spawn(process.execPath, ['-e', ${JSON.stringify(SCRITTORE)}, root, 'n-', '0', limiteMs, limiteFile], {stdio: 'ignore'});
  setTimeout(() => process.exit(0), Number(limiteMs));
`;

function uccidiSubito(pid) {
  try { process.kill(-pid, 'SIGKILL'); } catch { /* gruppo già vuoto */ }
}

// FINTO_SENZA_GANCIO=1 lo spegne: la prova degli orfani così dimostra che afterEach basta da solo.
if (!process.env.FINTO_SENZA_GANCIO) process.on('exit', () => {
  for (const {pid, dir} of vivi) {
    uccidiSubito(pid);
    try { rmSync(dir, {recursive: true, force: true}); } catch { /* profilo già tolto */ }
  }
});

export function avviaFinto({ignoraTerm = false, nipote = false, limiteMs = LIMITE_MS} = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'chrome-profile-'));
  const args = nipote
    ? ['-e', PADRE, dir, ignoraTerm ? '1' : '0', String(limiteMs), String(LIMITE_FILE)]
    : ['-e', SCRITTORE, dir, 'x-', ignoraTerm ? '1' : '0', String(limiteMs), String(LIMITE_FILE)];
  const figlio = spawn(process.execPath, args, {detached: true, stdio: 'ignore'});
  vivi.add({pid: figlio.pid, dir});
  return {figlio, dir};
}

export async function fermaTutti() {
  for (const {pid} of vivi) {
    try { process.kill(-pid, 'SIGTERM'); } catch { /* già finito */ }
  }
  await sleep(GRAZIA_MS);
  for (const voce of [...vivi]) {
    uccidiSubito(voce.pid);
    await closeChromeProfile(null, voce.dir);
    vivi.delete(voce);
  }
}

export function gruppoVivo(pid) {
  try {
    process.kill(-pid, 0);
    return true;
  } catch (error) {
    return error.code === 'EPERM';
  }
}
