// Run: node --test tools/tests/test_details.mjs
// frontend/details.js (#704): the detail templates come in lots when a detail opens. Here with a small fake page; the real pages in a
// real browser are in test_dettagli_a_parte.py.
import {readFileSync, readdirSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';
import assert from 'node:assert/strict';

const frontend = new URL('../../apps/shiftanything-tauri-proof/frontend/', import.meta.url);
const source = readFileSync(new URL('details.js', frontend), 'utf8');
const LOTS = 16;

// A fake page: `scripts` records the lots asked for, `outcome` decides what a lot does ('ok' | 'fail' | 'empty').
function page({ids, lots, outcome = () => 'ok', language = 'it', present = {}, idsRaw, warnings = []}) {
  const appended = [];
  const elements = new Map(Object.entries(present));
  const requested = [];
  const window = {};
  const fakeConsole = {warn: (...args) => warnings.push(args)};
  const document = {
    documentElement: {lang: language},
    querySelector: selector => selector === 'script[data-detail-ids]' ? {textContent: idsRaw !== undefined ? idsRaw : JSON.stringify(ids)}
      : selector === '[data-detail-templates]' ? {append: node => { appended.push(node); elements.set(node.id, node); }} : null,
    getElementById: id => elements.get(id) || null,
    createElement: tag => ({tag, content: {localized: false}, set innerHTML(html) { this.html = html; }}),
    head: {append: script => {
      const lot = Number(/-(\d+)\.js$/.exec(script.src)[1]);
      requested.push(script.src);
      queueMicrotask(() => {
        const result = outcome(lot, requested.length);
        if (result === 'fail') script.onerror();
        else {
          if (result === 'ok') window.shiftDetails.fill(lot, lots[lot] || {});
          script.onload();
        }
      });
    }},
    body: {append: () => {}},
  };
  window.shiftFormat = {localizeCatalog: content => { content.localized = true; }};
  vm.runInNewContext(source, {window, document, JSON, Object, Promise, Math, Error, console: fakeConsole, queueMicrotask, Set, Map});
  return {window, requested, appended, details: window.shiftDetails};
}

// The same lots the pages have: the lot of an id is the one its file is named after.
const lotsOnDisk = language => Object.fromEntries(readdirSync(frontend.pathname + 'details').filter(name => name.startsWith(language + '-'))
  .map(name => {
    const text = readFileSync(new URL(`details/${name}`, frontend), 'utf8');
    const lot = Number(/^window\.shiftDetails\.fill\((\d+),/.exec(text)[1]);
    return [lot, JSON.parse(text.slice(text.indexOf(',') + 1, text.lastIndexOf(');')))];
  }));

test('every detail of the pages is in the lot that details.js asks for', async () => {
  for (const language of ['it', 'en']) {
    const lots = lotsOnDisk(language);
    assert.equal(Object.keys(lots).length, LOTS);
    const ids = Object.values(lots).flatMap(entries => Object.keys(entries));
    assert.ok(ids.length > 1700, String(ids.length));
    const {details, requested} = page({ids, lots, language});
    for (const id of ids) assert.ok(await details.template(id), `${language}: ${id}`);
    assert.equal(requested.length, LOTS, 'each lot is loaded once, however many details it has');
  }
});

test('an unknown id is null, with no request, and has() knows only the listed ids', async () => {
  const {details, requested} = page({ids: ['a'], lots: {}});
  assert.equal(details.has('a'), true);
  assert.equal(details.has('nope'), false);
  assert.equal(await details.template('nope'), null);
  assert.equal(requested.length, 0);
});

test('a template already in the page (a card from the signed file) is used as it is', async () => {
  const mine = {id: 'app-detail-new'};
  const {details, requested} = page({ids: [], lots: {}, present: {'app-detail-new': mine}});
  assert.equal(details.has('new'), true);
  assert.equal(await details.template('new'), mine);
  assert.equal(requested.length, 0);
});

function lotted(id, html) {
  const lots = Object.fromEntries(Array.from({length: LOTS}, (_, lot) => [lot, {}]));
  let n = 0;
  for (let i = 0; i < id.length; i++) n = (Math.imul(n, 31) + id.charCodeAt(i)) >>> 0;
  lots[n % LOTS][id] = html;
  return lots;
}

test('the template is made from the lot text, localized, and the update hook sees it before it is in the page', async () => {
  const {details, appended} = page({ids: ['alpha'], lots: lotted('alpha', '<p>x</p>')});
  const seen = [];
  details.onTemplate(template => seen.push([template.id, template.html, appended.length]));
  const template = await details.template('alpha');
  assert.equal(template.id, 'app-detail-alpha');
  assert.equal(template.html, '<p>x</p>');
  assert.equal(template.content.localized, true);
  assert.deepEqual(seen, [['app-detail-alpha', '<p>x</p>', 0]]);
  assert.equal(await details.template('alpha'), template);
  assert.equal(appended.length, 1);
});

test('a lot that fails to load rejects, leaves the page alone, and is tried again next time', async () => {
  let attempt = 0;
  const {details, requested, appended} = page({ids: ['alpha'], lots: lotted('alpha', '<p>x</p>'), outcome: () => (++attempt === 1 ? 'fail' : 'ok')});
  await assert.rejects(details.template('alpha'), /not loaded/);
  assert.equal(appended.length, 0);
  assert.equal(details.has('alpha'), true, 'the card stays openable');
  const template = await details.template('alpha');
  assert.equal(template.html, '<p>x</p>');
  assert.equal(requested.length, 2);
});

test('a lot file that runs but gives nothing rejects too', async () => {
  const {details} = page({ids: ['alpha'], lots: {}, outcome: () => 'empty'});
  await assert.rejects(details.template('alpha'), /empty/);
});

test('two clicks on the same lot at once load it once', async () => {
  const {details, requested} = page({ids: ['alpha'], lots: lotted('alpha', '<p>x</p>')});
  const [one, two] = await Promise.all([details.template('alpha'), details.template('alpha')]);
  assert.equal(one, two);
  assert.equal(requested.length, 1);
});

test('the lot file is the one of the page language', async () => {
  const {details, requested} = page({ids: ['alpha'], lots: lotted('alpha', ''), language: 'en'});
  await details.template('alpha');
  assert.match(requested[0], /^details\/en-\d+\.js$/);
});

function lotOf(id) {
  let n = 0;
  for (let i = 0; i < id.length; i++) n = (Math.imul(n, 31) + id.charCodeAt(i)) >>> 0;
  return n % LOTS;
}

test('a lot entry that is not text is ignored: the detail is missing, never "undefined" (#714)', async () => {
  const {details} = page({ids: ['alpha'], lots: lotted('alpha', undefined)});
  assert.equal(await details.template('alpha'), null);
});

test('a lot entry for an id the page does not list is not materialized (#714)', async () => {
  const lots = lotted('alpha', '<p>a</p>');
  lots[lotOf('alpha')]['fantasma'] = '<p>x</p>';
  const {details} = page({ids: ['alpha'], lots});
  assert.ok(await details.template('alpha'));
  assert.equal(details.has('fantasma'), false);
});

test('a corrupt id list warns instead of failing silently (#714)', async () => {
  const warnings = [];
  const {details} = page({ids: ['alpha'], lots: lotted('alpha', '<p>a</p>'), idsRaw: '{nope', warnings});
  assert.equal(warnings.length, 1);
  assert.match(String(warnings[0][0]), /detail ids/i);
  assert.equal(details.has('alpha'), false);
});
