#!/usr/bin/env python3
"""Prove della guardia del motore (guardia_motore.py). Solo libreria standard.

Uso: <python> -I test_guardia.py -v
Con il Python del motore (che ha uvicorn e uvloop) parte anche il test dentro uvicorn; con quello di sistema
quel test salta. `mutazioni.py` toglie un controllo alla volta e verifica che un test fallisca.

I test legano un socket per un attimo su un indirizzo non loopback della macchina (`hostname -I`) per provare
una connessione che resta sulla macchina; non esce nessun pacchetto.
"""
import asyncio
import importlib.util
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import unittest
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import guardia_motore as g  # noqa: E402

TOKEN = "t" * 40
PORT = 18001
MODEL = "qwen3:1.7b"
NO_PROXY = urllib.request.build_opener(urllib.request.ProxyHandler({}))  # la chiave non deve passare da un proxy


def _lan_ip():
    try:
        return subprocess.check_output(["hostname", "-I"], text=True, timeout=5).split()[0]
    except (OSError, IndexError, subprocess.SubprocessError):
        return None


LAN_IP = _lan_ip()


def tmpdir(case: unittest.TestCase, prefix: str) -> str:
    d = tempfile.mkdtemp(prefix=prefix)
    case.addCleanup(shutil.rmtree, d, True)
    return d


def run_asgi(guard, *, method="GET", path="/health", headers=None, body=b"", typ="http"):
    """Chiama la guardia come farebbe uvicorn; torna (stato o 'ws-close', corpo dato all'app interna o None)."""
    base = {b"host": f"127.0.0.1:{PORT}".encode(), b"authorization": f"Bearer {TOKEN}".encode()}
    base.update({k.lower().encode(): v.encode() for k, v in (headers or {}).items()})
    scope = {"type": typ, "method": method, "path": path, "headers": list(base.items())}
    out = {"status": None}

    async def receive():
        return {"type": "http.request", "body": body, "more_body": False}

    async def send(msg):
        if msg["type"] == "http.response.start":
            out["status"] = msg["status"]
        elif msg["type"] == "websocket.close":
            out["status"] = "ws-close"

    asyncio.run(guard(scope, receive, send))
    return out["status"], guard.app.seen


class Inner:
    """App interna finta: registra il corpo che riceve e risponde 200."""

    def __init__(self):
        self.seen = None

    async def __call__(self, scope, receive, send):
        msg = await receive()
        self.seen = msg.get("body", b"")
        await send({"type": "http.response.start", "status": 200, "headers": []})
        await send({"type": "http.response.body", "body": b"ok"})


class AsgiGuard(unittest.TestCase):
    def setUp(self):
        self.root = tmpdir(self, "sorgenti-")
        os.makedirs(os.path.join(self.root, "hexyl"))
        self.guard = g.Guard(Inner(), token=TOKEN, port=PORT, read_root=self.root, models=[MODEL])

    def task(self, **over):
        req = {"repo_url": os.path.join(self.root, "hexyl"), "type": "local", "owner": "o", "repo": "r", "provider": "ollama", "model": MODEL}
        req.update(over)
        return json.dumps(req).encode()

    def post(self, body, path="/wiki/tasks", guard=None):
        return run_asgi(guard or self.guard, method="POST", path=path, body=body)[0]

    def test_valid_request_reaches_the_engine_with_its_body(self):
        body = self.task()
        self.assertEqual(run_asgi(self.guard, method="POST", path="/wiki/tasks", body=body), (200, body))

    def test_wrong_or_missing_key_is_401(self):
        self.assertEqual(run_asgi(self.guard, headers={"Authorization": "Bearer " + "x" * 40})[0], 401)
        self.assertEqual(run_asgi(self.guard, headers={"Authorization": ""})[0], 401)

    def test_other_host_is_421(self):
        self.assertEqual(run_asgi(self.guard, headers={"Host": "evil.example"})[0], 421)
        self.assertEqual(run_asgi(self.guard, headers={"Host": "127.0.0.1:1"})[0], 421)

    def test_browser_requests_are_403_even_with_the_key(self):
        self.assertEqual(run_asgi(self.guard, headers={"Origin": "https://evil.example"})[0], 403)
        self.assertEqual(run_asgi(self.guard, headers={"Sec-Fetch-Site": "cross-site"})[0], 403)

    def test_file_reading_endpoints_of_upstream_are_closed(self):
        self.assertEqual(run_asgi(self.guard, path="/local_repo/structure")[0], 404)
        self.assertEqual(run_asgi(self.guard, path="/codemap/file")[0], 404)
        self.assertEqual(run_asgi(self.guard, method="DELETE", path="/api/wiki_cache")[0], 404)
        self.assertEqual(run_asgi(self.guard, path="/repo/index/status")[0], 404)

    def test_websocket_is_closed_with_a_valid_asgi_message(self):
        self.assertEqual(run_asgi(self.guard, path="/ws/chat", typ="websocket")[0], "ws-close")

    def test_task_must_be_local_and_inside_the_read_root(self):
        self.assertEqual(self.post(self.task(type="github")), 400)
        self.assertEqual(self.post(self.task(repo_url=os.path.join(self.root, "..", "altro"))), 400)
        self.assertEqual(self.post(self.task(repo_url="/etc")), 400)
        self.assertEqual(self.post(b"non json"), 400)

    def test_symlink_out_of_the_root_is_refused(self):
        outside = tmpdir(self, "fuori-")
        link = os.path.join(self.root, "scappa")
        os.symlink(outside, link)
        self.assertEqual(self.post(self.task(repo_url=link)), 400)

    def test_cloud_provider_only_when_the_user_chose_it(self):
        body = self.task(provider="openai")
        self.assertEqual(self.post(body), 400)
        chosen = g.Guard(Inner(), token=TOKEN, port=PORT, read_root=self.root, providers=["ollama", "openai"], models=[MODEL])
        self.assertEqual(self.post(body, guard=chosen), 200)

    def test_a_cloud_model_of_ollama_is_refused(self):
        # un modello Ollama "...-cloud" gira sui server di ollama.com: il prompt esce dal computer
        self.assertEqual(self.post(self.task(model="gpt-oss:120b-cloud")), 400)

    def test_source_with_links_or_special_files_is_refused(self):
        src = os.path.join(self.root, "hexyl")
        open(os.path.join(src, "a.txt"), "w").close()
        self.assertEqual(self.post(self.task()), 200)
        os.symlink("/etc/passwd", os.path.join(src, "passwd"))  # punta a un file dell'utente
        self.assertEqual(self.post(self.task()), 400)
        os.remove(os.path.join(src, "passwd"))
        os.link(os.path.join(src, "a.txt"), os.path.join(src, "b.txt"))  # un file con due nomi
        self.assertEqual(self.post(self.task()), 400)
        os.remove(os.path.join(src, "b.txt"))
        os.mkfifo(os.path.join(src, "pipe"))  # file speciale
        self.assertEqual(self.post(self.task()), 400)

    def test_too_many_entries_is_a_refusal(self):
        src = os.path.join(self.root, "hexyl")
        for i in range(3):
            open(os.path.join(src, f"f{i}"), "w").close()
        self.assertFalse(g.tree_has_links(src, limit=3))
        self.assertTrue(g.tree_has_links(src, limit=2))

    def test_chat_and_prepare_follow_the_same_rules_as_tasks(self):
        for path in ("/chat/completions/stream", "/repo/prepare"):
            ok = self.post(self.task(), path=path)
            bad = self.post(self.task(type="github"), path=path)
            nodef = self.post(json.dumps({"repo_url": self.root, "type": "local"}).encode(), path=path)
            self.assertEqual((ok, bad, nodef), (200, 400, 400), path)  # senza provider upstream userebbe Google

    def test_a_post_path_with_a_suffix_is_not_allowed(self):
        # un percorso di upstream nuovo sotto /wiki/tasks non deve saltare il controllo del corpo
        self.assertEqual(self.post(b"qualunque cosa", path="/wiki/tasks/x"), 404)

    def test_owner_and_repo_become_a_file_name_so_they_are_checked(self):
        self.assertEqual(self.post(self.task(owner="../x")), 400)
        self.assertEqual(self.post(self.task(repo="a/b")), 400)

    def test_oversized_body_is_413(self):
        self.assertEqual(self.post(b"{" + b" " * g.MAX_BODY + b"}"), 413)


class NetworkGuard(unittest.TestCase):
    def run_py(self, code: str, *args: str, pre: str = "", ttl: float = 300.0):
        setup = f"import sys; sys.path.insert(0, {HERE!r}); import guardia_motore as g; import socket; {pre} g.install_network_guard({list(args)!r}, ttl={ttl});"
        return subprocess.run([sys.executable, "-I", "-c", setup + code], capture_output=True, text=True, timeout=30)

    def test_name_lookup_outside_loopback_fails(self):
        self.assertIn("vietata", self.run_py("socket.getaddrinfo('api.openai.com', 443)").stderr)

    def test_connect_to_an_address_is_blocked_even_without_a_name_lookup(self):
        # 192.0.2.1 è di documentazione (RFC 5737); un indirizzo numerico non passa da getaddrinfo: è l'evento connect
        r = self.run_py("socket.socket().connect(('192.0.2.1', 80))")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("vietata", r.stderr)

    def test_loopback_still_works(self):
        srv = socket.socket()
        self.addCleanup(srv.close)
        srv.bind(("127.0.0.1", 0))
        srv.listen(1)
        threading.Thread(target=lambda: srv.accept()[0].close(), daemon=True).start()
        r = self.run_py(f"socket.create_connection(('127.0.0.1', {srv.getsockname()[1]}), timeout=5); print('ok')")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "ok"), r.stderr)

    def test_a_host_the_user_chose_is_allowed_by_name(self):
        # .invalid è riservato (RFC 6761): la risoluzione fallisce da sola, senza uscire dalla macchina
        r = self.run_py("socket.getaddrinfo('chiave.example.invalid', 443)", "chiave.example.invalid")
        self.assertNotIn("vietata", r.stderr)
        self.assertIn("gaierror", r.stderr)

    @unittest.skipUnless(LAN_IP, "nessun indirizzo non loopback su questa macchina")
    def test_an_allowed_host_is_bound_to_the_addresses_it_resolved_to_for_a_while(self):
        srv = socket.socket()
        self.addCleanup(srv.close)
        srv.bind((LAN_IP, 0))
        srv.listen(5)
        port = srv.getsockname()[1]
        stop = threading.Event()

        def accept_loop():
            srv.settimeout(0.2)
            while not stop.is_set():
                try:
                    srv.accept()[0].close()
                except OSError:
                    pass

        threading.Thread(target=accept_loop, daemon=True).start()
        self.addCleanup(stop.set)
        # il nome finto risolve verso l'indirizzo di questa macchina
        fake = (
            "import socket; real = socket.getaddrinfo;"
            f"socket.getaddrinfo = lambda h, p=0, *a, **k: [(socket.AF_INET, socket.SOCK_STREAM, 6, '', ({LAN_IP!r}, p))] if h == 'chiave.test' else real(h, p, *a, **k);"
        )
        by_name = f"socket.create_connection(('chiave.test', {port}), timeout=3); print('ok')"
        r = self.run_py(by_name, "chiave.test", pre=fake)
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "ok"), r.stderr)
        elsewhere = self.run_py("socket.socket().connect(('192.0.2.1', 80))", "chiave.test", pre=fake)  # altro indirizzo: no
        self.assertIn("vietata", elsewhere.stderr)
        # dopo la scadenza anche l'indirizzo risolto torna vietato
        late = self.run_py(f"import time; socket.getaddrinfo('chiave.test', {port}); time.sleep(0.4); socket.socket().connect(('<lan>', {port}))".replace("'<lan>'", repr(LAN_IP)), "chiave.test", pre=fake, ttl=0.2)
        self.assertIn("vietata", late.stderr)

    def test_environment_is_scrubbed_and_values_are_not_reported(self):
        code = (
            "import os; os.environ.update(HTTPS_PROXY='http://127.0.0.1:7890', OPENAI_API_KEY='sk-segreto', GITHUB_TOKEN='ghp_x', "
            "DEEPWIKI_EMBEDDER_TYPE='openai', KEEP_ME='1');"
            "names = g.scrub_environment();"
            "print(sorted(names)); print(os.environ.get('HTTPS_PROXY'), os.environ.get('OPENAI_API_KEY'), os.environ.get('KEEP_ME'), os.environ.get('PYTHON_DOTENV_DISABLED'), os.environ.get('DEEPWIKI_EMBEDDER_TYPE'))"
        )
        r = subprocess.run([sys.executable, "-I", "-c", f"import sys; sys.path.insert(0, {HERE!r}); import guardia_motore as g;" + code], capture_output=True, text=True, timeout=30)
        names, state = r.stdout.strip().splitlines()
        for removed in ("HTTPS_PROXY", "OPENAI_API_KEY", "GITHUB_TOKEN", "DEEPWIKI_EMBEDDER_TYPE"):
            self.assertIn(removed, names)
        self.assertNotIn("sk-segreto", r.stdout)
        self.assertEqual(state, "None None 1 1 ollama")  # l'embedder di upstream («openai») è sostituito da «ollama»


class StartUp(unittest.TestCase):
    def start(self, *extra, stdin="t" * 40 + "\n"):
        tmp = tmpdir(self, "guardia-avvio-")
        args = [sys.executable, "-I", os.path.join(HERE, "guardia_motore.py"), "--app-dir", tmp, "--port", "1", "--read-root", tmp, "--workdir", os.path.join(tmp, "w"), *extra]
        return subprocess.run(args, input=stdin, capture_output=True, text=True, timeout=30)

    def test_a_remote_ollama_is_refused(self):
        r = self.start("--ollama-host", "http://ollama.example.invalid:11434")
        self.assertEqual(r.returncode, 2)
        self.assertIn("loopback", r.stderr)

    def test_a_short_key_is_refused(self):
        r = self.start(stdin="abc\n")
        self.assertEqual(r.returncode, 2)
        self.assertIn("troppo corta", r.stderr)


FAKE_APP = """
import asyncio, json, os
async def app(scope, receive, send):
    if scope["type"] == "lifespan":
        while True:
            m = await receive()
            if m["type"] == "lifespan.startup": await send({"type": "lifespan.startup.complete"})
            elif m["type"] == "lifespan.shutdown":
                await send({"type": "lifespan.shutdown.complete"}); return
    try:
        r, w = await asyncio.open_connection(os.environ["PROVA_IP"], int(os.environ["PROVA_PORTA"]))
        w.close(); outcome = "connected"
    except PermissionError:
        outcome = "blocked"
    except Exception as e:
        outcome = type(e).__name__
    body = json.dumps({"outcome": outcome}).encode()
    await send({"type": "http.response.start", "status": 200, "headers": [(b"content-type", b"application/json")]})
    await send({"type": "http.response.body", "body": body})
"""


@unittest.skipUnless(LAN_IP and importlib.util.find_spec("uvicorn"), "serve un indirizzo non loopback e uvicorn (ambiente del motore)")
class InsideTheServer(unittest.TestCase):
    """Un'app finta dentro uvicorn tenta una connessione asincrona fuori da loopback: deve restare vietata.

    Con uvloop (che uvicorn sceglie da solo se c'è) il gancio di audit non vede le connessioni: la guardia avvia
    uvicorn con loop="asyncio". Il test conta quando uvloop è installato (ambiente del motore); altrimenti passa
    comunque. È un'app finta, non il motore vero.
    """

    def test_async_connection_outside_loopback_is_blocked_inside_uvicorn(self):
        tmp = tmpdir(self, "guardia-e2e-")
        os.makedirs(os.path.join(tmp, "api"))
        open(os.path.join(tmp, "api", "__init__.py"), "w").close()
        with open(os.path.join(tmp, "api", "main.py"), "w") as f:
            f.write(FAKE_APP)
        srv = socket.socket()
        self.addCleanup(srv.close)
        srv.bind((LAN_IP, 0))
        srv.listen(5)
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
        env = {**os.environ, "PROVA_IP": LAN_IP, "PROVA_PORTA": str(srv.getsockname()[1])}
        proc = subprocess.Popen(
            [sys.executable, "-I", os.path.join(HERE, "guardia_motore.py"), "--app-dir", tmp, "--port", str(port), "--read-root", tmp, "--workdir", os.path.join(tmp, "w"), "--allow-model", MODEL],
            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env, text=True,
        )
        self.addCleanup(proc.wait, 10)
        self.addCleanup(proc.terminate)
        self.addCleanup(proc.stdin.close)
        proc.stdin.write(TOKEN + "\n")
        proc.stdin.flush()
        req = urllib.request.Request(f"http://127.0.0.1:{port}/health", headers={"Authorization": f"Bearer {TOKEN}"})
        outcome = None
        for _ in range(60):
            try:
                outcome = json.loads(NO_PROXY.open(req, timeout=5).read())["outcome"]
                break
            except OSError:
                threading.Event().wait(0.5)
        self.assertEqual(outcome, "blocked")


if __name__ == "__main__":
    unittest.main()
