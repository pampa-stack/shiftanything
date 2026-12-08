// Run: node --test tools/tests/test_scheda.mjs
// What an app's card says about the last operation on it (frontend/activity.js, the code the page runs): a failed
// install, update or removal gives its reason (#82), and the next job's result takes it away.
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import test from 'node:test';
import assert from 'node:assert/strict';

const frontend = new URL('../../apps/shiftanything-tauri-proof/frontend/', import.meta.url);
const window = {};
vm.runInNewContext(readFileSync(new URL('activity.js', frontend), 'utf8'), {window});
const phases = {installing: 'Installing'};
const progressLabel = progress => phases[progress?.phase] || '';
const plain = value => JSON.parse(JSON.stringify(value));

function card(language, result, progress = {}) {
  const {appActivity, cardMessage} = window.shiftActivity.create({it: language === 'it', progressLabel});
  const snapshot = {progress, inventory: {results: result === undefined ? {} : {'app:naps2': result}}};
  const activity = plain(appActivity(snapshot, 'naps2'));
  return {activity, message: cardMessage(activity, 'Button reason')};
}

const failure = 'failed: the Windows Installer stopped with error 1603';

test('a failed operation puts its reason on the card, in the page language', () => {
  const en = card('en', failure);
  assert.ok(en.message.includes('Windows Installer stopped with error 1603'), en.message);
  assert.notEqual(en.message, 'Button reason');
  const it = card('it', failure);
  assert.ok(it.message.includes('Windows Installer stopped with error 1603'), it.message);
  assert.notEqual(it.message, en.message);
});

test('the reason stays one short line, however long the engine wrote it', () => {
  const long = 'failed: ' + 'x'.repeat(500) + '\nsecond line with a stack trace';
  const {message, activity} = card('en', long);
  assert.ok(message.length < long.length / 2, message.length);
  assert.ok(!message.includes('second line'));
  assert.ok(activity.detail.includes('second line'), 'the whole text stays in the tooltip');
});

test('the next successful job takes the message away', () => {
  assert.equal(card('en', failure).activity.failed, true);
  for (const next of ['completed: app removed', 'completed: app installed', 'completed: app updated and reopened', undefined]) {
    const after = card('en', next);
    assert.ok(!after.activity.failed, String(next));
    assert.equal(after.message, 'Button reason', String(next));
  }
});

test('while the next job runs the card shows its progress, not the old failure', () => {
  const {activity} = card('en', failure, {naps2: {phase: 'installing'}});
  assert.equal(activity.label, 'Installing');
  assert.ok(!activity.failed);
});

test('the permission message (#66), the open app and the app that closed at start keep their own text', () => {
  const declined = card('en', 'cancelled: permission declined');
  assert.equal(declined.activity.notice, true);
  assert.ok(!declined.activity.failed);
  assert.equal(declined.message, 'Cancelled: Windows didn’t get permission. Nothing was changed.');
  for (const result of ['failed: NAPS2 is running. Quit it, then try again.', 'failed: App is still open.']) {
    const open = card('en', result);
    assert.equal(open.message, 'App is open. Quit it and try again.');
    assert.ok(open.activity.blocked && !open.activity.failed);
  }
  const closed = card('en', 'failed: NAPS2 closed right after it started (exit code 1).');
  assert.equal(closed.message, 'It closed right after starting.');
  assert.ok(closed.activity.blocked && !closed.activity.failed);
});

test('a plain cancel or a success shows nothing on the card', () => {
  for (const result of ['cancelled', 'completed: app installed', 'installed; could not open: no display']) {
    assert.equal(card('en', result).message, 'Button reason', result);
  }
});

test('every page loads activity.js before native.js, which needs it to start', () => {
  for (const page of ['index', 'it', 'en']) {
    const html = readFileSync(new URL(`${page}.html`, frontend), 'utf8');
    const activity = html.indexOf('<script src="activity.js"></script>');
    const native = html.indexOf('<script defer src="native.js"></script>');
    assert.ok(activity >= 0 && native > activity, page);
  }
  assert.match(readFileSync(new URL('../../../tools/export_tauri_proof.py', frontend), 'utf8'), /<script src="activity\.js"><\/script>/);
});

// #385: an app verified on another version than its card shows says so, in the page language (the card and the detail).
const proofNote = (language, proof) => window.shiftActivity.create({it: language === 'it', progressLabel}).proofNote(proof);

test('an app proven on the version its card shows, or with no proof, says nothing', () => {
  for (const language of ['it', 'en']) {
    assert.equal(proofNote(language, {state: 'current', proven: 'v1.0'}), undefined);
    assert.equal(proofNote(language, undefined), undefined);
  }
});

test('an app proven on an earlier version names it and says the current one is not proven', () => {
  const proof = {state: 'earlier', proven: 'v0.10.2'};
  const en = proofNote('en', proof);
  assert.ok(en.includes('v0.10.2') && en.includes('not proven yet'), en);
  const it = proofNote('it', proof);
  assert.ok(it.includes('v0.10.2') && it.includes('non è ancora provata'), it);
});

test('an app whose proven version is not known says that, never that it is verified on the current one', () => {
  for (const language of ['it', 'en']) {
    const note = proofNote(language, {state: 'unknown'});
    assert.ok(note && !note.includes('undefined'), note);
    assert.notEqual(note, proofNote(language, {state: 'earlier', proven: 'v1'}));
  }
});
