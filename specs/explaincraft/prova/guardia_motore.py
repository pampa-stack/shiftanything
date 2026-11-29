#!/usr/bin/env python3
"""Guardia del motore: lo avvolge senza modificare il codice di deepwiki-open.

Prototipo per la spec di ExplainCraft (#120). Chiude, da fuori, i rischi trovati
leggendo upstream al commit 327da973:

  1. ascolta su 0.0.0.0 e accetta ogni Origin (CORS "*")       -> loopback + Host + niente browser
  2. nessuna chiave                                              -> chiave per avvio (Bearer)
  3. /local_repo/structure e /codemap/file leggono qualunque cartella -> solo i percorsi che servono a EE
  4. il motore di base manda il codice a OpenAI/Google           -> nessuna connessione fuori da loopback,
                                                                    salvo gli host scelti dall'utente
  5. un modello Ollama "cloud" manda il prompt a ollama.com      -> solo i modelli elencati
  6. l'ambiente dell'utente (proxy, chiavi, .env) entra nel motore -> l'ambiente si ripulisce prima di importarlo
  7. un repo con un link simbolico verso un file dell'utente      -> il sorgente con link è rifiutato

Uso (la chiave arriva sulla prima riga dello standard input, mai in argv):
  printf '%s\\n' "$CHIAVE" | python3 guardia_motore.py --app-dir <deepwiki-open> --port 18001 \\
      --read-root <cartella dei sorgenti> --workdir <cartella di lavoro> --allow-model qwen3:1.7b \\
      [--allow-provider openai --allow-host api.openai.com]

Solo libreria standard, oltre a uvicorn (già nell'ambiente del motore).

Limiti, da dire anche nell'interfaccia: il gancio di audit (PEP 578) vede le connessioni
fatte da Python (`socket.connect`, `getaddrinfo`). Non vede il codice nativo, `ctypes` né un
event loop che le fa fuori da Python (uvloop): per questo si avvia uvicorn con `loop="asyncio"`.
È una difesa contro gli errori di configurazione, non un sandbox.
"""
from __future__ import annotations

import argparse
import hmac
import ipaddress
import json
import os
import re
import socket
import stat
import sys
import urllib.parse

# --- 6. ambiente -----------------------------------------------------------------------------------

_SECRET_OR_ROUTE = re.compile(
    r"(?i)^(.*_proxy|.*_api_key|.*_api_base|.*_base_url|.*_token|aws_.*|azure_.*|openai_.*|ollama_host|"
    r"dashscope_.*|litellm_.*|openrouter_.*|google_.*|anthropic_.*)$"
)


def scrub_environment(keep=()) -> list[str]:
    """Toglie dall'ambiente proxy, chiavi, indirizzi di servizi e `.env`. Torna i NOMI tolti (mai i valori)."""
    removed = [k for k in os.environ if _SECRET_OR_ROUTE.match(k) and k not in keep]
    for k in removed:
        del os.environ[k]
    os.environ["PYTHON_DOTENV_DISABLED"] = "1"  # upstream chiama load_dotenv(): non deve leggere un .env dell'utente
    os.environ["GIT_PYTHON_REFRESH"] = "quiet"  # senza git sul computer l'import non fallisce
    os.environ["PYTHONDONTWRITEBYTECODE"] = "1"  # niente .pyc dentro un pacchetto firmato
    os.environ["NO_PROXY"] = "*"
    return sorted(removed)


# --- 4. rete: nessuna connessione fuori da loopback --------------------------------------------


def _is_loopback(host) -> bool:
    if isinstance(host, bytes):
        host = host.decode("ascii", "ignore")
    if not isinstance(host, str):
        return False
    if host in ("localhost", "localhost.localdomain"):
        return True
    try:
        return ipaddress.ip_address(host.split("%")[0]).is_loopback
    except ValueError:
        return False


def install_network_guard(allowed_hosts=()) -> None:
    """Fa fallire ogni connessione o risoluzione di nome verso un host non ammesso.

    Per un host scelto dall'utente il nome è ammesso solo nella risoluzione: gli indirizzi
    che la risoluzione ridà vengono ricordati, e solo quelli sono ammessi nella connessione
    (una connessione guarda l'IP, non il nome).
    """
    allowed = {h.lower() for h in allowed_hosts}
    allowed_ips: set[str] = set()
    real_getaddrinfo = socket.getaddrinfo

    def getaddrinfo(host, *args, **kwargs):
        result = real_getaddrinfo(host, *args, **kwargs)
        name = host.decode("ascii", "ignore") if isinstance(host, bytes) else host
        if isinstance(name, str) and name.lower() in allowed:
            allowed_ips.update(item[4][0] for item in result)
        return result

    socket.getaddrinfo = getaddrinfo  # type: ignore[assignment]

    def hook(event: str, args) -> None:
        if event == "socket.connect":
            address = args[1]
            if isinstance(address, (str, bytes)):  # socket Unix: resta sulla macchina
                return
            host = address[0]
            if host in allowed_ips:
                return
        elif event == "socket.getaddrinfo":
            host = args[0]
        else:
            return
        if host is None or _is_loopback(host):
            return
        name = host.decode("ascii", "ignore") if isinstance(host, bytes) else str(host)
        if name.lower() in allowed:
            return
        raise PermissionError(f"connessione a {name!r} vietata dalla guardia (solo loopback e host scelti dall'utente)")

    sys.addaudithook(hook)


# --- 7. sorgente: niente link ---------------------------------------------------------------------


def tree_has_links(root: str, limit: int = 100_000) -> bool:
    """Vero se sotto `root` c'è un link simbolico, un file con più nomi o un file speciale. Si ferma a `limit` voci."""
    seen = 0
    for base, dirs, files in os.walk(root, followlinks=False):
        for name in [*dirs, *files]:
            seen += 1
            if seen > limit:
                return True  # troppe voci: lo si tratta come rifiuto
            path = os.path.join(base, name)
            st = os.lstat(path)
            if stat.S_ISLNK(st.st_mode) or (stat.S_ISREG(st.st_mode) and st.st_nlink > 1) or not (stat.S_ISREG(st.st_mode) or stat.S_ISDIR(st.st_mode)):
                return True
    return False


# --- 1-3, 5. HTTP: guardia ASGI -----------------------------------------------------------------

ALLOWED = (  # (metodo, prefisso del percorso)
    ("GET", "/health"),
    ("GET", "/models/config"),
    ("POST", "/wiki/tasks"),
    ("GET", "/wiki/tasks"),
    ("GET", "/api/wiki_cache"),
    ("POST", "/repo/prepare"),
    ("POST", "/chat/completions/stream"),
)
BODY_CHECKED = {"/wiki/tasks", "/repo/prepare", "/chat/completions/stream"}
MAX_BODY = 64 * 1024


class Guard:
    def __init__(self, app, *, token: str, port: int, read_root: str, providers=("ollama",), models=()):
        self.app = app
        self.token = token.encode()
        self.hosts = {f"127.0.0.1:{port}".encode(), f"localhost:{port}".encode()}
        self.read_root = os.path.realpath(read_root)
        self.providers = set(providers)
        self.models = set(models)

    async def __call__(self, scope, receive, send):
        if scope["type"] == "lifespan":
            return await self.app(scope, receive, send)
        if scope["type"] != "http":  # niente WebSocket: EE usa solo HTTP
            return await self._deny(send, 403, "websocket non ammesso")
        headers = {k.lower(): v for k, v in scope["headers"]}
        if headers.get(b"host") not in self.hosts:
            return await self._deny(send, 421, "Host non ammesso")  # DNS rebinding
        site = headers.get(b"sec-fetch-site")
        if b"origin" in headers or (site is not None and site != b"none"):
            return await self._deny(send, 403, "richiesta da browser")
        auth = headers.get(b"authorization", b"")
        if not (auth.startswith(b"Bearer ") and hmac.compare_digest(auth[7:], self.token)):
            return await self._deny(send, 401, "chiave mancante o errata")
        path, method = scope["path"], scope["method"]
        if not any(method == m and (path == p or path.startswith(p + "/")) for m, p in ALLOWED):
            return await self._deny(send, 404, "percorso non ammesso")
        if method == "POST" and path in BODY_CHECKED:
            body = await self._read_body(receive, send)
            if body is None:
                return
            problem = self._check_request(body)
            if problem:
                return await self._deny(send, 400, problem)
            sent = False

            async def replay():
                nonlocal sent
                if not sent:
                    sent = True
                    return {"type": "http.request", "body": body, "more_body": False}
                return await receive()

            return await self.app(scope, replay, send)
        return await self.app(scope, receive, send)

    async def _read_body(self, receive, send):
        chunks, size = [], 0
        while True:
            msg = await receive()
            chunk = msg.get("body", b"")
            size += len(chunk)
            if size > MAX_BODY:
                await self._deny(send, 413, "corpo troppo grande")
                return None
            chunks.append(chunk)
            if not msg.get("more_body"):
                return b"".join(chunks)

    def _check_request(self, body: bytes) -> str | None:
        try:
            req = json.loads(body)
        except ValueError:
            return "JSON non valido"
        if not isinstance(req, dict):
            return "JSON non valido"
        if req.get("type") != "local":  # EE scarica il sorgente da sé: il motore non clona
            return "solo type=local"
        provider = req.get("provider", "")
        if provider not in self.providers:
            return f"provider {provider!r} non scelto dall'utente"
        if provider == "ollama" and req.get("model") not in self.models:
            return f"modello {req.get('model')!r} non in elenco"  # un modello Ollama «cloud» manda il prompt fuori
        path = os.path.realpath(str(req.get("repo_url", "")))
        if os.path.commonpath([self.read_root, path]) != self.read_root:
            return "percorso fuori dalla cartella dei sorgenti"
        if tree_has_links(path):
            return "il sorgente contiene link simbolici, collegamenti fisici o file speciali"
        return None

    @staticmethod
    async def _deny(send, status: int, why: str):
        body = json.dumps({"error": why}).encode()
        await send({"type": "http.response.start", "status": status, "headers": [(b"content-type", b"application/json"), (b"content-length", str(len(body)).encode())]})
        await send({"type": "http.response.body", "body": body})


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--app-dir", required=True)
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--read-root", required=True)
    ap.add_argument("--workdir", required=True, help="cartella di lavoro fissa e vuota: niente log_cfg.json o .env dell'utente")
    ap.add_argument("--allow-provider", action="append", default=[])
    ap.add_argument("--allow-host", action="append", default=[])
    ap.add_argument("--allow-model", action="append", default=[])
    ap.add_argument("--ollama-host", default="http://127.0.0.1:11434", help="dove ascolta Ollama: deve essere loopback")
    a = ap.parse_args()
    ollama = urllib.parse.urlparse(a.ollama_host)
    if ollama.scheme not in ("http", "https") or not _is_loopback(ollama.hostname):
        print("--ollama-host deve essere un indirizzo di questo computer (loopback)", file=sys.stderr)
        return 2
    token = sys.stdin.readline().strip()
    if len(token) < 32:
        print("chiave troppo corta (almeno 32 caratteri sulla prima riga di stdin)", file=sys.stderr)
        return 2
    removed = scrub_environment()
    os.environ["OLLAMA_HOST"] = a.ollama_host  # l'unico indirizzo di servizio che si rimette, già controllato
    print(f"guardia: tolte {len(removed)} variabili d'ambiente (proxy, chiavi, indirizzi): {', '.join(removed) or 'nessuna'}", file=sys.stderr)
    os.makedirs(a.workdir, exist_ok=True)
    os.chdir(a.workdir)
    sys.path.insert(0, a.app_dir)
    install_network_guard(a.allow_host)  # prima di importare il motore
    import uvicorn
    from api.main import app  # noqa: E402 - dopo la guardia, di proposito

    guarded = Guard(app, token=token, port=a.port, read_root=a.read_root, providers=["ollama", *a.allow_provider], models=a.allow_model)
    # loop="asyncio": uvloop fa le connessioni in C e il gancio di audit non le vede
    uvicorn.run(guarded, host="127.0.0.1", port=a.port, log_level="info", loop="asyncio")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
