#!/usr/bin/env python3
"""Una domanda al motore su un sorgente già estratto: ricerca nei pezzi indicizzati + risposta del modello.

Uso:
  python3 -I chiedi_al_motore.py --engine http://127.0.0.1:18001 --token-file <chiave> \\
      --repo-url <cartella del sorgente> --model qwen3-2t --prompt-file domanda.txt --out risposta.json

Serve a provare l'altra strada per EE: invece di far generare al motore una wiki intera
(`/wiki/tasks`, N pagine per sviluppatori), EE usa del motore l'indice e la ricerca, con
una domanda scritta da noi per ciascuna parte (Logica, Codice, Design system) e livello.
Solo libreria standard. Misura il tempo al primo pezzo di risposta e il totale.
"""
import argparse
import json
import time
import urllib.request

OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))  # la chiave del motore non deve passare da un proxy


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", required=True)
    ap.add_argument("--token-file", required=True)
    ap.add_argument("--repo-url", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--language", default="en")
    ap.add_argument("--prompt-file", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    token = open(a.token_file, encoding="ascii").read().strip()
    prompt = open(a.prompt_file, encoding="utf-8").read().strip()
    body = {
        "repo_url": a.repo_url, "type": "local", "provider": "ollama", "model": a.model, "language": a.language,
        "messages": [{"role": "user", "content": prompt}],
    }
    req = urllib.request.Request(
        f"{a.engine}/chat/completions/stream", data=json.dumps(body).encode(), method="POST",
        headers={"Content-Type": "application/json", "Authorization": f"Bearer {token}"},
    )
    t0 = time.time()
    first, parts = None, []
    with OPENER.open(req, timeout=7200) as r:
        status = r.status
        while True:
            chunk = r.read(256)
            if not chunk:
                break
            if first is None:
                first = round(time.time() - t0, 1)
            parts.append(chunk)
    text = b"".join(parts).decode("utf-8", "replace")
    out = {"status": status, "first_chunk_s": first, "total_s": round(time.time() - t0, 1), "chars": len(text), "answer": text}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: v for k, v in out.items() if k != "answer"}))


if __name__ == "__main__":
    main()
