// Run: node --test tools/tests/test_find_match.mjs
// Find apps: the written questions answer as before, and every one of the 591 catalog apps can be found by its name or by the
// product it replaces (frontend/find-match.js, the code the page runs).
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';
import assert from 'node:assert/strict';

const root = new URL('../../', import.meta.url);
const frontend = new URL('apps/shiftanything-tauri-proof/frontend/', root);
const window = {};
vm.runInNewContext(readFileSync(new URL('find-match.js', frontend), 'utf8'), {window});
// The page code runs in its own context: compare plain copies of what it returns.
const plain = value => JSON.parse(JSON.stringify(value));
const {normalize, MAX_BY_NAME} = window.shiftFind;
const questions = (...args) => plain(window.shiftFind.questions(...args));
const search = (...args) => plain(window.shiftFind.search(...args));
const byName = (...args) => plain(window.shiftFind.byName(...args));
const apps = JSON.parse(readFileSync(new URL('crates/core/curated.json', root), 'utf8'));
const {intents} = JSON.parse(readFileSync(new URL('crates/core/trova-app.json', root), 'utf8'));

test('every catalog app is found by typing its own name, as the page does it (questions first, then names)', () => {
  assert.ok(apps.length >= 591);
  const missing = apps.filter(app => !search(normalize(app.name), intents, apps).results.some(found => found.id === app.id)).map(app => app.id);
  assert.deepEqual(missing, []);
});

test('every app that replaces a product is found by typing that product, even when a question also answers', () => {
  const missing = [];
  for (const app of apps) {
    for (const product of app.alternatives) {
      const phrase = normalize(product);
      if (phrase.split(' ').every(word => word.length < 2)) continue;
      const {results, total, named} = search(phrase, intents, apps);
      if (total <= named && !results.some(item => item.id === app.id)) missing.push(`${app.id} / ${product}`);
    }
  }
  assert.deepEqual(missing, []);
});

test('an exact name comes first, then the name, then a replaced product', () => {
  const photoshop = byName('photoshop', apps).found.map(item => item.id);
  assert.ok(photoshop.includes('photocraft'));
  const gimp = byName('gimp', apps).found;
  assert.equal(gimp[0].id, 'gimp');
  assert.ok(gimp[0].source.startsWith('https://') && gimp[0].reason.en);
});

test('every written question still answers with its own apps, in the same order, for its example', () => {
  for (const language of ['it', 'en']) {
    for (const intent of intents) {
      const phrase = normalize(intent.example[language]);
      assert.ok(questions(phrase, intents).some(match => match.id === intent.id), `${intent.id} / ${language}`);
      const shown = search(phrase, intents, apps).results.map(result => result.id);
      const own = intent.apps.map(app => app.id);
      assert.deepEqual(shown.slice(0, own.length), [...new Set(questions(phrase, intents).flatMap(match => match.apps.map(app => app.id)))].slice(0, own.length), intent.id);
      assert.ok(own.every(id => shown.includes(id)), intent.id);
    }
  }
  assert.deepEqual(questions('', intents), []);
  assert.deepEqual(questions(normalize('dettatura durante una riunione'), intents).filter(intent => intent.id === 'dictation'), []);
});

test('a question that answers does not hide the apps found by name', () => {
  const phrase = normalize('ebook2audiobook');
  assert.ok(questions(phrase, intents).length > 0, 'the word also starts a written question');
  assert.ok(search(phrase, intents, apps).results.some(item => item.id === 'ebook2audiobook'));
});

test('typing a word of one letter finds nothing, and the list is capped', () => {
  assert.deepEqual(byName('a', apps), {found: [], total: 0});
  const wide = byName('ad', apps);
  assert.ok(wide.total > MAX_BY_NAME, 'the test needs a word that matches more than the cap');
  assert.equal(wide.found.length, MAX_BY_NAME);
});

test('the catalog pages load find-match.js before the page code', () => {
  for (const name of ['it', 'en', 'index']) {
    const html = readFileSync(new URL(`${name}.html`, frontend), 'utf8');
    assert.ok(html.indexOf('src="find-match.js"') > 0 && html.indexOf('src="find-match.js"') < html.indexOf('src="catalog.js"'), name);
  }
});
