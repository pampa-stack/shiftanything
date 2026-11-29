#!/usr/bin/env python3
"""Prova delle prove: toglie un controllo alla volta dalla guardia e verifica che un test lo noti.

Uso: <python del motore> -I mutazioni.py     (serve quello del motore: ha uvicorn e uvloop)
Per ogni controllo tolto scrive il nome del primo test che fallisce, oppure «NESSUN TEST FALLISCE (male)».
Un'uscita diversa da zero senza un test che fallisce (un errore di sintassi, un crash) non vale.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = open(os.path.join(HERE, "guardia_motore.py"), encoding="utf-8").read()
MUTAZIONI = {
    "Host": ('if headers.get(b"host") not in self.hosts:', "if False:"),
    "Origin/Sec-Fetch": ('if b"origin" in headers or (site is not None and site != b"none"):', "if False:"),
    "chiave": ('if not (auth.startswith(b"Bearer ") and hmac.compare_digest(auth[7:], self.token)):', "if False:"),
    "percorsi GET ammessi": ('if method == "GET" and any(path == p or path.startswith(p + "/") for p in GET_PREFIXES):', 'if method == "GET":'),
    "percorsi POST esatti": ('if method == "POST" and path in POST_PATHS:', 'if method == "POST":'),
    "websocket": ('return await send({"type": "websocket.close", "code": 1008})', "return None"),
    "type=local": ('if req.get("type") != "local":', "if False:"),
    "provider": ("if provider not in self.providers:", "if False:"),
    "modelli Ollama in elenco": ('if provider == "ollama" and req.get("model") not in self.models:', "if False:"),
    "owner e repo": ("if field in req and not (isinstance(req[field], str) and _NAME.match(req[field])):", "if False:"),
    "cartella dei sorgenti": ("inside = os.path.commonpath([self.read_root, path]) == self.read_root", "inside = True"),
    "link nel sorgente": ("if tree_has_links(path):", "if False:"),
    "collegamenti fisici": ("if stat.S_ISREG(st.st_mode) and st.st_nlink > 1:", "if False:"),
    "file speciali": ("if not (stat.S_ISREG(st.st_mode) or stat.S_ISDIR(st.st_mode)):", "if False:"),
    "tetto delle voci": ("if seen > limit:", "if False:"),
    "tetto del corpo": ("if size > MAX_BODY:", "if False:"),
    "connect (indirizzo numerico)": ('if event == "socket.connect":', "if False:"),
    "rete fuori da loopback": ('raise PermissionError(f"connessione', 'return; raise PermissionError(f"connessione'),
    "IP dell'host scelto": ("allowed_ips[item[4][0]] = deadline", "pass"),
    "scadenza degli IP": ("if allowed_ips.get(host, 0.0) > time.monotonic():", "if host in allowed_ips:"),
    "ambiente ripulito": ("removed = [k for k in os.environ if _SECRET_OR_ROUTE.match(k)]", "removed = []"),
    "incorporamenti Ollama imposti": ('os.environ["DEEPWIKI_EMBEDDER_TYPE"] = "ollama"', "pass"),
    "Ollama solo su loopback": ('if ollama.scheme not in ("http", "https") or not _is_loopback(ollama.hostname):', "if False:"),
    "lunghezza della chiave": ("if len(token) < 32:", "if False:"),
    'uvicorn con loop="asyncio"': ('loop = "asyncio"  # uvloop', 'loop = "auto"  # uvloop'),
}


def main() -> int:
    bad = 0
    for nome, (old, new) in MUTAZIONI.items():
        assert SRC.count(old) == 1, f"mutazione {nome!r}: il testo da cambiare non c'è una volta sola"
        d = tempfile.mkdtemp(prefix="mut-")
        try:
            open(os.path.join(d, "guardia_motore.py"), "w", encoding="utf-8").write(SRC.replace(old, new))
            shutil.copy(os.path.join(HERE, "test_guardia.py"), d)
            r = subprocess.run([sys.executable, "-I", os.path.join(d, "test_guardia.py")], capture_output=True, text=True, timeout=300)
        finally:
            shutil.rmtree(d, ignore_errors=True)
        failing = re.findall(r"^(?:FAIL|ERROR): (test_\w+)", r.stderr, re.M)
        ok = r.returncode != 0 and bool(failing)
        bad += not ok
        print(f"{nome:32s} -> {('fallisce ' + failing[0]) if ok else 'NESSUN TEST FALLISCE (male)'}")
    print(f"{len(MUTAZIONI)} mutazioni, {bad} non notate")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
