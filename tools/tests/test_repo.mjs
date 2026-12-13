import assert from 'node:assert/strict';
import test from 'node:test';
import {filterRepos, indexCatalog, verifyEnvelope} from '../../apps/shiftanything-tauri-proof/frontend/repo.js';

const project = {
  repo: 'https://github.com/prova/esempio',
  name: 'Ésempio',
  category: 'utility',
  language: 'Rust',
  license: 'MIT',
  stars: 1001,
  updated: '2026-12-01',
  description: {it: 'Grafici interattivi', en: 'Interactive charts'},
  audience: {it: 'Ricercatori', en: 'Researchers'},
};
const competing = {...project, repo: 'https://github.com/prova/altro'};
const now = Date.parse('2026-12-13T23:00:00Z');
const filters = {query: 'esempio ricercatori', category: 'utility', language: 'Rust', license: 'MIT', stars: '1000', days: '30'};
const catalog = (other) => indexCatalog({format: 'shift-repo-v1', entries: [project, {...competing, ...other}]}, 'it');

for (const [field, value] of Object.entries({
  category: 'graphics', language: 'Python', license: 'BSD-2-Clause', stars: 999, updated: '2025-12-01',
})) {
  test(`combines ${field} with search and the other filters`, () => {
    assert.deepEqual(filterRepos(catalog({[field]: value}), filters, now).map(entry => entry.repo), [project.repo]);
  });
}

test('updated filter excludes unknown dates while the unfiltered catalog includes them', () => {
  const entries = catalog({updated: null});
  assert.equal(filterRepos(entries, filters, now).length, 1);
  assert.equal(filterRepos(entries, {...filters, days: ''}, now).length, 2);
});

test('rejects duplicate identities and URLs outside GitHub repository roots', () => {
  for (const repo of [project.repo.toUpperCase(), 'https://github.com/prova/..', 'https://github.com/prova/esempio/releases']) {
    assert.throws(() => catalog({repo}), /Invalid repository entry/);
  }
  assert.equal(catalog({}).length, 2);
});

test('missing filter fields default to an unrestricted search', () => {
  const entries = catalog({});
  assert.deepEqual(filterRepos(entries, {}), entries);
  assert.deepEqual(filterRepos(entries, {category: 'utility'}), entries);
  assert.deepEqual(filterRepos(entries, {query: 'assente'}), []);
});

test('accepts 10,000 repository entries and rejects 10,001', () => {
  const entries = Array.from({length: 10_000}, (_, i) => ({...project, repo: `https://github.com/prova/repo-${i}`}));
  assert.equal(indexCatalog({format: 'shift-repo-v1', entries}, 'it').length, entries.length);
  assert.throws(() => indexCatalog({format: 'shift-repo-v1', entries: [...entries, project]}, 'it'), /Unsupported repository catalog/);
});

test('verifies the exact payload and rejects even a signed body over 16 MiB', async () => {
  const {publicKey, privateKey} = await crypto.subtle.generateKey('Ed25519', true, ['sign', 'verify']);
  const spki = Buffer.from(await crypto.subtle.exportKey('spki', publicKey)).toString('base64');
  const atLimit = Buffer.alloc(16 * 1024 * 1024, 32);
  const document = {format: 'shift-repo-v1', entries: []};
  atLimit.write(JSON.stringify(document));
  const signed = async body => Buffer.concat([
    Buffer.from(Buffer.from(await crypto.subtle.sign('Ed25519', privateKey, body)).toString('base64') + '\n'),
    body,
  ]);
  const envelope = await signed(atLimit);
  assert.deepEqual(await verifyEnvelope(envelope, spki), document);
  envelope[envelope.length - 1] = 9;
  await assert.rejects(verifyEnvelope(envelope, spki), /Invalid repository catalog signature/);
  const oversized = await signed(Buffer.concat([atLimit, Buffer.from(' ')]));
  await assert.rejects(verifyEnvelope(oversized, spki), /Repository catalog too large/);
  await assert.rejects(verifyEnvelope(atLimit, spki), /Missing repository catalog signature/);
});
