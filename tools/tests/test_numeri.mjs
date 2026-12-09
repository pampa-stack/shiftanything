// Run: node --test tools/tests/test_numeri.mjs
// Counts and author names shown in Find apps and Work kits come from one function (frontend/numbers.js).
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';
import assert from 'node:assert/strict';

const root = new URL('../../apps/shiftanything-tauri-proof/frontend/', import.meta.url);

function load(language) {
  const window = {};
  const document = {documentElement: {lang: language}};
  vm.runInNewContext(readFileSync(new URL('numbers.js', root), 'utf8'), {window, document, Intl, Number, Math});
  return window.shiftFormat;
}

// The catalog pages hold each count as written by the page generator: `title="12,277 · …">★ 12.3k`.
function catalogCounts(language) {
  const html = readFileSync(new URL(`${language}.html`, root), 'utf8');
  return [...html.matchAll(/<a class="star-count"[^>]* title="(\d{1,3}(?:,\d{3})*) · [^"]*"[^>]*>([^<]*)<\/a>/g)]
    .map(match => ({count: Number(match[1].replace(/,/g, '')), text: match[2]}));
}

test('the formatter writes every count the English catalog shows as the catalog does', () => {
  const {count} = load('en');
  const shown = catalogCounts('en');
  assert.ok(shown.length > 1000, `read ${shown.length} counts from en.html`);
  const ties = new Set();
  for (const {count: value, text} of shown) {
    const suffix = text.endsWith(' Flathub') ? ' Flathub' : '';
    const prefix = text.startsWith('★ ') ? '★ ' : '';
    const written = prefix + count(value, 'en') + suffix;
    if (written === text) continue;
    // The page generator rounds an exact half (6,250 → 6.2k) down to even; the formatter rounds it up (6.3k).
    // The catalog is rewritten with the formatter on load, so the page and Find apps agree either way.
    assert.equal(value % 100, 50, `${value}: ${written} against ${text}`);
    ties.add(value);
  }
  assert.ok(ties.size <= 5, `${[...ties]} are exact halves the generated text rounds the other way`);
});

test('the same count changes only its decimal separator between Italian and English', () => {
  const {count} = load('it');
  for (const value of [1021, 12277, 40336, 156975, 2934786]) {
    assert.equal(count(value, 'it').replace(',', '.'), count(value, 'en'));
  }
  assert.equal(count(40336, 'it'), '40,3k');
  assert.equal(count(40336, 'en'), '40.3k');
  assert.equal(count(2934786, 'it'), '2,9M');
});

test('counts at the edges of a unit are written in the next unit up, never as 1000.0k', () => {
  const {count} = load('en');
  assert.deepEqual([0, 999, 1000, 1049, 1050, 999949, 999950, 999999, 1000000, 9999999].map(value => count(value, 'en')),
    ['0', '999', '1.0k', '1.0k', '1.1k', '999.9k', '1.0M', '1.0M', '1.0M', '10.0M']);
});

test('a missing or broken count is written as nothing, not NaN', () => {
  const {count} = load('en');
  for (const value of [undefined, null, NaN, Infinity, -5, '12']) assert.equal(count(value, 'en'), '');
});

test('Italian author names lose their English "contributors"; other names stay as they are', () => {
  const {author} = load('it');
  assert.equal(author('OpenWhispr contributors', 'it'), 'Collaboratori di OpenWhispr');
  assert.equal(author('Casdoor Contributors', 'it'), 'Collaboratori di Casdoor');
  assert.equal(author('Jeremy Hu and contributors', 'it'), 'Jeremy Hu e collaboratori');
  assert.equal(author('Christoph Haas & contributors', 'it'), 'Christoph Haas e collaboratori');
  assert.equal(author('abb128 / contributors', 'it'), 'abb128 e collaboratori');
  for (const name of ['HandBrake Team', 'Hendrik Erz e collaboratori', 'Milind Soni e contributori', 'storytold']) {
    assert.equal(author(name, 'it'), name);
  }
  assert.equal(author('OpenWhispr contributors', 'en'), 'OpenWhispr contributors');
});

test('the catalog links are rewritten in the active language and keep their meaning', () => {
  const {localizeCatalog} = load('it');
  const attributes = {title: '40,336 · Stelle GitHub · 2026-11-27', 'aria-label': '40,336 · Stelle GitHub · 2026-11-27'};
  const link = {children: [], textContent: '★ 40.3k', getAttribute: name => attributes[name], setAttribute: (name, value) => { attributes[name] = value; }};
  localizeCatalog({querySelectorAll: () => [link]}, 'it');
  assert.equal(link.textContent, '★ 40,3k');
  assert.equal(attributes.title, '40.336 · Stelle GitHub · 2026-11-27');
  assert.equal(attributes['aria-label'], attributes.title);
});

test('on load the page and every app detail template are rewritten', () => {
  const fake = text => {
    const attributes = {title: '12,277 · GitHub stars · 2026-11-27'};
    return {children: [], textContent: text, getAttribute: name => attributes[name], setAttribute: (name, value) => { attributes[name] = value; }};
  };
  const inPage = fake('★ 12.3k');
  const inTemplate = fake('★ 12.3k');
  const document = {
    documentElement: {lang: 'it'},
    querySelectorAll: selector => selector === 'template' ? [{content: {querySelectorAll: () => [inTemplate]}}] : [inPage],
  };
  vm.runInNewContext(readFileSync(new URL('numbers.js', root), 'utf8'), {window: {}, document, Intl, Number, Math});
  assert.equal(inPage.textContent, '★ 12,3k');
  assert.equal(inTemplate.textContent, '★ 12,3k');
});

test('the footer line writes the system by its name and one app in the singular', () => {
  const {catalogLine} = load('en');
  const info = {source: 'bundled', sequence: 1, date: '2026-11-29', platform_count: 1, needs_update: 0, age_days: 0, stale: false, reason: 'isolated_profile'};
  assert.equal(catalogLine(info, 'MacOs', 'en'), 'App list of 29 Nov 2026 · 1 app for macOS · built into the app (verification profile: no download)');
  assert.equal(load('it').catalogLine({...info, reason: 'no_storage'}, 'Windows', 'it'),
    'Elenco app del 29 nov 2026 · 1 app per Windows · incorporato nell’app (cartella dati non disponibile)');
});

test('the footer line names the date, the count for this system, the source and the reason a newer list was not used', () => {
  const {catalogLine} = load('en');
  const base = {source: 'remote', sequence: 4, date: '2026-12-04', platform_count: 282, needs_update: 0, age_days: 3, stale: false, reason: null};
  assert.equal(catalogLine(base, 'Linux', 'en'), 'App list of 4 Dec 2026 · 282 apps for Linux · downloaded now');
  assert.equal(catalogLine({...base, source: 'bundled', reason: 'bad_signature'}, 'Linux', 'en'),
    'App list of 4 Dec 2026 · 282 apps for Linux · built into the app (online file signature is not valid)');
  assert.equal(catalogLine({...base, source: 'cache', reason: 'network', needs_update: 2, stale: true, age_days: 41}, 'macOS', 'it'),
    'Elenco app del 4 dic 2026 · 282 app per macOS · 2 richiedono una nuova versione · copia salvata (rete non raggiungibile) · vecchio di 41 giorni');
  // The reason is only for a list that was not the newest online one; a downloaded list never shows one.
  assert.ok(!catalogLine({...base, reason: 'older'}, 'Linux', 'en').includes('older'));
  for (const broken of [undefined, null, {}, {...base, source: 'unknown'}, {...base, date: undefined}]) assert.equal(catalogLine(broken, 'Linux', 'en'), '');
  assert.equal(catalogLine({...base, platform_count: null}, 'Linux', 'en'), 'App list of 4 Dec 2026 · downloaded now');
});

test('a failed update check says so, with its reason, in both languages; a check that found nothing reads differently (#91)', () => {
  const at = 1_796_000_000; // 30 Nov 2026, 00:53 UTC
  const failed = reason => ({status: 'error', error: 'check_failed', last_check: {outcome: 'failed', reason, at}});
  const en = load('en').updateCheckLine;
  const it = load('it').updateCheckLine;
  assert.equal(en(failed('network'), 'en', 'UTC').text, 'Update check failed · network unreachable');
  assert.equal(en(failed('server'), 'en', 'UTC').text, 'Update check failed · invalid response from GitHub');
  assert.equal(en(failed('release'), 'en', 'UTC').text, 'Update check failed · invalid package');
  assert.equal(it(failed('network'), 'it', 'UTC').text, 'Controllo aggiornamenti non riuscito · rete non raggiungibile');
  assert.equal(it(failed('server'), 'it', 'UTC').text, 'Controllo aggiornamenti non riuscito · risposta di GitHub non valida');
  assert.equal(it(failed('release'), 'it', 'UTC').text, 'Controllo aggiornamenti non riuscito · pacchetto non valido');
  // #497: a copy that cannot update itself (no update file for its key, or a signature it does not trust) says so in the footer too.
  assert.equal(en(failed('manual'), 'en', 'UTC').text, 'Update check failed · this version cannot update itself');
  assert.equal(it(failed('manual'), 'it', 'UTC').text, 'Controllo aggiornamenti non riuscito · questa versione non si aggiorna da sola');
  // A reason the page does not know, or none, leaves the failure without a reason: never a raw code.
  for (const reason of ['other', 'unknown_code', undefined, '__proto__', 'constructor']) {
    assert.equal(en(failed(reason), 'en', 'UTC').text, 'Update check failed');
    assert.equal(it(failed(reason), 'it', 'UTC').text, 'Controllo aggiornamenti non riuscito');
  }
  const worked = {status: 'idle', last_check: {outcome: 'up_to_date', at}};
  assert.equal(en(worked, 'en', 'UTC').text, 'Checked for updates · nothing new');
  assert.equal(it(worked, 'it', 'UTC').text, 'Aggiornamenti controllati · nessuna novità');
  assert.notEqual(en(worked, 'en', 'UTC').text, en(failed('network'), 'en', 'UTC').text);
  // The time is the tooltip and not the text, so the hourly check does not make the status region speak again.
  assert.equal(en(worked, 'en', 'UTC').title, 'Last check: 30 Nov 2026, 00:53');
  assert.equal(it(worked, 'it', 'UTC').title, 'Ultimo controllo: 30 nov 2026, 00:53');
  const later = {...worked, last_check: {...worked.last_check, at: at + 3600}};
  assert.equal(en(later, 'en', 'UTC').text, en(worked, 'en', 'UTC').text);
  // Nothing to say: never checked, a newer version (the banner offers it), a build that does not check, odd input.
  for (const quiet of [undefined, null, {}, {status: 'idle'}, {status: 'error', error: 'channel_disabled'},
    {last_check: {outcome: 'available', at}}, {last_check: {outcome: 'surprise', at}}, {last_check: null}]) {
    const line = en(quiet, 'en', 'UTC');
    assert.equal(line.text + line.title, '');
  }
  assert.equal(en({last_check: {outcome: 'failed', reason: 'network', at: 0}}, 'en', 'UTC').title, '');
});

test('the footer line says how many cards of the signed file are new, updated, not used and not drawn (#81)', () => {
  const {catalogLine} = load('en');
  const base = {source: 'remote', sequence: 4, date: '2026-12-04', platform_count: 282, needs_update: 0, age_days: 3, stale: false, reason: null};
  const cards = {new: 2, changed: 1, discarded_total: 1, discarded: [], applied: true};
  assert.equal(catalogLine({...base, cards}, 'Linux', 'en', 1),
    'App list of 4 Dec 2026 · 282 apps for Linux · downloaded now · 2 new cards · 1 card updated · 1 card not used · 1 not drawn');
  assert.equal(catalogLine({...base, cards}, 'Linux', 'it'),
    'Elenco app del 4 dic 2026 · 282 app per Linux · scaricato ora · 2 schede nuove · 1 scheda aggiornata · 1 scheda scartata');
  assert.equal(catalogLine({...base, cards: {new: 0, changed: 0, discarded_total: 0}}, 'Linux', 'en'), 'App list of 4 Dec 2026 · 282 apps for Linux · downloaded now');
  assert.equal(catalogLine(base, 'Linux', 'en'), 'App list of 4 Dec 2026 · 282 apps for Linux · downloaded now', 'an older shape of the info still reads');
});
