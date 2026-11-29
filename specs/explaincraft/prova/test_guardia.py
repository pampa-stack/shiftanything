#!/usr/bin/env python3
"""Prove della guardia del motore (guardia_motore.py). Solo libreria standard.

Uso: python3 -I test_guardia.py -v

Ogni controllo ha un test che fallisce se lo si toglie dalla guardia.
"""
import asyncio
import importlib.util
import json
import os
import socket
import subprocess
import sys
import tempfile
import threading
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))


def _lan_ip():
    try:
        return subprocess.check_output(["hostname", "-I"], text=True, timeout=5).split()[0]
    except (OSError, IndexError, subprocess.SubprocessError):
        return None


LAN_IP = _lan_ip()
sys.path.insert(0, HERE)
import guardia_motore as g  # noqa: E402

TOKEN = "t" * 40
PORT = 18001
MODEL = "qwen3:1.7b"


def run_asgi(guard, *, method="GET", path="/health", headers=None, body=b"", typ="http"):
    """Chiama la guardia come farebbe uvicorn; torna (stato, corpo dato all'app interna o None)."""
    base = {b"host": f"127.0.0.1:{PORT}".encode(), b"authorization": f"Bearer {TOKEN}".encode()}
    base.update({k.lower().encode(): v.encode() for k, v in (headers or {}).items()})
    scope = {"type": typ, "method": method, "path": path, "headers": list(base.items())}
    out = {"status": None}

    async def receive():
        return {"type": "http.request", "body": body, "more_body": False}

    async def send(msg):
        if msg["type"] == "http.response.start":
            out["status"] = msg["status"]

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
        self.root = tempfile.mkdtemp(prefix="sorgenti-")
        os.makedirs(os.path.join(self.root, "hexyl"))
        self.guard = g.Guard(Inner(), token=TOKEN, port=PORT, read_root=self.root, models=[MODEL])

    def task(self, **over):
        req = {"repo_url": os.path.join(self.root, "hexyl"), "type": "local", "owner": "o", "repo": "r", "provider": "ollama", "model": MODEL}
        req.update(over)
        return json.dumps(req).encode()

    def test_valid_request_reaches_the_engine_with_its_body(self):
        body = self.task()
        status, seen = run_asgi(self.guard, method="POST", path="/wiki/tasks", body=body)
        self.assertEqual((status, seen), (200, body))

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

    def test_websocket_is_refused(self):
        self.assertEqual(run_asgi(self.guard, path="/ws/chat", typ="websocket")[0], 403)

    def test_task_must_be_local_and_inside_the_read_root(self):
        post = lambda body: run_asgi(self.guard, method="POST", path="/wiki/tasks", body=body)[0]  # noqa: E731
        self.assertEqual(post(self.task(type="github")), 400)
        self.assertEqual(post(self.task(repo_url=os.path.join(self.root, "..", "altro"))), 400)
        self.assertEqual(post(self.task(repo_url="/etc")), 400)
        self.assertEqual(post(b"non json"), 400)

    def test_symlink_out_of_the_root_is_refused(self):
        outside = tempfile.mkdtemp(prefix="fuori-")
        link = os.path.join(self.root, "scappa")
        os.symlink(outside, link)
        status = run_asgi(self.guard, method="POST", path="/wiki/tasks", body=self.task(repo_url=link))[0]
        self.assertEqual(status, 400)

    def test_cloud_provider_only_when_the_user_chose_it(self):
        post = lambda guard: run_asgi(guard, method="POST", path="/wiki/tasks", body=self.task(provider="openai"))[0]  # noqa: E731
        self.assertEqual(post(self.guard), 400)
        chosen = g.Guard(Inner(), token=TOKEN, port=PORT, read_root=self.root, providers=["ollama", "openai"], models=[MODEL])
        self.assertEqual(post(chosen), 200)

    def test_a_cloud_model_of_ollama_is_refused(self):
        # un modello Ollama "...-cloud" gira sui server di ollama.com: il prompt esce dal computer
        status = run_asgi(self.guard, method="POST", path="/wiki/tasks", body=self.task(model="gpt-oss:120b-cloud"))[0]
        self.assertEqual(status, 400)

    def test_source_with_links_is_refused(self):
        src = os.path.join(self.root, "hexyl")
        open(os.path.join(src, "a.txt"), "w").close()
        post = lambda: run_asgi(self.guard, method="POST", path="/wiki/tasks", body=self.task())[0]  # noqa: E731
        self.assertEqual(post(), 200)
        os.symlink("/etc/passwd", os.path.join(src, "passwd"))  # punta a un file dell'utente
        self.assertEqual(post(), 400)
        os.remove(os.path.join(src, "passwd"))
        os.link(os.path.join(src, "a.txt"), os.path.join(src, "b.txt"))  # un file con due nomi
        self.assertEqual(post(), 400)

    def test_chat_and_prepare_follow_the_same_rules_as_tasks(self):
        for path in ("/chat/completions/stream", "/repo/prepare"):
            ok = run_asgi(self.guard, method="POST", path=path, body=self.task())[0]
            bad = run_asgi(self.guard, method="POST", path=path, body=self.task(type="github"))[0]
            nodef = run_asgi(self.guard, method="POST", path=path, body=json.dumps({"repo_url": self.root, "type": "local"}).encode())[0]
            self.assertEqual((ok, bad, nodef), (200, 400, 400), path)  # senza provider upstream userebbe Google

    def test_index_status_is_closed(self):
        self.assertEqual(run_asgi(self.guard, path="/repo/index/status")[0], 404)

    def test_oversized_body_is_413(self):
        status = run_asgi(self.guard, method="POST", path="/wiki/tasks", body=b"{" + b" " * g.MAX_BODY + b"}")[0]
        self.assertEqual(status, 413)


class NetworkGuard(unittest.TestCase):
    def run_py(self, code: str, *args: str, pre: str = ""):
        guard_setup = f"import sys; sys.path.insert(0, {HERE!r}); import guardia_motore as g; import socket; {pre} g.install_network_guard({list(args)!r});"
        return subprocess.run([sys.executable, "-I", "-c", guard_setup + code], capture_output=True, text=True, timeout=30)

    def test_connection_outside_loopback_fails_before_any_packet(self):
        # 192.0.2.1 è un indirizzo di documentazione (RFC 5737): non esce niente
        r = self.run_py("socket.create_connection(('192.0.2.1', 80), timeout=2)")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("vietata", r.stderr)

    def test_name_lookup_outside_loopback_fails(self):
        r = self.run_py("socket.getaddrinfo('api.openai.com', 443)")
        self.assertIn("vietata", r.stderr)

    def test_loopback_still_works(self):
        srv = socket.socket()
        srv.bind(("127.0.0.1", 0))
        srv.listen(1)
        threading.Thread(target=lambda: srv.accept(), daemon=True).start()
        r = self.run_py(f"socket.create_connection(('127.0.0.1', {srv.getsockname()[1]}), timeout=5); print('ok')")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "ok"), r.stderr)

    def test_environment_is_scrubbed_and_values_are_not_reported(self):
        code = (
            "import os; os.environ.update(HTTPS_PROXY='http://127.0.0.1:7890', OPENAI_API_KEY='sk-segreto', GITHUB_TOKEN='ghp_x', KEEP_ME='1');"
            "names = g.scrub_environment();"
            "print(sorted(names)); print(os.environ.get('HTTPS_PROXY'), os.environ.get('OPENAI_API_KEY'), os.environ.get('KEEP_ME'), os.environ.get('PYTHON_DOTENV_DISABLED'))"
        )
        r = subprocess.run([sys.executable, "-I", "-c", f"import sys; sys.path.insert(0, {HERE!r}); import guardia_motore as g;" + code], capture_output=True, text=True, timeout=30)
        names, state = r.stdout.strip().splitlines()
        self.assertIn("HTTPS_PROXY", names)
        self.assertIn("OPENAI_API_KEY", names)
        self.assertNotIn("sk-segreto", r.stdout)
        self.assertEqual(state, "None None 1 1")

    @unittest.skipUnless(LAN_IP, "nessun indirizzo non loopback su questa macchina")
    def test_an_allowed_host_is_bound_to_the_addresses_it_resolved_to(self):
        srv = socket.socket()
        srv.bind((LAN_IP, 0))
        srv.listen(2)
        threading.Thread(target=lambda: srv.accept(), daemon=True).start()
        port = srv.getsockname()[1]
        # il nome finto risolve verso l'indirizzo di questa macchina: la connessione per nome passa,
        # quella verso un altro indirizzo no (192.0.2.1 è di documentazione, RFC 5737)
        fake = (
            "import socket; real = socket.getaddrinfo;"
            f"socket.getaddrinfo = lambda h, p=0, *a, **k: [(socket.AF_INET, socket.SOCK_STREAM, 6, '', ({LAN_IP!r}, p))] if h == 'chiave.test' else real(h, p, *a, **k);"
        )
        r1 = self.run_py(f"socket.create_connection(('chiave.test', {port}), timeout=3); print('ok')", "chiave.test", pre=fake)
        self.assertEqual((r1.returncode, r1.stdout.strip()), (0, "ok"), r1.stderr)
        r2 = self.run_py("socket.create_connection(('192.0.2.1', 80), timeout=2)", "chiave.test", pre=fake)
        self.assertIn("vietata", r2.stderr)

    def test_a_host_the_user_chose_is_allowed(self):
        # .invalid è riservato (RFC 6761): la risoluzione fallisce da sola, senza uscire dalla macchina
        r = self.run_py("socket.getaddrinfo('chiave.example.invalid', 443)", "chiave.example.invalid")
        self.assertNotIn("vietata", r.stderr)
        self.assertIn("gaierror", r.stderr)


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
    """Il motore vero gira dentro uvicorn: una connessione fatta da codice asincrono deve restare vietata.

    Con uvloop (che uvicorn sceglie da solo se c'è) il gancio di audit non vede le connessioni:
    per questo la guardia avvia uvicorn con loop="asyncio". Il test conta quando uvloop è installato
    (ambiente del motore); altrimenti passa comunque.
    """

    def test_async_connection_outside_loopback_is_blocked_inside_uvicorn(self):
        import urllib.request

        tmp = tempfile.mkdtemp(prefix="guardia-e2e-")
        os.makedirs(os.path.join(tmp, "api"))
        open(os.path.join(tmp, "api", "__init__.py"), "w").close()
        with open(os.path.join(tmp, "api", "main.py"), "w") as f:
            f.write(FAKE_APP)
        srv = socket.socket()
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
        try:
            proc.stdin.write(TOKEN + "\n")
            proc.stdin.flush()
            req = urllib.request.Request(f"http://127.0.0.1:{port}/health", headers={"Authorization": f"Bearer {TOKEN}"})
            outcome = None
            for _ in range(60):
                try:
                    outcome = json.loads(urllib.request.urlopen(req, timeout=5).read())["outcome"]
                    break
                except OSError:
                    threading.Event().wait(0.5)
            self.assertEqual(outcome, "blocked")
        finally:
            proc.terminate()
            proc.wait(timeout=10)


if __name__ == "__main__":
    unittest.main()
