import assert from 'node:assert/strict';
import test from 'node:test';
import {filterRepos, indexCatalog} from '../../apps/shiftanything-tauri-proof/frontend/repo.js';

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
const catalog = (other) => indexCatalog({format: 1, entries: [project, {...competing, ...other}]}, 'it');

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
