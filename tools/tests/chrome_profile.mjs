// Chiude il Chrome dei test e poi toglie il profilo.
// Chrome va avviato con detached: true, così è capogruppo del suo gruppo.
// process.kill(-pid) raggiunge anche i figli lanciati da un thread diverso
// da quello principale. Poi si rimuove, con tentativi limitati, solo un
// percorso sotto la cartella temporanea o sotto target/.
import {realpathSync, rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {tmpdir} from 'node:os';
import {basename, dirname, isAbsolute, join, relative, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const TERM_MS = 8000;
const KILL_MS = 2000;
const roots = [
  resolve(tmpdir()),
  '/tmp',
  resolve(fileURLToPath(new URL('../../target/', import.meta.url))),
];

function inside(root, dir) {
  const rel = relative(root, dir);
  return rel === '' || (!rel.startsWith('..') && !isAbsolute(rel));
}

function real(path) {
  return realpathSync(path);
}

function rooted(dir) {
  return roots.some(root => {
    try {
      return inside(real(root), dir);
    } catch (error) {
      if (error.code === 'ENOENT') return false;
      throw error;
    }
  });
}

// Radici e cartella si confrontano dopo realpath, così /tmp e /private/tmp
// sul Mac sono la stessa cosa. Se la cartella non c'è più, si salta.
function guarded(dir) {
  if (typeof dir !== 'string' || dir.length === 0) return null;
  const abs = resolve(dir);
  try {
    const folder = real(abs);
    if (!rooted(folder)) throw new Error(`profilo fuori da tmp o target: ${dir}`);
    return folder;
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
    let placed;
    try {
      placed = join(real(dirname(abs)), basename(abs));
    } catch (parentError) {
      if (parentError.code === 'ENOENT') return null;
      throw parentError;
    }
    if (!rooted(placed)) throw new Error(`profilo fuori da tmp o target: ${dir}`);
    return null;
  }
}

function groupAlive(pid) {
  try {
    process.kill(-pid, 0);
    return true;
  } catch (error) {
    return error.code === 'EPERM';
  }
}

function signalGroup(pid, name) {
  if (!pid || pid < 2) return;
  try {
    process.kill(-pid, name);
  } catch {
    // gruppo già vuoto
  }
}

async function untilGone(pid, ms) {
  const deadline = Date.now() + ms;
  while (groupAlive(pid) && Date.now() < deadline) await sleep(40);
  return !groupAlive(pid);
}

function reap(browser) {
  return new Promise(resolve => {
    if (!browser || browser.exitCode != null || browser.signalCode != null) {
      resolve();
      return;
    }
    const timer = setTimeout(resolve, 1000);
    browser.once('exit', () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

export async function closeChromeProfile(browser, ...dirs) {
  const pid = browser?.pid;
  if (process.platform === 'win32') {
    if (pid) spawnSync('taskkill', ['/PID', String(pid), '/T', '/F'], {stdio: 'ignore'});
  } else if (pid > 1) {
    signalGroup(pid, 'SIGTERM');
    if (!await untilGone(pid, TERM_MS)) signalGroup(pid, 'SIGKILL');
    await untilGone(pid, KILL_MS);
    await reap(browser);
    if (groupAlive(pid)) {
      signalGroup(pid, 'SIGKILL');
      await untilGone(pid, KILL_MS);
    }
  }
  for (const dir of dirs) {
    const path = guarded(dir);
    if (!path) continue;
    rmSync(path, {recursive: true, force: true, maxRetries: 10, retryDelay: 100});
  }
}
