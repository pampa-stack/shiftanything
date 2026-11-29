#!/usr/bin/env python3
"""Invia un repo al motore (deepwiki-open) e misura tempi, memoria e CPU.

Solo libreria standard. Parla con il motore su loopback e non con altro.

Uso:
  python3 -I genera_e_misura.py --engine http://127.0.0.1:18001 \
      --root-pid <pid motore> --root-pid <pid ollama> \
      --repo-url <url o percorso> --type github|local --owner O --repo R \
      --provider ollama --model qwen3:1.7b --comprehensive false \
      --out risultato.json

Misura ogni secondo la somma di memoria residente (RSS) e il tempo CPU
dell'albero di processi che parte dai `--root-pid`; scrive il picco, i tempi
di ogni fase (indexing, determining_structure, generating) e la wiki
prodotta (letta da /api/wiki_cache) nel file di uscita.
"""
import argparse
import json
import os
import threading
import time
import urllib.error
import urllib.request

OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))  # la chiave del motore non deve passare da un proxy

TICK = os.sysconf("SC_CLK_TCK")
AUTH = {}  # intestazione Authorization, se il motore sta dietro la guardia


def children_map():
    kids = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            with open(f"/proc/{name}/stat", "rb") as f:
                raw = f.read().decode("utf-8", "replace")
            # il nome del processo è tra parentesi e può contenere spazi
            rest = raw[raw.rindex(")") + 2 :].split()
            ppid = int(rest[1])
            kids.setdefault(ppid, []).append(int(name))
        except (OSError, ValueError, IndexError):
            continue
    return kids


def tree(roots):
    kids = children_map()
    seen, stack = set(), list(roots)
    while stack:
        p = stack.pop()
        if p in seen:
            continue
        seen.add(p)
        stack.extend(kids.get(p, []))
    return seen


def rss_and_cpu(pids):
    rss_kb, cpu_ticks = 0, 0
    for p in pids:
        try:
            with open(f"/proc/{p}/status") as f:
                for line in f:
                    if line.startswith("VmRSS:"):
                        rss_kb += int(line.split()[1])
            with open(f"/proc/{p}/stat", "rb") as f:
                raw = f.read().decode("utf-8", "replace")
            rest = raw[raw.rindex(")") + 2 :].split()
            cpu_ticks += int(rest[11]) + int(rest[12])
        except (OSError, ValueError, IndexError):
            continue
    return rss_kb, cpu_ticks


class Sampler(threading.Thread):
    def __init__(self, roots):
        super().__init__(daemon=True)
        self.roots = roots
        self.stop = threading.Event()
        self.peak_rss_kb = 0
        self.samples = []
        self.cpu_start = None
        self.cpu_last = 0

    def run(self):
        t0 = time.time()
        while not self.stop.is_set():
            rss, cpu = rss_and_cpu(tree(self.roots))
            if self.cpu_start is None:
                self.cpu_start = cpu
            self.cpu_last = cpu
            self.peak_rss_kb = max(self.peak_rss_kb, rss)
            self.samples.append((round(time.time() - t0, 1), rss // 1024))
            self.stop.wait(1.0)


class Pinger(threading.Thread):
    """Chiede /health ogni secondo e tiene la latenza peggiore e i timeout (5 s)."""

    def __init__(self, base):
        super().__init__(daemon=True)
        self.base = base
        self.stop = threading.Event()
        self.worst_ms = 0
        self.timeouts = 0
        self.count = 0

    def run(self):
        while not self.stop.is_set():
            t = time.time()
            try:
                OPENER.open(urllib.request.Request(f"{self.base}/health", headers=AUTH), timeout=5).read()
                self.worst_ms = max(self.worst_ms, int((time.time() - t) * 1000))
            except Exception:  # noqa: BLE001 - qualsiasi errore conta come non raggiungibile
                self.timeouts += 1
            self.count += 1
            self.stop.wait(1.0)


def call(method, url, body=None, timeout=60):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url, data=data, method=method, headers={"Content-Type": "application/json", **AUTH})
    with OPENER.open(req, timeout=timeout) as r:
        return json.loads(r.read() or "null")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", required=True)
    ap.add_argument("--root-pid", type=int, action="append", default=[])
    ap.add_argument("--repo-url", required=True)
    ap.add_argument("--type", default="github")
    ap.add_argument("--owner", required=True)
    ap.add_argument("--repo", required=True)
    ap.add_argument("--provider", default="ollama")
    ap.add_argument("--model", default="qwen3:1.7b")
    ap.add_argument("--language", default="en")
    ap.add_argument("--comprehensive", default="false")
    ap.add_argument("--max-seconds", type=int, default=3600)
    ap.add_argument("--token-file", help="file con la chiave del motore (se sta dietro la guardia)")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()

    if a.token_file:
        with open(a.token_file, encoding="ascii") as f:
            AUTH["Authorization"] = "Bearer " + f.read().strip()
    sampler = Sampler(a.root_pid)
    sampler.start()
    pinger = Pinger(a.engine)
    pinger.start()
    t0 = time.time()
    body = {
        "repo_url": a.repo_url, "type": a.type, "owner": a.owner, "repo": a.repo,
        "provider": a.provider, "model": a.model, "language": a.language,
        "comprehensive": a.comprehensive.lower() == "true",
    }
    sub = call("POST", f"{a.engine}/wiki/tasks", body)
    tid = sub["task_id"]
    phases, last, final = [], None, None
    while time.time() - t0 < a.max_seconds:
        try:
            st = call("GET", f"{a.engine}/wiki/tasks/{tid}", timeout=30)
        except (TimeoutError, urllib.error.URLError, OSError) as e:
            if not isinstance(e, urllib.error.HTTPError):
                phases.append({"t": round(time.time() - t0, 1), "status": "poll-error", "error": type(e).__name__})
                time.sleep(2)
                continue
            raise
        except urllib.error.HTTPError as e:
            if e.code == 404:  # il compito è sparito: la wiki è già in cache
                final = {"status": "completed", "note": "task gone, read from cache"}
                break
            raise
        now = round(time.time() - t0, 1)
        key = (st["status"], st.get("pages_done"), st.get("pages_total"))
        if key != last:
            phases.append({"t": now, "status": st["status"], "pages_done": st.get("pages_done"), "pages_total": st.get("pages_total")})
            last = key
        if st["status"] in ("completed", "failed"):
            final = st
            break
        time.sleep(2)
    elapsed = round(time.time() - t0, 1)
    sampler.stop.set()
    pinger.stop.set()
    sampler.join(timeout=3)

    wiki = None
    try:
        q = f"owner={a.owner}&repo={a.repo}&repo_type={a.type}&language={a.language}"
        wiki = call("GET", f"{a.engine}/api/wiki_cache?{q}")
    except Exception as e:  # noqa: BLE001
        wiki = {"error": str(e)}
    out = {
        "request": body, "task_id": tid, "submit_result": sub, "elapsed_s": elapsed,
        "final_status": final, "phases": phases,
        "health_worst_ms": pinger.worst_ms, "health_timeouts": pinger.timeouts, "health_pings": pinger.count,
        "peak_rss_mib": round(sampler.peak_rss_kb / 1024),
        "cpu_seconds": round((sampler.cpu_last - (sampler.cpu_start or 0)) / TICK, 1),
        "rss_samples_mib": sampler.samples[::5],
        "wiki": wiki,
    }
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    pages = (wiki or {}).get("generated_pages") or {}
    print(json.dumps({k: out[k] for k in ("task_id", "elapsed_s", "peak_rss_mib", "cpu_seconds", "health_worst_ms", "health_timeouts")}), "status:", (final or {}).get("status"), "pages:", len(pages))


if __name__ == "__main__":
    main()
