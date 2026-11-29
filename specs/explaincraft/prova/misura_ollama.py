#!/usr/bin/env python3
"""Isola l'effetto dei thread e del contesto su velocità e memoria di Ollama, con lo stesso prompt.

Uso: python3 -I misura_ollama.py --ollama http://127.0.0.1:11555 --model qwen3:1.7b --prompt-file testo.txt --out misura.json

Per ogni configurazione (thread, contesto) carica il modello, manda lo stesso prompt (circa 4.000 token) e
chiede 80 token di risposta a temperatura 0, poi legge dall'API i tempi di lettura del prompt e di scrittura, e
dalla tabella dei processi la memoria residente del processo del modello; infine lo scarica.
Solo libreria standard. Parla solo con l'indirizzo dato (loopback).
"""
import argparse
import json
import subprocess
import time
import urllib.request

NO_PROXY = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def call(base, path, body, timeout=3000):
    req = urllib.request.Request(base + path, data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
    return json.loads(NO_PROXY.open(req, timeout=timeout).read())


def runner_rss_mib():
    out = subprocess.check_output(["ps", "-eo", "rss,args"], text=True)
    sizes = [int(line.split()[0]) for line in out.splitlines() if "llama-server" in line and "--embedding" not in line and "grep" not in line]
    return round(max(sizes) / 1024) if sizes else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ollama", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--prompt-file", required=True)
    ap.add_argument("--long-prompt-file", help="un prompt di circa 13.000 token: aggiunge la configurazione D")
    ap.add_argument("--solo", default="", help="lettere delle configurazioni da misurare (di base tutte), ad esempio D")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    prompt = open(a.prompt_file, encoding="utf-8").read()
    configs = [("A: thread di Ollama (8), contesto 8192", None, 8192, prompt), ("B: 2 thread, contesto 8192", 2, 8192, prompt), ("C: 2 thread, contesto 32000", 2, 32000, prompt)]
    if a.long_prompt_file:
        configs.append(("D: 2 thread, contesto 32000, prompt lungo (come quello di upstream)", 2, 32000, open(a.long_prompt_file, encoding="utf-8").read()))
    if a.solo:
        configs = [c for c in configs if c[0][0] in a.solo]
    rows = []
    for label, threads, ctx, prompt in configs:
        options = {"num_ctx": ctx, "temperature": 0, "num_predict": 80}
        if threads:
            options["num_thread"] = threads
        t0 = time.time()
        r = call(a.ollama, "/api/generate", {"model": a.model, "prompt": prompt, "stream": False, "think": False, "options": options, "keep_alive": "2m"})
        wall = round(time.time() - t0, 1)
        row = {
            "config": label, "wall_s": wall, "load_s": round(r.get("load_duration", 0) / 1e9, 1),
            "prompt_tokens": r.get("prompt_eval_count"), "prompt_tok_per_s": round(r["prompt_eval_count"] / (r["prompt_eval_duration"] / 1e9), 1),
            "decode_tokens": r.get("eval_count"), "decode_tok_per_s": round(r["eval_count"] / (r["eval_duration"] / 1e9), 2),
            "runner_rss_mib": runner_rss_mib(),
        }
        print(json.dumps(row, ensure_ascii=False))
        rows.append(row)
        call(a.ollama, "/api/generate", {"model": a.model, "keep_alive": 0})  # scarica il modello
        time.sleep(3)
    json.dump(rows, open(a.out, "w", encoding="utf-8"), indent=1, ensure_ascii=False)


if __name__ == "__main__":
    main()
