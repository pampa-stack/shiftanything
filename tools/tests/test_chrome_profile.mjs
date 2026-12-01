// La corsa di #222: un processo che scrive nel profilo non deve far fallire la rimozione.
import {spawn} from 'node:child_process';
import {existsSync, mkdtempSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

test('il profilo si toglie dopo che chi ci scrive è uscito', async () => {
  const profile = mkdtempSync(join(tmpdir(), 'chrome-profile-'));
  const writer = spawn(process.execPath, ['-e', `
    const fs = require('fs');
    const root = process.argv[1];
    const timer = setInterval(() => {
      try { fs.mkdirSync(root + '/Default', {recursive: true}); } catch {}
      try { fs.writeFileSync(root + '/Default/x-' + Date.now(), 'x'); } catch {}
    }, 5);
    process.on('SIGTERM', () => { clearInterval(timer); process.exit(0); });
  `, profile], {stdio: 'ignore'});
  await sleep(40);
  await closeChromeProfile(writer, profile);
  await sleep(80);
  assert.equal(writer.exitCode !== null || writer.signalCode !== null, true);
  assert.equal(existsSync(profile), false);
});
