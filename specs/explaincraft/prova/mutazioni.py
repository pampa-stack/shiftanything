#!/usr/bin/env python3
"""Prova delle prove: toglie un controllo alla volta dalla guardia e verifica che i test falliscano.

Uso: <python del motore> -I mutazioni.py     (serve quello del motore: ha uvicorn e uvloop)
Scrive "i test falliscono (bene)" per ogni controllo tolto, o "NESSUN TEST FALLISCE (male)".
"""
import os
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
    "percorsi ammessi": ('if not any(method == m and (path == p or path.startswith(p + "/")) for m, p in ALLOWED):', "if False:"),
    "websocket": ('if scope["type"] != "http":', "if False:"),
    "type=local": ('if req.get("type") != "local":', "if False:"),
    "provider": ("if provider not in self.providers:", "if False:"),
    "modelli Ollama in elenco": ('if provider == "ollama" and req.get("model") not in self.models:', "if False:"),
    "cartella dei sorgenti": ("if os.path.commonpath([self.read_root, path]) != self.read_root:", "if False:"),
    "link nel sorgente": ("if tree_has_links(path):", "if False:"),
    "tetto del corpo": ("if size > MAX_BODY:", "if False:"),
    "rete fuori da loopback": ('raise PermissionError(f"connessione', 'return; raise PermissionError(f"connessione'),
    "IP dell'host scelto": ("allowed_ips.update(item[4][0] for item in result)", "pass"),
    "ambiente ripulito": ("removed = [k for k in os.environ if _SECRET_OR_ROUTE.match(k) and k not in keep]", "removed = []"),
    'uvicorn con loop="asyncio"': ('log_level="info", loop="asyncio")', 'log_level="info", loop="auto")'),
}


def main() -> int:
    bad = 0
    for nome, (old, new) in MUTAZIONI.items():
        assert SRC.count(old) == 1, f"mutazione {nome!r}: il testo da cambiare non c'è una volta sola"
        d = tempfile.mkdtemp(prefix="mut-")
        open(os.path.join(d, "guardia_motore.py"), "w", encoding="utf-8").write(SRC.replace(old, new))
        shutil.copy(os.path.join(HERE, "test_guardia.py"), d)
        r = subprocess.run([sys.executable, "-I", os.path.join(d, "test_guardia.py")], capture_output=True, text=True, timeout=300)
        ok = r.returncode != 0
        bad += not ok
        print(f"{nome:32s} -> {'i test falliscono (bene)' if ok else 'NESSUN TEST FALLISCE (male)'}")
        shutil.rmtree(d)
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
