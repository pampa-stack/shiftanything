import assert from 'node:assert/strict';
import test from 'node:test';
import {observeFor, waitFor} from './wait_for.mjs';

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

test('observeFor non conclude dopo la prima osservazione invariata', async () => {
  let reads = 0;
  await observeFor(async () => {
    await new Promise(resolve => setImmediate(resolve));
    reads++;
  }, {duration: 1000, interval: 10});
  assert.ok(reads > 1);
});

test('observeFor fallisce se lo stato cambia durante la finestra', async () => {
  let reads = 0;
  await assert.rejects(observeFor(async () => {
    reads++;
    assert.equal(reads === 1 ? 'App' : 'AI', 'App', 'la sezione spenta non cambia pagina');
  }, {duration: 1000, interval: 10}), error => {
    assert.equal(error.code, 'ERR_ASSERTION');
    assert.equal(error.actual, 'AI');
    assert.equal(error.expected, 'App');
    return true;
  });
  assert.ok(reads > 1);
});
