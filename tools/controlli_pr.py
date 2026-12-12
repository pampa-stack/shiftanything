#!/usr/bin/env python3
"""I controlli delle PR su VPS al posto delle GitHub Actions (spec: specs/controlli-pr-su-vps/spec.md).

Per ogni PR aperta con ramo dello stesso repo, autore in elenco e testa senza esito, estrae la testa, prepara le
dipendenze (rete accesa, nessun codice della PR), fa girare i passi in contenitori Docker senza rete e senza segreti,
li confronta col punto da cui la PR è partita e scrive commit status con il link al log.

Si lancia da `deploy/controlli-pr.sh`, che tiene il blocco e porta la copia dedicata al ramo principale. Solo libreria
standard; `gh`, `git` e `docker` sono programmi esterni, mai lanciati con una shell.
Uscite: 0 giro finito (anche con PR rosse), 6 poco spazio su disco, 7 `gh` o `docker` non utilizzabili, 8 immagine mancante.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
import tomllib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

SUMMARY = "vps/controlli"
EDITION = "edizione"
EDITION_CONTEXT = f"vps/{EDITION}"
IMAGE = "shiftanything-controlli-pr"
LABEL = "controlli-pr"
MAX_ATTEMPTS = 3
GB = 2**30
LOG_HEAD = 8 * 2**20
LOG_TAIL = 8 * 2**20
LINE_LIMIT = 2000
CACHE_MAX_AGE = 7 * 24 * 3600
LOG_STEP_LIMIT = 120_000
MAX_DESCRIPTION = 140
IMAGE_MAX_AGE = 7 * 24 * 3600
SAFE_REF = re.compile(r"^[A-Za-z0-9._/-]{1,200}$")
SAFE_SHA = re.compile(r"^[0-9a-f]{40}$")
NO_COMPARE = re.compile(r"^SENZA-CONFRONTO: (.+)$", re.M)
NO_COMPARE_STEPS = ("verifica-mcp", EDITION, "catture")  # gli unici passi che possono dire «senza confronto»; per gli altri una riga così non conta
SAFE_PIN = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.-]*==[A-Za-z0-9][A-Za-z0-9_.!+-]*$")
SAFE_MIRROR = re.compile(r"^https?://[A-Za-z0-9.-]+(:\d+)?(/[A-Za-z0-9._/-]*)?$")
SAFE_PATH = re.compile(r"^/[A-Za-z0-9_./+-]+$")
ALLOWED_SOURCES = ("registry+https://github.com/rust-lang/crates.io-index", "git+https://github.com/storytold/")
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")
CONTAINER_PATHS = ((re.compile(r"/cargo/registry/src/[^/]+/"), "registry/"), (re.compile(r"/cargo/git/checkouts/"), "git/"),
                   (re.compile(r"/work/"), ""), (re.compile(r"/target/"), "target/"))


class Stop(Exception):
    """Fine del giro con un codice di uscita."""

    def __init__(self, code: int, message: str):
        super().__init__(message)
        self.code = code
        self.message = message


@dataclass(frozen=True)
class Step:
    key: str
    kind: str
    script: str
    needs: tuple[str, ...] = ()
    merged: bool = False  # gira sul risultato dell'unione con il ramo base, non sulla testa della PR

    @property
    def context(self) -> str:
        return f"vps/{self.key}"


CLIPPY = "cargo clippy --workspace --all-targets --locked --message-format=short -- -D warnings"
WINDOWS = "--features windows-lifecycle --target x86_64-pc-windows-gnu --locked"

# Una riga `SENZA-CONFRONTO: ...` nell'uscita di un passo che fallisce dice cosa è rotto e dice che il passo non si confronta col ramo
# base: un controllo che deve essere sempre verde (il ponte MCP, l'edizione dell'elenco) non diventa verde perché era rotto anche prima.
# Il Python del venv è un parametro per poter provare lo spezzone fuori da Docker (tools/tests/test_controlli_pr_passi.py).
PONTE_TESTS = """
if [ -f tools/tests/test_verify_mcp_ponte.py ]; then
{python} - <<'PY' || rc=1
import sys, unittest
suite = unittest.defaultTestLoader.discover("tools/tests", pattern="test_verify_mcp_ponte.py")
result = unittest.TextTestRunner(verbosity=2).run(suite)
if result.skipped or result.expectedFailures or result.testsRun == 0:
    print("SENZA-CONFRONTO: test_verify_mcp_ponte saltati, attesi come rotti o assenti (nel venv c'e' mcp: devono girare davvero)")
    sys.exit(1)
if not result.wasSuccessful():
    print("SENZA-CONFRONTO: test_verify_mcp_ponte falliti")
    sys.exit(1)
PY
fi
"""
# I due controlli girano sempre tutti e due: il log di un rosso dice se è rotto `verify_mcp.py`, il ponte o entrambi.
VERIFICA_MCP = ('python3 -m venv /tmp/venv && /tmp/venv/bin/pip install --no-index --find-links /wheels --quiet $CONTROLLI_PINS || exit 1\n'
                "rc=0\n/tmp/venv/bin/python tools/verify_mcp.py || rc=1" + PONTE_TESTS.format(python="/tmp/venv/bin/python") + "exit $rc")
# I tre controlli dell'edizione dell'elenco (#96). Ognuno gira solo se il suo file c'è nell'albero unito (un ramo base vecchio non li ha).
# Il filtro di cargo che non trova nessun test uscirebbe 0: si chiede almeno una riga `test result: ok. N passed` con N > 0.
EDITION_SCRIPT = """rc=0
if [ -f tools/catalogo_remoto.py ]; then
  python3 tools/catalogo_remoto.py check || { echo 'SENZA-CONFRONTO: catalogo_remoto.py check'; rc=1; }
fi
if [ -f tools/tests/test_catalogo_remoto.py ]; then
  python3 -m unittest discover -s tools/tests -p test_catalogo_remoto.py || { echo 'SENZA-CONFRONTO: test_catalogo_remoto.py'; rc=1; }
fi
if [ -f crates/core/src/shift_catalog.rs ]; then
  cargo test -p artcraft-launcher-core --locked --message-format=short shift_catalog 2>&1 | tee /tmp/edizione-rust.log; code=${PIPESTATUS[0]}
  if [ $code -ne 0 ]; then echo 'SENZA-CONFRONTO: cargo test shift_catalog'; rc=1
  elif ! grep -Eq 'test result: ok\\. [1-9][0-9]* passed' /tmp/edizione-rust.log; then echo 'SENZA-CONFRONTO: cargo test shift_catalog non ha eseguito nessun test'; rc=1; fi
fi
exit $rc"""
# Il controllo delle catture (#108) sull'albero della PR. Lo script e l'elenco delle eccezioni sono quelli del ramo principale della copia
# dedicata (`TRUSTED_FILES`, sovrascritti dopo l'estrazione): una PR non li può cambiare per passare. Un'immagine con la misura di uno schermo
# passa solo con una provenienza nell'albero. La storia dei commit non c'è qui (niente `.git`): la guarda `vps/catture-storia`
# (tools/controlli_catture_pr.py). Mai confrontato col ramo base: un'immagine vietata è rossa anche se c'era già.
CATTURE_SCRIPT = """if [ ! -f tools/controllo_catture.py ]; then echo 'SENZA-CONFRONTO: catture: tools/controllo_catture.py non c e'; exit 1; fi
output=$(python3 -I tools/controllo_catture.py albero 2>&1); code=$?
printf '%s\\n' "$output"
if [ $code -ne 0 ]; then
  first=$(printf '%s\\n' "$output" | grep -m1 -E '^  .*: \\[(schermo|macos|nome|sconosciuta)\\] ' | sed 's/^ *//')
  if [ -z "$first" ]; then first=$(printf '%s\\n' "$output" | grep -m1 -v '^$' | sed 's/^ *//'); fi
  echo "SENZA-CONFRONTO: catture: ${first:-uscita $code}"
fi
exit $code"""
TRUSTED_FILES = ("tools/controllo_catture.py", "tools/catture-eccezioni.json")
STEPS = (
    Step("test-python", "unittest", "python3 -m unittest discover -s tools/tests -p 'test_*.py'"),
    Step("verifica-mcp", "plain", VERIFICA_MCP, ("wheels",)),
    Step("rust-fmt", "fmt", "cargo fmt --all --check", ("cargo",)),
    Step("rust-clippy", "cargo", CLIPPY, ("cargo",)),
    Step("rust-test", "cargo", "cargo test --workspace --locked --no-fail-fast --message-format=short", ("cargo",)),
    Step("wasm", "cargo", "rc=0; cargo xtask wasm || rc=1; cargo clippy -p artcraft-launcher-core -p artcraft-launcher-web "
         "--target wasm32-unknown-unknown --locked --message-format=short -- -D warnings || rc=1; exit $rc", ("cargo",)),
    Step("windows", "cargo", f"rc=0; cargo clippy -p shiftanything-tauri-proof --all-targets {WINDOWS} --message-format=short -- -D warnings || rc=1; "
         f"cargo test -p shiftanything-tauri-proof --no-run {WINDOWS} --message-format=short || rc=1; exit $rc", ("cargo",)),
    Step("windows-clippy", "cargo", "cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu --locked --message-format=short -- -D warnings",
         ("cargo",)),
    Step("catture", "plain", CATTURE_SCRIPT),
    Step(EDITION, "plain", EDITION_SCRIPT, ("cargo",), merged=True),
)


# ---------------------------------------------------------------- funzioni pure

def clean_text(text: str) -> str:
    """Toglie i codici ANSI e i percorsi interni al contenitore (il log si pubblica)."""
    text = ANSI.sub("", text).replace("\r\n", "\n").replace("\r", "\n")
    for pattern, replacement in CONTAINER_PATHS:
        text = pattern.sub(replacement, text)
    return text


def extract_keys(kind: str, text: str) -> Counter:
    """Le righe che dicono cosa è rotto, contate. Niente righe e colonne: si spostano quando cambia il file."""
    keys: Counter = Counter()
    lines = [line[:LINE_LIMIT] for line in clean_text(text).split("\n")]
    if kind == "unittest":
        for line in lines:
            if re.match(r"^(FAIL|ERROR): ", line):
                keys[line.strip()] += 1
    elif kind == "fmt":
        for line in lines:
            match = re.match(r"^Diff in (.+?)(?::\d+)?:?$", line)
            if match:
                keys[f"fmt: {match.group(1)}"] += 1
            elif line.startswith("error"):
                keys[f"fmt: {line.strip()}"] += 1
    elif kind == "cargo":
        binary_now = ""
        for index, line in enumerate(lines):
            stripped = line.strip()
            if stripped.startswith("Running ") and stripped.endswith(")") and "(" in stripped:
                binary_now = re.sub(r"-[0-9a-f]{12,}$", "", Path(stripped[stripped.rindex("(") + 1:-1]).name)
                continue
            if stripped.startswith("Doc-tests "):
                binary_now = stripped.replace("Doc-tests ", "doc-tests ", 1)[:80]
                continue
            short = re.match(r"^(\S[^:]*?):\d+:\d+: error(?:\[[^\]]+\])?: (.*)$", line)
            if short:
                keys[f"{short.group(1)}: {short.group(2).strip()}"] += 1
                continue
            long = re.match(r"^error(?:\[[^\]]+\])?: (.*)$", line)
            if long and not long.group(1).startswith(("could not compile", "test failed", "process didn't exit")):
                where = next((re.match(r"^\s+--> (.+?):\d+:\d+", item) for item in lines[index + 1:index + 4] if "-->" in item), None)
                keys[f"{where.group(1) if where else '?'}: {long.group(1).strip()}"] += 1
                continue
            compile_error = re.match(r"^error: could not compile (`[^`]+`) \(([^)]*)\)", line)
            if compile_error:
                keys[f"non compila: {compile_error.group(1)} ({compile_error.group(2)})"] += 1
                continue
            failed = re.match(r"^test (.+) \.\.\. FAILED$", line)
            if failed:
                keys[f"test {failed.group(1)}" + (f" [{binary_now}]" if binary_now else "")] += 1
                continue
            abnormal = re.search(r"process didn't exit successfully: `([^`\n]{0,300})` \(([^)\n]{0,100})\)", line)
            if abnormal:
                binary = re.sub(r"-[0-9a-f]{12,}$", "", Path(abnormal.group(1).split()[0]).name)
                keys[f"uscita anomala: {binary} ({abnormal.group(2)})"] += 1
    return keys


def unittest_count(text: str) -> int | None:
    match = re.search(r"^Ran (\d+) tests?", clean_text(text), re.M)
    return int(match.group(1)) if match else None


def safe_description(text: str) -> str:
    text = re.sub(r"[^\w .,:/()\[\]`'+-]", "?", text)
    return text if len(text) <= MAX_DESCRIPTION else text[:MAX_DESCRIPTION - 1] + "…"


@dataclass
class Run:
    """L'esito di un passo: `ok`, `fail` (il passo dice che qualcosa è rotto) o `error` (non si sa: infrastruttura)."""

    status: str
    seconds: float = 0.0
    reason: str = ""
    keys: Counter = field(default_factory=Counter)
    log: str = ""


def judge(head: Run, base: Run | None) -> tuple[str, str]:
    """Stato e descrizione di un passo, col confronto con il punto da cui la PR è partita."""
    if head.status == "ok":
        return "success", f"ok in {format_seconds(head.seconds)}"
    if head.status == "error":
        return "error", head.reason or "non eseguito"
    if head.reason:
        return "failure", head.reason
    if not head.keys:
        return "failure", "fallisce" + (", anche sul ramo base" if base and base.status == "fail" else "") + ", nessun dettaglio da confrontare"
    if base is None or base.status == "error":
        return "failure", f"{sum(head.keys.values())} errori; ramo base non confrontabile"
    new = head.keys - (base.keys if base.status == "fail" else Counter())
    if not new:
        return "success", f"già rotto sul ramo base: {sum(head.keys.values())}"
    first = sorted(new)[0]
    return "failure", f"{sum(new.values())} nuovi, per esempio: {first}"


def merge_verdict(verdict: tuple[str, str], tip: str) -> tuple[str, str]:
    """Lo status del passo sull'unione dice con quale punta del ramo base è stato fatto: quando il ramo si muove si sa che va rifatto."""
    return verdict[0], f"{merge_marker(tip)} {verdict[1]}"


def merge_marker(tip: str) -> str:
    return f"unione con {tip[:12] or '?'}:"


def edition_due(statuses: list[dict], tip: str) -> bool:
    """Lo status dell'edizione va rifatto se manca, se è stato scritto con un'altra punta del ramo base, o se è un `error`
    con la punta di adesso e i tentativi non sono finiti (al massimo MAX_ATTEMPTS per punta)."""
    entries = [item for item in statuses if item.get("context") == EDITION_CONTEXT]
    if not entries:
        return True
    marker = merge_marker(tip)
    if not str(entries[0].get("description", "")).startswith(marker):
        return True
    if entries[0].get("state") == "error":
        return sum(1 for item in entries if item.get("state") == "error" and str(item.get("description", "")).startswith(marker)) < MAX_ATTEMPTS
    return False


def summarize(results: dict[str, tuple[str, str]]) -> tuple[str, str]:
    states = [state for state, _ in results.values()]
    failed = [key for key, (state, _) in results.items() if state == "failure"]
    errors = [key for key, (state, _) in results.items() if state == "error"]
    known = sum(1 for state, text in results.values() if state == "success" and text.startswith("già rotto"))
    state = "failure" if failed else "error" if errors else "success"
    parts = [f"{states.count('success')} su {len(states)} ok"]
    if known:
        parts.append(f"{known} già rotti sul ramo base")
    if failed:
        parts.append("falliti: " + " ".join(failed))
    if errors:
        parts.append("non eseguiti: " + " ".join(errors))
    return state, ", ".join(parts)


def format_seconds(seconds: float) -> str:
    minutes, rest = divmod(int(seconds), 60)
    return f"{minutes} min {rest} s" if minutes else f"{rest} s"


def eligible(pull: dict, repo: str, authors: frozenset[str]) -> dict | None:
    """Una PR si controlla solo se il ramo è dello stesso repo (mai fork) e l'autore è in elenco."""
    head, base = pull.get("head") or {}, pull.get("base") or {}
    head_repo, base_repo = head.get("repo") or {}, base.get("repo") or {}
    if pull.get("state") != "open" or not head_repo or not base_repo:
        return None
    if head_repo.get("id") != base_repo.get("id") or head_repo.get("fork") or str(base_repo.get("full_name", "")).lower() != repo.lower():
        return None
    if (pull.get("user") or {}).get("login") not in authors:
        return None
    if not SAFE_SHA.match(str(head.get("sha", ""))) or not SAFE_REF.match(str(base.get("ref", ""))) or not isinstance(pull.get("number"), int):
        return None
    return {"number": pull["number"], "sha": head["sha"], "base_ref": base["ref"], "updated": str(pull.get("updated_at", ""))}


def decide(statuses: list[dict]) -> str:
    """`fatto`, `fare` o `troppi` guardando gli status della testa (il più recente per primo)."""
    summary = [item for item in statuses if item.get("context") == SUMMARY]
    if not summary:
        return "fare"
    latest = summary[0].get("state")
    if latest in ("success", "failure"):
        return "fatto"
    attempts = max(sum(1 for item in summary if item.get("state") == state) for state in ("pending", "error"))
    if attempts >= MAX_ATTEMPTS:
        return "troppi" if latest == "pending" else "fatto"
    return "fare"


def lock_problems(lock_text: str) -> list[str]:
    """Sorgenti di `Cargo.lock` che non sono crates.io né storytold: non si scaricano mai. Il file si legge come TOML."""
    try:
        data = tomllib.loads(lock_text)
    except tomllib.TOMLDecodeError:
        return ["Cargo.lock illeggibile"]
    packages = list(data.get("package", [])) + list((data.get("patch") or {}).get("unused", []))
    bad = {str(item["source"]) for item in packages if isinstance(item, dict) and item.get("source") and not str(item["source"]).startswith(ALLOWED_SOURCES)}
    return sorted(re.sub(r"^(\w+\+https?://[^/?#]+).*$", r"\1", item) for item in bad)


def read_pins(source: Path) -> list[str]:
    """Le ruote Python fissate nell'intestazione di `tools/verify_mcp.py`: solo `nome==versione`."""
    path = source / "tools" / "verify_mcp.py"
    if not path.is_file():
        return []
    match = re.search(r"^# dependencies = \[(.*?)\]\s*$", path.read_text(encoding="utf-8", errors="replace"), re.M)
    pins = re.findall(r'"([^"]*)"', match.group(1)) if match else []
    for pin in pins:
        if not SAFE_PIN.match(pin):
            raise ValueError(f"ruota non ammessa in verify_mcp.py: {pin[:40]}")
    return pins


def json_pages(text: str) -> list:
    """`gh api --paginate` stampa una lista JSON per pagina, una dopo l'altra: le unisce."""
    decoder, index, items = json.JSONDecoder(), 0, []
    while index < len(text):
        if text[index].isspace():
            index += 1
            continue
        page, index = decoder.raw_decode(text, index)
        items.extend(page if isinstance(page, list) else [page])
    return items


def trim_log(text: str, limit: int = LOG_STEP_LIMIT) -> str:
    if len(text) <= limit:
        return text
    return text[:limit // 3] + f"\n[... {len(text) - limit} caratteri tolti ...]\n" + text[-(limit - limit // 3):]


# ---------------------------------------------------------------- configurazione

@dataclass(frozen=True)
class Config:
    repo: str
    copy: Path
    state: Path
    authors: frozenset[str]
    max_prs: int = 4
    only: int | None = None
    force: bool = False
    dry_run: bool = False
    step_timeout: int = 45 * 60
    pr_timeout: int = 2 * 3600
    cycle_timeout: int = 3 * 3600
    min_free_data: int = 10 * GB
    min_free_root: int = 6 * GB
    abort_free_data: int = 4 * GB
    target_cap: int = 15 * GB
    cargo_cap: int = 6 * GB
    memory: str = "8g"
    cpus: str = "4"


def env_int(name: str, default: int) -> int:
    value = os.environ.get(name, "")
    return int(value) if value.isdigit() else default


def config_from(args: argparse.Namespace) -> Config:
    state = Path(args.stato)
    if not SAFE_PATH.match(str(state)) or not SAFE_PATH.match(str(Path(args.copia))):
        raise Stop(2, "i percorsi di copia e stato devono essere assoluti e senza caratteri speciali")
    return Config(
        repo=args.repo, copy=Path(args.copia), state=state,
        authors=frozenset(args.autori.split()), max_prs=args.max_pr, only=args.solo, force=args.forza, dry_run=args.dry_run,
        step_timeout=env_int("CONTROLLI_TEMPO_PASSO", 45 * 60), pr_timeout=env_int("CONTROLLI_TEMPO_PR", 2 * 3600),
        cycle_timeout=env_int("CONTROLLI_TEMPO_GIRO", 3 * 3600),
        min_free_data=env_int("CONTROLLI_LIBERO_DATI_GB", 10) * GB, min_free_root=env_int("CONTROLLI_LIBERO_RADICE_GB", 6) * GB,
        abort_free_data=env_int("CONTROLLI_LIBERO_STOP_GB", 4) * GB,
        target_cap=env_int("CONTROLLI_TETTO_TARGET_GB", 15) * GB, cargo_cap=env_int("CONTROLLI_TETTO_CARGO_GB", 6) * GB,
        memory=os.environ.get("CONTROLLI_MEMORIA", "8g"), cpus=os.environ.get("CONTROLLI_CPU", "4"))


# ---------------------------------------------------------------- programmi esterni

def tool_env() -> dict[str, str]:
    """Ambiente ridotto per docker e git: niente token, niente variabili della sessione."""
    keep = ("PATH", "HOME", "DOCKER_HOST", "DOCKER_CONFIG", "XDG_RUNTIME_DIR", "LANG", "LC_ALL")
    return {key: os.environ[key] for key in keep if key in os.environ}


def run_tool(command: list[str], *, timeout: int = 300, env: dict[str, str] | None = None, cwd: Path | None = None,
             check: bool = True) -> subprocess.CompletedProcess:
    result = subprocess.run(command, capture_output=True, text=True, timeout=timeout, env=env if env is not None else tool_env(),
                            cwd=cwd, check=False)
    if check and result.returncode != 0:
        raise RuntimeError(f"{command[0]} {' '.join(command[1:3])}: {result.stderr.strip()[:300]}")
    return result


def gh_api(args: list[str], *, timeout: int = 120) -> str:
    result = subprocess.run(["gh", "api", *args], capture_output=True, text=True, timeout=timeout, check=False)
    if result.returncode != 0:
        raise RuntimeError(f"gh api {args[-1][:80]}: {result.stderr.strip()[:300]}")
    return result.stdout


def git(copy: Path, *args: str, env_extra: dict[str, str] | None = None, check: bool = True) -> subprocess.CompletedProcess:
    env = {**tool_env(), "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null", "GIT_TERMINAL_PROMPT": "0", **(env_extra or {})}
    return run_tool(["git", "-C", str(copy), *args], env=env, check=check, timeout=900)


def remove_tree(path: Path) -> None:
    """Cancella una cartella (o un file, o un collegamento) anche se il codice della PR ne ha tolto i permessi dentro il contenitore.

    Non segue mai i collegamenti simbolici. Se qualcosa resta, solleva l'errore: non si va avanti con una cartella sporca."""
    path = Path(path)
    if path.is_symlink() or path.is_file():
        path.unlink()
        return
    if not path.exists():
        return
    folders, stack = [], [str(path)]
    while stack:
        folder = stack.pop()
        os.chmod(folder, 0o700)
        folders.append(folder)
        with os.scandir(folder) as entries:
            items = list(entries)
        for entry in items:
            if entry.is_dir(follow_symlinks=False):
                stack.append(entry.path)
            else:
                os.unlink(entry.path)
    for folder in reversed(folders):
        os.rmdir(folder)


def sanitize_links(tree: Path) -> int:
    """Toglie dall'albero estratto i collegamenti simbolici che escono dall'albero o non portano a niente: sull'host e nel contenitore
    (dove l'albero sta in /work) devono dire la stessa cosa, e un file letto dall'host non deve poter finire altrove."""
    root, removed = os.path.realpath(tree), 0
    for folder, folders, files in os.walk(tree):
        for name in folders + files:
            link = os.path.join(folder, name)
            if not os.path.islink(link):
                continue
            inside = not os.path.isabs(os.readlink(link)) and os.path.exists(link) and (os.path.realpath(link) + os.sep).startswith(root + os.sep)
            if not inside:
                os.unlink(link)
                removed += 1
    return removed


def free_bytes(path: Path) -> int:
    return shutil.disk_usage(path).free


def dir_bytes(path: Path) -> int:
    if not path.exists():
        return 0
    result = subprocess.run(["du", "-sk", str(path)], capture_output=True, text=True, check=False, env=tool_env())
    try:
        return int(result.stdout.split()[0]) * 1024
    except (IndexError, ValueError):
        return 0


# ---------------------------------------------------------------- il giro

class Checker:
    def __init__(self, cfg: Config):
        self.cfg = cfg
        self.started = time.monotonic()
        self.work = cfg.state / "lavoro"
        self.cargo = cfg.state / "cargo"
        self.logs = cfg.state / "log"
        self.image_id = ""
        self.counter = 0
        self.tips: dict[str, str] = {}

    # --- preparazione dell'ambiente
    def say(self, text: str) -> None:
        print(text, flush=True)

    def ensure_image(self) -> None:
        dockerfile = self.cfg.copy / "deploy" / "controlli-pr" / "Dockerfile"
        digest = hashlib.sha256(dockerfile.read_bytes()).hexdigest()
        inspect = run_tool(["docker", "image", "inspect", IMAGE, "--format", "{{index .Config.Labels \"dockerfile.sha256\"}} {{index .Config.Labels \"built.epoch\"}} {{.Id}}"],
                           check=False)
        have = inspect.stdout.split() if inspect.returncode == 0 else []
        old_id = ""
        fresh = len(have) == 3 and have[0] == digest and have[1].isdigit() and time.time() - int(have[1]) < IMAGE_MAX_AGE
        if not fresh:
            self.say("Immagine da costruire o aggiornare")
            old_id = run_tool(["docker", "image", "inspect", IMAGE, "--format", "{{.Id}}"], check=False).stdout.strip()
            mirror = os.environ.get("CONTROLLI_APT_MIRROR", "")
            if mirror and not SAFE_MIRROR.match(mirror):
                raise Stop(8, "CONTROLLI_APT_MIRROR non è un indirizzo http(s) semplice")
            build = run_tool(["docker", "build", "--pull", "--no-cache", "--label", f"dockerfile.sha256={digest}", "--label", f"built.epoch={int(time.time())}",
                              *(["--build-arg", f"APT_MIRROR={mirror}"] if mirror else []), "-t", IMAGE, str(dockerfile.parent)], timeout=1800, check=False)
            if build.returncode != 0:
                if not have:
                    raise Stop(8, f"Immagine {IMAGE} non costruita: {build.stderr.strip()[-300:]}")
                self.say("Immagine non aggiornata, si usa quella che c'è: " + build.stderr.strip()[-200:])
        inspect = run_tool(["docker", "image", "inspect", IMAGE, "--format", "{{.Id}}"], check=False)
        if inspect.returncode != 0:
            raise Stop(8, f"Immagine {IMAGE} assente")
        if not fresh and old_id and old_id != inspect.stdout.strip():
            run_tool(["docker", "rmi", old_id], check=False)  # l'immagine di prima resterebbe senza nome: 3,6 GB su una radice quasi piena
        self.image_id = inspect.stdout.strip().replace("sha256:", "")[:12]

    def guard_disk(self) -> None:
        self.cfg.state.mkdir(parents=True, exist_ok=True)
        data, root = free_bytes(self.cfg.state), free_bytes(Path("/var/lib/docker") if Path("/var/lib/docker").exists() else Path("/"))
        if data < self.cfg.min_free_data or root < self.cfg.min_free_root:
            raise Stop(6, f"Poco spazio: {data // GB} GB liberi sullo stato (servono {self.cfg.min_free_data // GB}), "
                          f"{root // GB} GB sulla radice di Docker (servono {self.cfg.min_free_root // GB})")

    def remove_orphans(self) -> None:
        found = run_tool(["docker", "ps", "-aq", "--filter", f"label={LABEL}"], check=False).stdout.split()
        if found:
            run_tool(["docker", "rm", "-f", *found], check=False)
            self.say(f"Contenitori rimasti da un giro morto: {len(found)}, tolti")

    # --- GitHub
    def list_prs(self) -> list[dict]:
        pulls = json_pages(gh_api(["--paginate", f"repos/{self.cfg.repo}/pulls?state=open&per_page=100"]))
        found = [info for info in (eligible(pull, self.cfg.repo, self.cfg.authors) for pull in pulls) if info]
        return sorted(found, key=lambda info: info["updated"], reverse=True)

    def statuses(self, sha: str) -> list[dict]:
        return json_pages(gh_api(["--paginate", f"repos/{self.cfg.repo}/commits/{sha}/statuses?per_page=100"]))  # tutte le pagine: i ricontrolli ne scrivono sempre di nuovi

    def post(self, sha: str, context: str, state: str, description: str, url: str = "") -> None:
        description = safe_description(description)
        if self.cfg.dry_run:
            self.say(f"[prova] {sha[:7]} {context} {state}: {description} {url}")
            return
        args = ["-X", "POST", f"repos/{self.cfg.repo}/statuses/{sha}", "-f", f"state={state}", "-f", f"context={context}", "-f", f"description={description}"]
        if url:
            args += ["-f", f"target_url={url}"]
        try:
            gh_api(args)
        except RuntimeError as error:
            self.say(f"Status non scritto ({context}): {error}")

    def upload_log(self, number: int, sha: str, text: str, name: str = "") -> str:
        self.logs.mkdir(parents=True, exist_ok=True)
        path = self.logs / f"pr-{number}-{sha[:7]}{name}.log"
        path.write_text(text, encoding="utf-8")
        for old in sorted(self.logs.glob("pr-*.log"), key=lambda item: item.stat().st_mtime)[:-30]:
            old.unlink()
        if self.cfg.dry_run:
            return ""
        result = subprocess.run(["gh", "gist", "create", "--desc", f"Controlli della PR {number} su {sha[:7]}", str(path)],
                                capture_output=True, text=True, timeout=120, check=False)
        lines = result.stdout.strip().split("\n")
        return lines[-1] if result.returncode == 0 and lines[-1].startswith("https://") else ""

    # --- contenitori
    def container_command(self, name: str, *, network: bool, mounts: list[tuple[Path, str, bool]], env: dict[str, str], script: str) -> list[str]:
        command = ["docker", "run", "--rm", "--init", "--name", name, "--label", LABEL, "--log-driver", "none", "--user", f"{os.getuid()}:{os.getgid()}",
                   "--cap-drop", "ALL", "--security-opt", "no-new-privileges", "--memory", self.cfg.memory, "--memory-swap", self.cfg.memory,
                   "--cpus", self.cfg.cpus, "--cpu-shares", "128", "--pids-limit", "4096", "--oom-score-adj", "1000", "--stop-timeout", "5",
                   "--read-only", "--tmpfs", "/tmp:rw,exec,size=3g", "--tmpfs", "/cargo:rw,exec,size=256m,mode=1777", "-w", "/work"]
        if not network:
            command += ["--network", "none"]
        for source, target, readonly in mounts:
            if not SAFE_PATH.match(str(source)):
                raise ValueError(f"percorso non ammesso: {source}")
            command += ["--mount", f"type=bind,src={source},dst={target}" + (",readonly" if readonly else "")]
        for key, value in env.items():
            command += ["-e", f"{key}={value}"]
        return command + [IMAGE, "bash", "-c", "set -o pipefail; " + script]

    def cargo_mounts(self) -> list[tuple[Path, str, bool]]:
        """Solo `registry` e `git` della cache si salvano: `bin` e `config.toml` di CARGO_HOME stanno in memoria e muoiono col contenitore."""
        for name in ("registry", "git"):
            (self.cargo / name).mkdir(parents=True, exist_ok=True)
        return [(self.cargo / "registry", "/cargo/registry", False), (self.cargo / "git", "/cargo/git", False)]

    def container_env(self, step_key: str, role: str, pins: list[str]) -> dict[str, str]:
        return {"HOME": "/tmp", "CARGO_HOME": "/cargo", "RUSTUP_TOOLCHAIN": "stable", "CARGO_TARGET_DIR": "/target", "CARGO_NET_OFFLINE": "true",
                "CARGO_INCREMENTAL": "0", "CARGO_TERM_COLOR": "never", "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
                "NO_COLOR": "1", "TERM": "dumb", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "PYTHONDONTWRITEBYTECODE": "1", "CONTROLLI_STEP": step_key, "CONTROLLI_ROLE": role,
                "CONTROLLI_PINS": " ".join(pins)}

    def run_container(self, command: list[str], name: str, timeout: float, log_path: Path) -> tuple[int | None, str]:
        """Lancia il contenitore, scrive il log (con tetto), controlla tempo e spazio. Restituisce (uscita, motivo di errore)."""
        log_path.parent.mkdir(parents=True, exist_ok=True)
        process = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=tool_env())

        def drain() -> None:
            """Tiene l'inizio e la fine dell'output: le righe che decidono (riassunto dei test, errori di compilazione) stanno in fondo."""
            written, tail, dropped = 0, bytearray(), False
            with log_path.open("wb") as handle:
                for chunk in iter(lambda: process.stdout.read(65536), b""):
                    if written < LOG_HEAD:
                        take = chunk[:LOG_HEAD - written]
                        handle.write(take)
                        handle.flush()
                        written += len(take)
                        chunk = chunk[len(take):]
                    if chunk:
                        tail += chunk
                        if len(tail) > LOG_TAIL:
                            del tail[:len(tail) - LOG_TAIL]
                            dropped = True
                if tail:
                    if dropped:
                        handle.write(b"\n[... output troncato ...]\n")
                    handle.write(bytes(tail))

        reader = threading.Thread(target=drain, daemon=True)
        reader.start()
        deadline, reason = time.monotonic() + timeout, ""
        poll = float(os.environ.get("CONTROLLI_SONDA", "20"))
        while process.poll() is None:
            try:
                process.wait(timeout=poll)
            except subprocess.TimeoutExpired:
                pass
            if process.poll() is not None:
                break
            if time.monotonic() > deadline:
                reason = "tempo scaduto"
            elif free_bytes(self.cfg.state) < self.cfg.abort_free_data:
                reason = "disco quasi pieno"
            if reason:
                run_tool(["docker", "kill", name], check=False, timeout=60)
                break
        try:
            code = process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            process.kill()
            code = process.wait()
        reader.join(timeout=30)
        if not reason and code == 137:
            reason = "fermato dal sistema (memoria esaurita?)"
        if not reason and code in (125, 126, 127):
            reason = f"docker non ha lanciato il passo (uscita {code})"
        return code, reason

    def budget(self, pr_deadline: float) -> float:
        now = time.monotonic()
        return min(self.cfg.step_timeout, pr_deadline - now, self.started + self.cfg.cycle_timeout - now)

    def prepare(self, role: str, base: Path, pins: list[str], pr_deadline: float, fetch_cargo: bool = True) -> str:
        """Rete accesa, nessun codice della PR: scarica dipendenze Rust e ruote Python. Restituisce il motivo del fallimento, o vuoto."""
        self.cargo.mkdir(parents=True, exist_ok=True)
        wheels = base / "wheels"
        wheels.mkdir(exist_ok=True)
        parts = (["cargo fetch --locked"] if fetch_cargo else []) + (
            ["python3 -m pip download --quiet --only-binary=:all: --index-url https://pypi.org/simple --dest /wheels -- " + " ".join(pins)] if pins else [])
        if not parts:
            return ""
        script = " && ".join(parts)
        mounts = [(base / "src", "/work", True), *self.cargo_mounts(), (wheels, "/wheels", False)]
        env = {**self.container_env("prepare", role, pins), "CARGO_NET_OFFLINE": "false", "PIP_CONFIG_FILE": "/dev/null", "PIP_DISABLE_PIP_VERSION_CHECK": "1"}
        self.counter += 1
        name = f"controlli-{os.getpid()}-{self.counter}"
        timeout = self.budget(pr_deadline)
        if timeout <= 0:
            return "tempo del giro scaduto"
        code, reason = self.run_container(self.container_command(name, network=True, mounts=mounts, env=env, script=script), name, timeout, base / "prepare.log")
        if reason or code != 0:
            return reason or "preparazione delle dipendenze fallita: " + clean_text((base / "prepare.log").read_text(errors="replace"))[-200:].replace("\n", " ")
        return ""

    def run_step(self, role: str, step: Step, base: Path, pins: list[str], pr_deadline: float, prepared: dict[str, str]) -> Run:
        for need in step.needs:
            if prepared.get(need):
                return Run("error", reason=prepared[need][:100])
        timeout = self.budget(pr_deadline)
        if timeout <= 0:
            return Run("error", reason="tempo del giro scaduto")
        target = self.cfg.state / "target" / role
        target.mkdir(parents=True, exist_ok=True)
        mounts = [(base / "src", "/work", False), *self.cargo_mounts(), (target, "/target", False), (base / "wheels", "/wheels", True)]
        self.counter += 1
        name = f"controlli-{os.getpid()}-{self.counter}"
        log_path = base / f"{step.key}.log"
        started = time.monotonic()
        code, reason = self.run_container(self.container_command(name, network=False, mounts=mounts, env=self.container_env(step.key, role, pins), script=step.script),
                                          name, timeout, log_path)
        seconds = time.monotonic() - started
        text = log_path.read_text(encoding="utf-8", errors="replace") if log_path.exists() else ""
        shown = trim_log(clean_text(text))
        if reason:
            return Run("error", seconds, reason, log=shown)
        count = unittest_count(text) if step.kind == "unittest" else None
        if code == 0 and count == 0:
            return Run("fail", seconds, keys=Counter({"nessun test eseguito": 1}), log=shown)
        if code == 0:
            return Run("ok", seconds, log=shown)
        fixed = NO_COMPARE.findall(clean_text(text)) if step.key in NO_COMPARE_STEPS else []
        if fixed:  # il passo dice da solo cosa è rotto e che non si confronta col ramo base
            return Run("fail", seconds, reason=", ".join(item.strip() for item in fixed)[:100], log=shown)
        return Run("fail", seconds, keys=extract_keys(step.kind, text), log=shown)

    def purge_sources(self) -> None:
        """Cancella i sorgenti già estratti delle dipendenze: una PR non può lasciarli sporchi alla prossima."""
        for name in ("registry/src", "git/checkouts"):
            remove_tree(self.cargo / name)

    # --- estrazione
    def extract(self, sha: str, dest: Path) -> None:
        remove_tree(dest.parent)
        (dest).mkdir(parents=True)
        index = dest.parent / "index"
        env = {"GIT_INDEX_FILE": str(index)}
        git(self.cfg.copy, "read-tree", sha, env_extra=env)
        git(self.cfg.copy, "checkout-index", "-a", "-f", f"--prefix={dest}/", env_extra=env)
        index.unlink(missing_ok=True)
        sanitize_links(dest)
        remove_tree(dest / ".cargo")
        trusted = self.cfg.copy / ".cargo"
        if trusted.is_dir():
            shutil.copytree(trusted, dest / ".cargo")
        for relative in TRUSTED_FILES:  # il controllo delle catture è quello del ramo principale, mai quello della PR
            source, target = self.cfg.copy / relative, dest / relative
            if source.is_file() and not source.is_symlink():
                target.parent.mkdir(parents=True, exist_ok=True)
                if target.is_symlink() or target.exists():
                    target.unlink()
                shutil.copyfile(source, target)
        for folder, _, files in os.walk(dest):
            for name in files:
                if name.startswith("rust-toolchain"):
                    (Path(folder) / name).unlink()

    def fetch_head(self, number: int, sha: str) -> bool:
        git(self.cfg.copy, "fetch", "--quiet", "origin", f"+refs/pull/{number}/head:refs/controlli/pr/{number}")
        return git(self.cfg.copy, "rev-parse", f"refs/controlli/pr/{number}").stdout.strip() == sha

    def base_tip(self, number: int, base_ref: str) -> str:
        """La punta del ramo base adesso. Si legge una volta sola per PR: è la stessa che si unisce, che si scrive nello status e da cui parte il confronto."""
        git(self.cfg.copy, "fetch", "--quiet", "origin", f"+refs/heads/{base_ref}:refs/controlli/base/{number}")
        tip = git(self.cfg.copy, "rev-parse", f"refs/controlli/base/{number}").stdout.strip()
        if not SAFE_SHA.match(tip):
            raise RuntimeError("punta del ramo base illeggibile")
        return tip

    def merge_base(self, sha: str, tip: str) -> str:
        found = git(self.cfg.copy, "merge-base", sha, tip, check=False)
        return found.stdout.strip() if found.returncode == 0 and SAFE_SHA.match(found.stdout.strip()) else tip

    def remote_tip(self, base_ref: str) -> str:
        """La punta del ramo base su GitHub, senza scaricare niente: una chiamata per ramo e per giro."""
        if base_ref not in self.tips:
            found = git(self.cfg.copy, "ls-remote", "origin", f"refs/heads/{base_ref}", check=False)
            rows = [line.split() for line in found.stdout.splitlines()]
            first = next((row[0] for row in rows if len(row) == 2 and row[1] == f"refs/heads/{base_ref}"), "")
            self.tips[base_ref] = first if found.returncode == 0 and SAFE_SHA.match(first) else ""
        return self.tips[base_ref]

    def merge_run(self, number: int, sha: str, tip: str, pr_deadline: float) -> Run:
        """Il passo dell'edizione sul risultato dell'unione della testa con la punta del ramo base (#96)."""
        found = git(self.cfg.copy, "merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", tip, sha, check=False)
        parts = found.stdout.split("\0")  # con -z git non mette le virgolette ai nomi con caratteri non ASCII
        tree = parts[0].strip()
        if found.returncode == 1 and SAFE_SHA.match(tree):
            names = [re.sub(r"[^\w ./+-]", "?", part)[:80] for part in parts[1:] if part][:5]
            return Run("fail", reason="conflitto con il ramo base: " + " ".join(names))
        if found.returncode != 0 or not SAFE_SHA.match(tree):
            return Run("error", reason="unione non calcolabile: " + found.stderr.strip()[:80].replace("\n", " "))
        merge_dir = self.work / f"unione-{number}"
        self.extract(tree, merge_dir / "src")
        return self.run_steps("head", merge_dir, [step for step in STEPS if step.merged], pr_deadline)[EDITION]

    # --- cache dei risultati del ramo base
    def cache_path(self, base_sha: str, step: Step) -> Path:
        script = hashlib.sha256(step.script.encode()).hexdigest()[:8]
        return self.cfg.state / "base" / f"{self.image_id}-{base_sha[:16]}" / f"{step.key}-{script}.json"

    def cache_read(self, base_sha: str, step: Step) -> Run | None:
        path = self.cache_path(base_sha, step)
        try:
            if time.time() - path.stat().st_mtime > CACHE_MAX_AGE:
                return None
            data = json.loads(path.read_text(encoding="utf-8"))
            return Run(data["status"], data["seconds"], keys=Counter(data["keys"]))
        except (OSError, ValueError, KeyError):
            return None

    def cache_write(self, base_sha: str, step: Step, run: Run) -> None:
        if run.status == "error":
            return
        path = self.cache_path(base_sha, step)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"status": run.status, "seconds": run.seconds, "keys": dict(run.keys)}), encoding="utf-8")
        entries = sorted(path.parent.parent.iterdir(), key=lambda item: item.stat().st_mtime)
        for old in entries[:-40]:
            remove_tree(old)

    # --- una PR
    def check_pr(self, info: dict) -> str:
        number, sha = info["number"], info["sha"]
        started = time.monotonic()
        pr_deadline = started + self.cfg.pr_timeout
        head_dir = self.work / f"pr-{number}"
        try:
            if not self.fetch_head(number, sha):
                self.say(f"PR {number}: la testa è cambiata durante il giro, si salta")
                return "saltata"
            self.say(f"PR {number} ({sha[:7]}): inizio")
            for step in STEPS:
                self.post(sha, step.context, "pending", "in corso")
            self.post(sha, SUMMARY, "pending", "in corso")
            self.extract(sha, head_dir / "src")
            runs = self.run_steps("head", head_dir, [step for step in STEPS if not step.merged], pr_deadline)
            self.purge_sources()
            try:
                tip = self.base_tip(number, info["base_ref"])
                runs[EDITION] = self.merge_run(number, sha, tip, pr_deadline)
            except (RuntimeError, subprocess.TimeoutExpired, OSError) as error:  # un guasto qui non butta via 40 minuti di passi sulla testa
                tip = ""
                runs[EDITION] = Run("error", reason=f"unione non eseguita: {str(error)[:80]}")
            self.purge_sources()
            failing = [step for step in STEPS if runs[step.key].status == "fail" and not runs[step.key].reason]
            bases = self.base_runs(info, failing, pr_deadline, tip) if failing and tip else {}
            self.purge_sources()
            return self.publish(number, sha, runs, bases, started, tip)
        except Exception as error:  # un guasto di una PR non ferma le altre
            self.say(f"PR {number}: errore interno: {error}")
            for step in STEPS:
                self.post(sha, step.context, "error", "errore interno del giro")
            self.post(sha, SUMMARY, "error", f"errore interno del giro: {type(error).__name__}")
            return "interno"
        finally:
            for leftover in (head_dir, self.work / f"base-{number}", self.work / f"unione-{number}"):
                try:
                    remove_tree(leftover)
                except OSError as error:
                    self.say(f"Cartella non cancellata ({leftover.name}): {error}")

    def refresh_edition(self, info: dict, statuses: list[dict]) -> str:
        """Il ramo base si è mosso dopo l'esito della PR: si rifà solo il passo dell'edizione sulla nuova unione, si riscrive il suo status e si
        ricalcola il riassunto con gli esiti degli altri passi già scritti. Mai `pending` sul riassunto: se il giro muore, resta l'esito di prima.
        Un'edizione finita in `error` rende il riassunto rosso («non eseguiti: edizione»): un verde non verificato sulla punta nuova non c'è."""
        number, sha, tip = info["number"], info["sha"], ""
        started = time.monotonic()
        try:
            if not self.fetch_head(number, sha):
                self.say(f"PR {number}: la testa è cambiata durante il giro, si salta")
                return "saltata"
            tip = self.base_tip(number, info["base_ref"])
            statuses = self.statuses(sha)  # riletti: due PR con la stessa testa non si pestano gli status
            if not edition_due(statuses, tip):
                return "invariata"
            self.say(f"PR {number} ({sha[:7]}): il ramo base è a {tip[:7]}, si rifà l'edizione")
            run = self.merge_run(number, sha, tip, started + self.cfg.pr_timeout)
            self.purge_sources()
            if run.status == "error" and run.reason == "tempo del giro scaduto":
                return "rimandata"  # il giro è finito: non è un tentativo fallito, si rifà al prossimo
            state, text = merge_verdict(judge(run, None), tip)
            log = f"Edizione della PR {number}: testa {sha}, unita con la punta {tip} del ramo base\n\n===== {EDITION_CONTEXT}: {state} · {text} =====\n{trim_log(clean_text(run.log))}"
            url = self.upload_log(number, sha, log, "-edizione")
            self.post(sha, EDITION_CONTEXT, state, text, url)
            self.republish_summary(sha, statuses, state, text)
            return state
        except Exception as error:  # un guasto di una PR non ferma le altre; conta come un tentativo per questa punta
            self.say(f"PR {number}: errore nel ricontrollo dell'edizione: {error}")
            if tip:
                text = f"{merge_marker(tip)} ricontrollo non eseguito: {type(error).__name__}"
                self.post(sha, EDITION_CONTEXT, "error", text)
                self.republish_summary(sha, statuses, "error", text)
            return "errore"
        finally:
            try:
                remove_tree(self.work / f"unione-{number}")
            except OSError as error:
                self.say(f"Cartella non cancellata (unione-{number}): {error}")

    def republish_summary(self, sha: str, statuses: list[dict], edition_state: str, edition_text: str) -> None:
        """Il riassunto dagli ultimi status di ogni passo e dall'edizione appena riscritta. Se un passo non c'è o è ancora `pending` non si tocca."""
        latest: dict[str, dict] = {}
        for item in statuses:
            latest.setdefault(str(item.get("context")), item)
        results: dict[str, tuple[str, str]] = {EDITION: (edition_state, edition_text)}
        for step in STEPS:
            if step.key == EDITION:
                continue
            item = latest.get(step.context)
            if not item or item.get("state") not in ("success", "failure", "error"):
                if edition_state != "success":  # l'edizione è rossa sulla punta nuova: il riassunto non resta verde perché non si leggono gli altri passi
                    self.post(sha, SUMMARY, "failure", f"falliti: edizione, gli altri passi non sono finiti o non si leggono ({step.key}) (edizione rifatta)", str((latest.get(SUMMARY) or {}).get("target_url") or ""))
                return
            results[step.key] = (str(item["state"]), str(item.get("description", "")))
        state, text = summarize({step.key: results[step.key] for step in STEPS})
        # `error` sul riassunto fa rifare la PR intera (decide): qui un'edizione non eseguita è un rosso, il passo si ritenta da solo
        self.post(sha, SUMMARY, "failure" if state == "error" else state, text + " (edizione rifatta)", str((latest.get(SUMMARY) or {}).get("target_url") or ""))

    def inspect_tree(self, source: Path) -> tuple[dict[str, str], list[str]]:
        """Regole sull'albero estratto, prima di scaricare qualunque cosa: sorgenti ammesse in `Cargo.lock`, ruote Python fissate bene.
        Vale per la testa e per il punto di partenza. Restituisce i motivi di rifiuto per `cargo` e `wheels`, e le ruote."""
        policy: dict[str, str] = {}
        pins: list[str] = []
        lock = source / "Cargo.lock"
        problems = lock_problems(lock.read_text(encoding="utf-8", errors="replace")) if lock.is_file() else []
        if problems:
            policy["cargo"] = "Cargo.lock: sorgente non ammessa: " + " ".join(problems)
        try:
            pins = read_pins(source)
        except ValueError as error:
            policy["wheels"] = str(error)
        return policy, pins

    def run_steps(self, role: str, work_dir: Path, steps: list[Step], pr_deadline: float) -> dict[str, Run]:
        """Prepara le dipendenze che servono ai passi (solo quelle) e li lancia sull'albero estratto in `work_dir/src`."""
        policy, pins = self.inspect_tree(work_dir / "src")
        wheels = any("wheels" in step.needs for step in steps)
        cargo = any("cargo" in step.needs for step in steps)
        prepared: dict[str, str] = {}
        reason = self.prepare(role, work_dir, pins if wheels and "wheels" not in policy else [], pr_deadline, fetch_cargo=cargo and "cargo" not in policy)
        if reason:
            prepared = {"cargo": reason, "wheels": reason}
        runs: dict[str, Run] = {}
        for step in steps:
            refused = next((policy[need] for need in step.needs if need in policy), "")
            runs[step.key] = Run("fail", reason=refused) if refused else self.run_step(role, step, work_dir, pins, pr_deadline, prepared)
            self.say(f"  {step.key}: {runs[step.key].status} {format_seconds(runs[step.key].seconds)}")
        return runs

    def base_runs(self, info: dict, failing: list[Step], pr_deadline: float, tip: str) -> dict[str, Run]:
        number = info["number"]
        base_sha = self.merge_base(info["sha"], tip)
        results: dict[str, Run] = {}
        missing = []
        for step in failing:
            cached = self.cache_read(base_sha, step)
            if cached:
                results[step.key] = cached
            else:
                missing.append(step)
        if missing:
            base_dir = self.work / f"base-{number}"
            self.extract(base_sha, base_dir / "src")
            policy, pins = self.inspect_tree(base_dir / "src")
            reason = self.prepare("base", base_dir, [] if "wheels" in policy else pins, pr_deadline, fetch_cargo="cargo" not in policy)
            prepared = {"cargo": reason, "wheels": reason} if reason else {}
            for step in missing:
                refused = next((policy[need] for need in step.needs if need in policy), "")
                results[step.key] = Run("error", reason="ramo base: " + refused) if refused else self.run_step("base", step, base_dir, pins, pr_deadline, prepared)
                self.cache_write(base_sha, step, results[step.key])
                self.say(f"  base {step.key}: {results[step.key].status}")
        return results

    def publish(self, number: int, sha: str, runs: dict[str, Run], bases: dict[str, Run], started: float, tip: str) -> str:
        verdicts = {step.key: judge(runs[step.key], bases.get(step.key)) for step in STEPS}
        verdicts[EDITION] = merge_verdict(verdicts[EDITION], tip)
        state, text = summarize(verdicts)
        if state == "error" and [key for key, (item, _) in verdicts.items() if item == "error"] == [EDITION]:
            state = "failure"  # `error` sul riassunto farebbe rifare la PR intera: l'edizione si ritenta da sola (refresh_edition)
        parts = [f"Controlli della PR {number} sulla testa {sha}\n"]
        for step in STEPS:
            parts.append(f"\n===== {step.context}: {verdicts[step.key][0]} · {verdicts[step.key][1]} =====\n{trim_log(clean_text(runs[step.key].log))}")
            if step.key in bases and bases[step.key].log:
                parts.append(f"\n----- stesso passo sul ramo base ({bases[step.key].status}) -----\n{trim_log(clean_text(bases[step.key].log))}")
        url = self.upload_log(number, sha, "".join(parts))
        for step in STEPS:
            self.post(sha, step.context, verdicts[step.key][0], verdicts[step.key][1], url)
        self.post(sha, SUMMARY, state, text + f" ({format_seconds(time.monotonic() - started)})", url)
        self.say(f"PR {number}: {state}: {text}")
        return state

    def enforce_caps(self, hostile: bool) -> None:
        for role in ("head", "base"):
            folder = self.cfg.state / "target" / role
            if (hostile and role == "head") or dir_bytes(folder) > self.cfg.target_cap:
                self.say(f"target {role} svuotato")
                remove_tree(folder)
        if dir_bytes(self.cargo) > self.cfg.cargo_cap:
            self.say("cache di cargo svuotata")
            remove_tree(self.cargo)

    # --- il giro intero
    def cycle(self) -> int:
        if shutil.which("gh") is None or shutil.which("docker") is None or shutil.which("git") is None:
            raise Stop(7, "servono gh, git e docker")
        if run_tool(["docker", "info", "--format", "{{.ServerVersion}}"], check=False).returncode != 0:
            raise Stop(7, "il demone Docker non risponde")
        version = re.search(r"(\d+)\.(\d+)", run_tool(["git", "--version"], check=False).stdout)
        if not version or (int(version.group(1)), int(version.group(2))) < (2, 38):
            raise Stop(7, "serve git 2.38 o più (git merge-tree --write-tree)")
        self.guard_disk()
        self.ensure_image()
        self.remove_orphans()
        remove_tree(self.work)
        todo, again = [], []
        for info in self.list_prs():
            if self.cfg.only is not None and info["number"] != self.cfg.only:
                continue
            statuses = [] if self.cfg.force else self.statuses(info["sha"])
            verdict = "fare" if self.cfg.force else decide(statuses)
            if verdict == "troppi":
                self.post(info["sha"], SUMMARY, "error", f"troppi tentativi ({MAX_ATTEMPTS}) senza un esito: serve un nuovo commit")
            elif verdict == "fare":
                todo.append(info)
            else:
                summary = next((item for item in statuses if item.get("context") == SUMMARY), {})
                tip = self.remote_tip(info["base_ref"])
                if summary.get("state") in ("success", "failure") and tip and edition_due(statuses, tip):
                    again.append((info, statuses))
        self.say(f"PR da controllare: {len(todo)} (se ne fanno al massimo {self.cfg.max_prs}); edizione da rifare per il ramo base mosso: {len(again)}")
        hostile = False
        for info in todo[:self.cfg.max_prs]:
            if time.monotonic() - self.started > self.cfg.cycle_timeout:
                self.say("Tempo del giro finito: le altre PR al prossimo giro")
                break
            try:
                self.guard_disk()
            except Stop as stop:
                self.say(stop.message)
                return stop.code
            hostile = self.check_pr(info) == "interno"
            self.enforce_caps(hostile)
        for info, statuses in again[:max(0, self.cfg.max_prs - len(todo))]:  # prima le PR nuove, poi i ricontrolli
            if time.monotonic() - self.started > self.cfg.cycle_timeout:
                self.say("Tempo del giro finito: gli altri ricontrolli al prossimo giro")
                break
            try:
                self.guard_disk()
            except Stop as stop:
                self.say(stop.message)
                return stop.code
            self.refresh_edition(info, statuses)
            self.enforce_caps(False)
        return 0


def parse(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "pampa-stack/shiftanything"))
    parser.add_argument("--copia", default=os.environ.get("CONTROLLI_COPIA", "/mnt/dati/lavori/shiftanything-controlli"))
    parser.add_argument("--stato", default=os.environ.get("CONTROLLI_STATO", "/mnt/dati/lavori/controlli-pr-stato"))
    parser.add_argument("--autori", default=os.environ.get("CONTROLLI_AUTORI", "pampa-stack dependabot[bot]"))
    parser.add_argument("--max-pr", type=int, default=env_int("CONTROLLI_MAX_PR", 4))
    parser.add_argument("--solo", type=int, help="controlla solo questa PR")
    parser.add_argument("--forza", action="store_true", help="controlla anche se la testa ha già un esito")
    parser.add_argument("--dry-run", action="store_true", help="non scrive status né gist")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    try:
        checker = Checker(config_from(parse(sys.argv[1:] if argv is None else argv)))
        return checker.cycle()
    except Stop as stop:
        print(stop.message, file=sys.stderr)
        return stop.code
    except (RuntimeError, subprocess.TimeoutExpired, json.JSONDecodeError) as error:
        print(f"Giro interrotto: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
