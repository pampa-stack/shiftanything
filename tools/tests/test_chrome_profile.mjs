// La corsa di #222: il gruppo del browser deve morire prima che si tolga il profilo.
import {spawn} from 'node:child_process';
import {existsSync, mkdirSync, mkdtempSync, renameSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import {closeChromeProfile} from './chrome_profile.mjs';

function profileDir() {
  return mkdtempSync(join(tmpdir(), 'chrome-profile-'));
}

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

test('il nipote che scrive muore col gruppo e il profilo si toglie', async () => {
  const dir = profileDir();
  const parent = spawn(process.execPath, ['-e', `
    const {spawn} = require('child_process');
    const root = process.argv[1];
    spawn(process.execPath, ['-e', 'const fs=require("fs"); const root=process.argv[1]; setInterval(()=>{ try{fs.mkdirSync(root+"/Default",{recursive:true});}catch(e){} try{fs.writeFileSync(root+"/Default/x-"+Date.now(),"x");}catch(e){} }, 5);', root], {stdio: 'ignore'});
    setInterval(() => {}, 1000);
  `, dir], {detached: true, stdio: 'ignore'});
  await waitUntil(() => existsSync(join(dir, 'Default')));
  await closeChromeProfile(parent, dir);
  assert.equal(parent.exitCode !== null || parent.signalCode !== null, true);
  assert.equal(existsSync(dir), false);
});

test('se SIGTERM è ignorato si chiude con SIGKILL', async () => {
  const dir = profileDir();
  const writer = spawn(process.execPath, ['-e', `
    const fs = require('fs');
    const root = process.argv[1];
    process.on('SIGTERM', () => {});
    setInterval(() => {
      try { fs.mkdirSync(root + '/Default', {recursive: true}); } catch (e) {}
      try { fs.writeFileSync(root + '/Default/x-' + Date.now(), 'x'); } catch (e) {}
    }, 5);
  `, dir], {detached: true, stdio: 'ignore'});
  await waitUntil(() => existsSync(join(dir, 'Default')));
  await closeChromeProfile(writer, dir);
  assert.equal(writer.signalCode, 'SIGKILL');
  assert.equal(existsSync(dir), false);
});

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
