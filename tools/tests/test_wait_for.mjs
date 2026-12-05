import assert from 'node:assert/strict';
import test from 'node:test';
import {waitFor} from './wait_for.mjs';

test('waitFor rilegge lo stato asincrono invece di conservare il primo risultato', async () => {
  let state = 'MCP';
  let reads = 0;
  const result = await waitFor(async () => {
    const observed = state;
    reads++;
    if (observed === 'MCP') setImmediate(() => { state = 'skills'; });
    assert.equal(observed, 'skills');
    return observed;
  });
  assert.equal(result, 'skills');
  assert.ok(reads > 1);
});

test('waitFor scade conservando l’asserzione che non è mai diventata vera', async () => {
  let reads = 0;
  await assert.rejects(waitFor(async () => {
    reads++;
    assert.equal('MCP', 'skills', 'riepilogo ancora precedente');
  }, {timeout: 1000, interval: 10}), error => {
    assert.equal(error.code, 'ERR_ASSERTION');
    assert.equal(error.actual, 'MCP');
    assert.equal(error.expected, 'skills');
    assert.match(error.message, /riepilogo ancora precedente/);
    return true;
  });
  assert.ok(reads > 1);
});

test('waitFor propaga gli errori che non sono condizioni ancora false', async () => {
  const failure = new Error('DevTools disconnesso');
  let reads = 0;
  await assert.rejects(waitFor(async () => {
    reads++;
    throw failure;
  }), error => error === failure);
  assert.equal(reads, 1);
});
