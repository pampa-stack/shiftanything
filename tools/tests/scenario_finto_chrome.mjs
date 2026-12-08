// Scenario per test_chrome_profile.mjs: avvia un finto Chrome e poi fallisce o scade.
// Non è un test (il nome non è raccolto da node --test): lo lancia la prova degli orfani.
// Scrive su stdout «pid dir» appena il finto scrive, poi il test sbaglia di proposito.
import test from 'node:test';
import {existsSync} from 'node:fs';
import {join} from 'node:path';
import {avviaFinto, fermaTutti} from './finto_chrome.mjs';

test.afterEach(fermaTutti);

test('scenario', {timeout: process.env.SCENARIO === 'scade' ? 400 : 20000}, async () => {
  const {figlio, dir} = avviaFinto({ignoraTerm: true, nipote: true});
  for (let i = 0; i < 200 && !existsSync(join(dir, 'Default')); i++) await new Promise(r => setTimeout(r, 20));
  console.log(`FINTO ${figlio.pid} ${dir}`);
  if (process.env.SCENARIO === 'esce') process.exit(1); // afterEach non gira: tocca al gancio sull'uscita
  if (process.env.SCENARIO === 'scade') await new Promise(() => {});
  throw new Error('fallimento voluto');
});
