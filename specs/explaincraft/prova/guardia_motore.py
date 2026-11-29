#!/usr/bin/env python3
"""Guardia del motore: lo avvolge senza modificare il codice di deepwiki-open.

Prototipo per la spec di #120. Chiude, da fuori, i rischi trovati leggendo upstream
al commit 327da973:

  1. ascolta su 0.0.0.0 e accetta ogni Origin (CORS "*")       -> loopback + Host + niente browser
  2. nessuna chiave                                              -> chiave per avvio (Bearer)
  3. /local_repo/structure e /codemap/file leggono qualunque cartella -> solo i percorsi che servono a EE
  4. il motore di base manda il codice a OpenAI/Google           -> incorporamenti Ollama imposti e nessuna
                                                                    connessione fuori da loopback, salvo gli
                                                                    host scelti dall'utente
  5. un modello Ollama "cloud" manda il prompt a ollama.com      -> solo i modelli elencati
  6. l'ambiente dell'utente (proxy, chiavi, .env) entra nel motore -> l'ambiente si ripulisce prima di importarlo
  7. un repo con un link simbolico verso un file dell'utente      -> il sorgente con link è rifiutato

Uso (la chiave arriva sulla prima riga dello standard input, mai in argv):
  printf '%s\\n' "$CHIAVE" | python3 guardia_motore.py --app-dir <deepwiki-open> --port 18001 \\
      --read-root <cartella dei sorgenti> --workdir <cartella di lavoro> --allow-model qwen3:1.7b \\
      --config-dir <configurazione> [--tiktoken-cache <cartella con il vocabolario>] \\
      [--allow-provider openai --allow-host api.openai.com]

Solo libreria standard, oltre a uvicorn (già nell'ambiente del motore).

Limiti, da dire anche nell'interfaccia. Il gancio di audit (PEP 578) vede le connessioni fatte da Python
(`socket.connect`, `getaddrinfo`) e niente altro: non il codice nativo, non `ctypes`, non i sottoprocessi, non
l'UDP con `sendto`, non un event loop che connette fuori da Python. Per questo su Linux e macOS uvicorn parte con
`loop="asyncio"` (uvloop connette in C e il gancio non lo vede); su Windows il loop di base (Proactor) connette
con `ConnectEx` e il gancio non lo vede nemmeno: si forza il loop a selettore (`WindowsSelectorEventLoopPolicy`),
**non provato su Windows**. È una difesa contro gli errori di configurazione, non un sandbox.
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
import time
import urllib.parse

# --- 6. ambiente -----------------------------------------------------------------------------------

_SECRET_OR_ROUTE = re.compile(
    r"(?i)^(.*_proxy|.*_api_key|.*_api_base|.*_base_url|.*_token|aws_.*|azure_.*|openai_.*|ollama_host|"
    r"dashscope_.*|litellm_.*|openrouter_.*|google_.*|anthropic_.*|deepwiki_.*)$"
)


def scrub_environment() -> list[str]:
    """Toglie dall'ambiente proxy, chiavi, indirizzi di servizi e `.env`. Torna i NOMI tolti (mai i valori)."""
    removed = [k for k in os.environ if _SECRET_OR_ROUTE.match(k)]
    for k in removed:
        del os.environ[k]
    os.environ["PYTHON_DOTENV_DISABLED"] = "1"  # upstream chiama load_dotenv(): non deve leggere un .env dell'utente
    os.environ["GIT_PYTHON_REFRESH"] = "quiet"  # senza git sul computer l'import non fallisce
    os.environ["PYTHONDONTWRITEBYTECODE"] = "1"  # niente .pyc dentro un pacchetto firmato
    os.environ["NO_PROXY"] = "*"
    os.environ["DEEPWIKI_EMBEDDER_TYPE"] = "ollama"  # il valore di upstream è «openai»: il codice andrebbe a OpenAI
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


def install_network_guard(allowed_hosts=(), ttl: float = 300.0) -> None:
    """Fa fallire ogni connessione o risoluzione di nome verso un host non ammesso.

    Per un host scelto dall'utente il nome è ammesso nella risoluzione, e gli indirizzi che la risoluzione
    ridà sono ammessi nella connessione per `ttl` secondi (una connessione guarda l'IP, non il nome; la porta
    non è controllata).
    """
    allowed = {h.lower() for h in allowed_hosts}
    allowed_ips: dict[str, float] = {}
    real_getaddrinfo = socket.getaddrinfo

    def getaddrinfo(host, *args, **kwargs):
        result = real_getaddrinfo(host, *args, **kwargs)
        name = host.decode("ascii", "ignore") if isinstance(host, bytes) else host
        if isinstance(name, str) and name.lower() in allowed:
            deadline = time.monotonic() + ttl
            for item in result:
                allowed_ips[item[4][0]] = deadline
        return result

    socket.getaddrinfo = getaddrinfo  # type: ignore[assignment]

    def hook(event: str, args) -> None:
        if event == "socket.connect":
            address = args[1]
            if isinstance(address, (str, bytes)):  # socket Unix: resta sulla macchina
                return
            host = address[0]
            if allowed_ips.get(host, 0.0) > time.monotonic():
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

_junction = getattr(os.path, "isjunction", lambda _p: False)  # Windows: una giunzione NTFS non è un link simbolico per lstat


def tree_has_links(root: str, limit: int = 100_000) -> bool:
    """Vero se sotto `root` c'è un link simbolico, una giunzione, un file con più nomi o un file speciale.

    Si ferma a `limit` voci e in quel caso rifiuta.
    """
    seen = 0
    for base, dirs, files in os.walk(root, followlinks=False):
        for name in [*dirs, *files]:
            seen += 1
            if seen > limit:
                return True
            path = os.path.join(base, name)
            st = os.lstat(path)
            if stat.S_ISLNK(st.st_mode) or _junction(path):
                return True
            if stat.S_ISREG(st.st_mode) and st.st_nlink > 1:
                return True
            if not (stat.S_ISREG(st.st_mode) or stat.S_ISDIR(st.st_mode)):
                return True
    return False


# --- 1-3, 5. HTTP: guardia ASGI -----------------------------------------------------------------

GET_PREFIXES = ("/health", "/models/config", "/wiki/tasks", "/api/wiki_cache")
POST_PATHS = ("/wiki/tasks", "/repo/prepare", "/chat/completions/stream")  # percorso esatto, corpo sempre controllato
MAX_BODY = 64 * 1024
_NAME = re.compile(r"^[A-Za-z0-9._-]{1,100}$")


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
            if scope["type"] == "websocket":
                return await send({"type": "websocket.close", "code": 1008})
            return None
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
        if method == "GET" and any(path == p or path.startswith(p + "/") for p in GET_PREFIXES):
            return await self.app(scope, receive, send)
        if method == "POST" and path in POST_PATHS:
            body = await self._read_body(receive, send)
            if body is None:
                return None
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
        return await self._deny(send, 404, "percorso non ammesso")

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
        for field in ("owner", "repo"):  # finiscono nel nome del file di cache
            if field in req and not (isinstance(req[field], str) and _NAME.match(req[field])):
                return f"{field} non valido"
        try:
            path = os.path.realpath(str(req.get("repo_url", "")))
            inside = os.path.commonpath([self.read_root, path]) == self.read_root
        except ValueError:  # Windows: dischi diversi
            return "percorso non valido"
        if not inside:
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
    ap.add_argument("--config-dir", help="cartella di configurazione del motore (embedder.json, generator.json, lang.json): sostituisce DEEPWIKI_CONFIG_DIR")
    ap.add_argument("--tiktoken-cache", help="cartella con il vocabolario cl100k_base: senza, il motore prova a scaricarlo al primo conteggio")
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
    if a.config_dir:
        os.environ["DEEPWIKI_CONFIG_DIR"] = a.config_dir  # le DEEPWIKI_* dell'utente sono state tolte: questa la mette chi avvia
    if a.tiktoken_cache:
        os.environ["TIKTOKEN_CACHE_DIR"] = a.tiktoken_cache
    print(f"guardia: tolte {len(removed)} variabili d'ambiente (proxy, chiavi, indirizzi, DEEPWIKI_*): {', '.join(removed) or 'nessuna'}", file=sys.stderr)
    os.makedirs(a.workdir, exist_ok=True)
    os.chdir(a.workdir)
    sys.path.insert(0, a.app_dir)
    install_network_guard(a.allow_host)  # prima di importare il motore
    import uvicorn
    from api.main import app  # noqa: E402 - dopo la guardia, di proposito

    guarded = Guard(app, token=token, port=a.port, read_root=a.read_root, providers=["ollama", *a.allow_provider], models=a.allow_model)
    loop = "asyncio"  # uvloop fa le connessioni in C e il gancio di audit non le vede
    if sys.platform == "win32":  # il loop di base (Proactor) connette con ConnectEx: non visibile al gancio
        import asyncio

        asyncio.set_event_loop_policy(asyncio.WindowsSelectorEventLoopPolicy())
        loop = "none"
    uvicorn.run(guarded, host="127.0.0.1", port=a.port, log_level="info", loop=loop)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
