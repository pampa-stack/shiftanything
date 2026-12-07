import {AssertionError} from 'node:assert';
import {performance} from 'node:perf_hooks';
import {setTimeout as sleep} from 'node:timers/promises';

// Retry observations and assertions only; perform the action once, before calling.
// Keep the last assertion (actual/expected and call site) when the deadline expires.
export async function waitFor(check, {timeout = 60000, interval = 50} = {}) {
  const deadline = performance.now() + timeout;
  for (;;) {
    try {
      return await check();
    } catch (error) {
      if (!(error instanceof AssertionError)) throw error;
      const remaining = deadline - performance.now();
      if (remaining <= 0) throw error;
      await sleep(Math.min(interval, remaining));
    }
  }
}

// Negative assertions must hold throughout the observation window, including
// its final sample. Unlike waitFor, any failed observation fails immediately.
export async function observeFor(check, {duration = 350, interval = 50} = {}) {
  const deadline = performance.now() + duration;
  for (;;) {
    await check();
    const remaining = deadline - performance.now();
    if (remaining <= 0) return;
    await sleep(Math.min(interval, remaining));
  }
}
