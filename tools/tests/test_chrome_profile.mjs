// La corsa di #222: il gruppo del browser deve morire prima che si tolga il profilo.
import {spawnSync} from 'node:child_process';
import {existsSync, mkdirSync, readdirSync, renameSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';
import {avviaFinto, fermaTutti, gruppoVivo, LIMITE_FILE} from './aiuti/finto_chrome.mjs';

function waitUntil(check) {
  return new Promise((resolve, reject) => {
    const deadline = Date.now() + 2000;
    const tick = () => {
      if (check()) resolve();
      else if (Date.now() > deadline) reject(new Error('attesa scaduta'));
      else setTimeout(tick, 20);
    };
    tick();
  });
}

test.afterEach(fermaTutti);

test('il nipote che scrive muore col gruppo e il profilo si toglie', async () => {
  const {figlio: parent, dir} = avviaFinto({nipote: true});
  await waitUntil(() => existsSync(join(dir, 'Default')));
  await closeChromeProfile(parent, dir);
  assert.equal(parent.exitCode !== null || parent.signalCode !== null, true);
  assert.equal(gruppoVivo(parent.pid), false);
  assert.equal(existsSync(dir), false);
});

test('se SIGTERM è ignorato si chiude con SIGKILL', async () => {
  const {figlio: writer, dir} = avviaFinto({ignoraTerm: true});
  await waitUntil(() => existsSync(join(dir, 'Default')));
  await closeChromeProfile(writer, dir);
  assert.equal(writer.signalCode, 'SIGKILL');
  assert.equal(existsSync(dir), false);
});

test('il finto si ferma da solo al limite di tempo e scrive al massimo LIMITE_FILE file', async () => {
  const {figlio, dir} = avviaFinto({ignoraTerm: true, limiteMs: 800});
  const code = await new Promise(resolve => figlio.once('exit', resolve));
  assert.equal(code, 0);
  assert.ok(readdirSync(join(dir, 'Default')).length <= LIMITE_FILE);
});

// Prova di #350: se un test fallisce o scade, non restano né il processo né la cartella.
// Con FINTO_SENZA_GANCIO=1 il gancio sull'uscita è spento: deve bastare afterEach.
// Con «esce» il processo termina senza afterEach: deve bastare il gancio.
for (const [scenario, senzaGancio] of [['fallisce', true], ['scade', true], ['esce', false]]) {
  test(`dopo un test che ${scenario}${senzaGancio ? ' (senza il gancio sull\'uscita)' : ''} non restano processi né profilo`, async () => {
    const env = {...process.env, NODE_TEST_CONTEXT: undefined, SCENARIO: scenario};
    if (senzaGancio) env.FINTO_SENZA_GANCIO = '1';
    else delete env.FINTO_SENZA_GANCIO;
    const out = spawnSync(process.execPath, [fileURLToPath(new URL('./aiuti/scenario_finto_chrome.mjs', import.meta.url))], {
      env, encoding: 'utf8', timeout: 30000,
    });
    const trovato = out.stdout.match(/FINTO (\d+) (\S+)/);
    assert.ok(trovato, `lo scenario non ha avviato il finto:\n${out.stdout}${out.stderr}`);
    assert.notEqual(out.status, 0, 'lo scenario doveva fallire');
    const [, pid, dir] = trovato;
    await waitUntil(() => !gruppoVivo(Number(pid)));
    assert.equal(gruppoVivo(Number(pid)), false, 'resta un processo del finto');
    assert.equal(existsSync(dir), false, 'resta il profilo temporaneo');
  });
}

test('non si cancella un percorso fuori da tmp e target', async () => {
  await assert.rejects(() => closeChromeProfile(null, '/non-esiste-222'), /fuori da tmp o target/);
  assert.equal(existsSync('/non-esiste-222'), false);
});

test('/tmp/x è accettato', async () => {
  const dir = '/tmp/x';
  const aside = '/tmp/x-prima-222';
  const had = existsSync(dir);
  if (had) renameSync(dir, aside);
  mkdirSync(dir);
  try {
    await closeChromeProfile(null, dir);
    assert.equal(existsSync(dir), false);
  } finally {
    if (had && existsSync(aside)) renameSync(aside, dir);
  }
});
