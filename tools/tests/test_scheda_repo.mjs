// Run: node --test tools/tests/test_scheda_repo.mjs
// A «repo» card (frontend/native.js, the code the page runs) never offers "Install": its main button opens the repository,
// on every system when `delivery` is `repo`, only on the listed systems with `repo_on`.
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';
import assert from 'node:assert/strict';

const frontend = new URL('../../apps/shiftanything-tauri-proof/frontend/', import.meta.url);
const source = readFileSync(new URL('native.js', frontend), 'utf8');
// From the labels to the end of `primaryAction`: the functions that decide the button, without the page around them.
const start = source.indexOf('  const labels = it ?');
const end = source.indexOf('  function showInstallStatus');
assert.ok(start > 0 && end > start, 'native.js changed shape: update the slice of this test');

function actions(language, entry, os, verified = true) {
  const code = `const it = ${language === 'it'};\nconst catalogById = new Map([[entry.id, entry]]);\n${source.slice(start, end)}\nprimaryAction(snapshot, entry.id, app, verified)`;
  const snapshot = {platform: {os}, lifecycle_enabled: true, progress: {}, install_checks_pending: []};
  const app = {id: entry.id, detected: true, compatible: true, installable: true};
  const window = {};
  vm.runInNewContext(readFileSync(new URL('activity.js', frontend), 'utf8'), {window});
  const context = {entry, snapshot, app, verified, Intl, document: {documentElement: {lang: language}}, window};
  return JSON.parse(JSON.stringify(vm.runInNewContext(code, context)));
}

const repo = 'https://github.com/example/server';
const card = extra => ({id: 'server', name: 'Server', delivery: 'self-hosted', repo, website: 'https://example.org', ...extra});

test('a repo card opens the repository on every system, even when the list says it is verified', () => {
  for (const os of ['MacOs', 'Windows', 'Linux']) {
    for (const language of ['en', 'it']) {
      const action = actions(language, card({delivery: 'repo'}), os);
      assert.equal(action.target, repo, `${os} ${language}`);
      assert.notEqual(action.operation, 'install');
      assert.notEqual(action.label, language === 'it' ? 'Installa' : 'Install');
    }
  }
});

test('repo_on makes a card a repository only on the listed systems; the others keep their install', () => {
  const entry = card({delivery: 'self-hosted', repo_on: ['macos', 'windows']});
  assert.equal(actions('en', entry, 'MacOs').target, repo);
  assert.equal(actions('en', entry, 'Windows').target, repo);
  const linux = actions('en', entry, 'Linux');
  assert.equal(linux.operation, 'install', 'the proof on Linux is kept');
  assert.equal(linux.enabled, true);
});
