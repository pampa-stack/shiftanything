// Chiude il Chrome dei test e poi toglie il profilo.
// browser.kill() da solo non basta: i figli (zygote, gpu, renderer) scrivono
// ancora in Default/ e rmSync fallisce con ENOTEMPTY. Si aspetta che il
// processo e i discendenti siano usciti, poi si rimuove con tentativi limitati.
import {readFileSync, rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const TERM_MS = 8000;
const KILL_MS = 2000;

function identity(pid) {
  if (process.platform === 'linux') {
    try {
      const stat = readFileSync(`/proc/${pid}/stat`, 'utf8');
      const rest = stat.slice(stat.lastIndexOf(')') + 2).trim().split(/\s+/);
      if (!rest[0]) return null;
      return {state: rest[0], start: rest[19] || ''};
    } catch {
      return null;
    }
  }
  try {
    process.kill(pid, 0);
    return {state: 'R', start: ''};
  } catch (error) {
    return error.code === 'EPERM' ? {state: 'R', start: ''} : null;
  }
}

function childPids(pid) {
  if (process.platform === 'linux') {
    try {
      return readFileSync(`/proc/${pid}/task/${pid}/children`, 'utf8')
        .trim().split(/\s+/).filter(Boolean).map(Number).filter(n => n > 0);
    } catch {
      return [];
    }
  }
  if (process.platform === 'darwin') {
    const out = spawnSync('pgrep', ['-P', String(pid)], {encoding: 'utf8'});
    return (out.stdout || '').split('\n').map(part => Number(part)).filter(n => Number.isInteger(n) && n > 1);
  }
  return [];
}

// known: pid → starttime, così un pid riusato non viene segnalato.
function remember(root, known) {
  const stack = [root];
  const walked = new Set();
  while (stack.length) {
    const pid = stack.pop();
    if (!pid || pid === process.pid || walked.has(pid)) continue;
    walked.add(pid);
    const id = identity(pid);
    if (!id || id.state === 'Z') {
      // Il padre può essere già zombie mentre i figli sono ancora elencati.
      for (const child of childPids(pid)) stack.push(child);
      continue;
    }
    const prev = known.get(pid);
    if (prev === undefined) known.set(pid, id.start);
    else if (prev !== id.start) continue;
    for (const child of childPids(pid)) stack.push(child);
  }
}

function still(pid, start) {
  const id = identity(pid);
  return id !== null && id.state !== 'Z' && id.start === start;
}

function signal(pid, start, name) {
  if (pid < 2 || !still(pid, start)) return;
  try {
    process.kill(pid, name);
  } catch {
    // già uscito
  }
}

function alive(known) {
  return [...known.entries()].filter(([pid, start]) => still(pid, start));
}

export async function closeChromeProfile(browser, ...dirs) {
  const paths = dirs.filter(dir => typeof dir === 'string' && dir.length > 0);
  const pid = browser?.pid;
  if (process.platform === 'win32') {
    if (pid) spawnSync('taskkill', ['/PID', String(pid), '/T', '/F'], {stdio: 'ignore'});
  } else if (pid) {
    const known = new Map();
    remember(pid, known);
    const rootStart = known.get(pid);
    if (rootStart !== undefined) signal(pid, rootStart, 'SIGTERM');
    const termDeadline = Date.now() + TERM_MS;
    while (Date.now() < termDeadline) {
      remember(pid, known);
      if (alive(known).length === 0) break;
      await sleep(40);
    }
    for (const [child, start] of known) signal(child, start, 'SIGKILL');
    const killDeadline = Date.now() + KILL_MS;
    while (Date.now() < killDeadline) {
      remember(pid, known);
      const live = alive(known);
      if (live.length === 0) break;
      for (const [child, start] of live) signal(child, start, 'SIGKILL');
      await sleep(40);
    }
    await new Promise(resolve => {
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
  for (const dir of paths) {
    rmSync(dir, {recursive: true, force: true, maxRetries: 10, retryDelay: 100});
  }
}
