#!/usr/bin/env python3
"""Il controllo delle catture (#108) sulle PR aperte, come commit status `vps/catture`.

Lo lancia deploy/controlli-pr.sh dopo il giro di tools/controlli_pr.py (stessa copia dedicata, stesso blocco, stesso login di `gh`).
È separato di proposito: il controllo e l'elenco delle eccezioni sono quelli del ramo principale della copia dedicata, mai quelli della PR
(una PR non può spegnere il suo controllo cambiando i propri file), e gira anche sulle PR nate prima che il controllo esistesse. Legge i
byte delle immagini della PR dagli oggetti git, senza estrarre né eseguire niente: solo intestazioni e metadati, con limiti di memoria e
di tempo per il processo che li legge.

Guarda gli oggetti che la PR porta rispetto al suo ramo base (tutti i commit, anche un'immagine aggiunta e tolta dopo). Stessa regola di
`controlli_pr.py` su chi si controlla: solo PR con ramo dello stesso repo e autore in `CONTROLLI_AUTORI`.
Uscite: 0 giro finito (anche con PR rosse); 7 `gh` o `git` non utilizzabili.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import resource
import subprocess
import sys
import tempfile
from pathlib import Path

CONTEXT = "vps/catture-storia"  # `vps/catture` è il passo dell'albero in `controlli_pr.py`; questo guarda i commit della PR
MAX_ATTEMPTS = 3
MAX_DESCRIPTION = 140
SAFE_REF = re.compile(r"^[A-Za-z0-9._/-]{1,200}$")
SAFE_SHA = re.compile(r"^[0-9a-f]{40}$")
FINDING = re.compile(r"^  \S.*: \[(schermo|macos|nome|sconosciuta)\] ")  # una riga di `controllo_catture.messaggio()`
LIMIT_MEMORY = 2 << 30
LIMIT_CPU_SECONDS = 300
TIMEOUT_SECONDS = 600
DEFAULT_AUTHORS = "pampa-stack dependabot[bot]"


def tool_env() -> dict[str, str]:
    """Ambiente ridotto: niente token, niente variabili della sessione."""
    keep = ("PATH", "HOME", "LANG", "LC_ALL")
    return {**{key: os.environ[key] for key in keep if key in os.environ}, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null",
            "GIT_TERMINAL_PROMPT": "0"}


def gh_api(args: list[str]) -> str:
    result = subprocess.run(["gh", "api", *args], capture_output=True, text=True, timeout=120, check=False)
    if result.returncode != 0:
        raise RuntimeError(f"gh api {args[-1][:80]}: {result.stderr.strip()[:300]}")
    return result.stdout


def git(copy: Path, *args: str, check: bool = True) -> subprocess.CompletedProcess:
    result = subprocess.run(["git", "-C", str(copy), *args], capture_output=True, text=True, timeout=900, env=tool_env(), check=False)
    if check and result.returncode != 0:
        raise RuntimeError(f"git {' '.join(args[:2])}: {result.stderr.strip()[:300]}")
    return result


def eligible(pull: dict, repo: str, authors: frozenset[str]) -> dict | None:
    """Una PR si controlla solo se il ramo è dello stesso repo (mai fork) e l'autore è in elenco: come `controlli_pr.eligible`."""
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
    return {"number": pull["number"], "sha": head["sha"], "base_ref": base["ref"]}


def due(statuses: list[dict]) -> bool:
    """Si rifà se manca lo status, o se l'ultimo è `pending` o `error` e i tentativi non sono finiti."""
    mine = [item for item in statuses if item.get("context") == CONTEXT]
    if not mine:
        return True
    if mine[0].get("state") in ("success", "failure"):
        return False
    # come `controlli_pr.decide`: ogni giro lascia un `pending` e poi un `error`, quindi si conta il più numeroso dei due, non la somma
    return max(sum(1 for item in mine if item.get("state") == state) for state in ("pending", "error")) < MAX_ATTEMPTS


def safe_description(text: str) -> str:
    text = re.sub(r"[^\w .,:/()\[\]`'+×-]", "?", text)
    return text if len(text) <= MAX_DESCRIPTION else text[:MAX_DESCRIPTION - 1] + "…"


def json_pages(text: str) -> list:
    """`gh api --paginate` scrive una lista JSON dopo l'altra (una per pagina), senza separatore: le si legge una per una e si uniscono."""
    decoder, position, found = json.JSONDecoder(), 0, []
    text = text.strip()
    while position < len(text):
        page, position = decoder.raw_decode(text, position)
        found += page if isinstance(page, list) else [page]
        while position < len(text) and text[position].isspace():
            position += 1
    return found


def limits() -> None:
    """Dentro il processo figlio, prima di eseguire il controllo: memoria e tempo di CPU. Un limite che il sistema non accetta (macOS non
    permette `RLIMIT_AS`) si salta: il controllo gira lo stesso, e non deve cadere in `preexec_fn` (che rende inutilizzabile `subprocess.run`)."""
    for name, value in (("RLIMIT_AS", LIMIT_MEMORY), ("RLIMIT_CPU", LIMIT_CPU_SECONDS)):
        try:
            resource.setrlimit(getattr(resource, name), (value, value))
        except (ValueError, OSError, AttributeError):
            continue


class Runner:
    def __init__(self, args: argparse.Namespace):
        self.repo = args.repo
        self.copy = Path(args.copia)
        self.dry_run = args.dry_run
        self.force = args.forza
        self.only = args.solo
        self.authors = frozenset(os.environ.get("CONTROLLI_AUTORI", DEFAULT_AUTHORS).split())

    def say(self, text: str) -> None:
        print(f"[catture] {text}", flush=True)

    def post(self, sha: str, state: str, description: str, url: str = "") -> None:
        description = safe_description(description)
        if self.dry_run:
            self.say(f"[prova] {sha[:7]} {CONTEXT} {state}: {description} {url}")
            return
        args = ["-X", "POST", f"repos/{self.repo}/statuses/{sha}", "-f", f"state={state}", "-f", f"context={CONTEXT}", "-f", f"description={description}"]
        if url:
            args += ["-f", f"target_url={url}"]
        try:
            gh_api(args)
        except RuntimeError as error:
            self.say(f"Status non scritto: {error}")

    def log_url(self, number: int, sha: str, text: str) -> str:
        """Il log completo in un gist segreto, come fa `controlli_pr.py`. Se non riesce, lo status resta senza link."""
        if self.dry_run:
            return ""
        try:
            with tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / f"catture-pr-{number}-{sha[:7]}.log"
                path.write_text(text, encoding="utf-8")
                result = subprocess.run(["gh", "gist", "create", str(path)], capture_output=True, text=True, timeout=120, check=False)
            return result.stdout.strip().splitlines()[-1] if result.returncode == 0 and result.stdout.strip() else ""
        except (OSError, subprocess.TimeoutExpired):
            return ""

    def pulls(self) -> list[dict]:
        found = json_pages(gh_api(["--paginate", f"repos/{self.repo}/pulls?state=open&per_page=100&sort=updated&direction=desc"]))
        chosen = [item for item in (eligible(pull, self.repo, self.authors) for pull in found) if item]
        return [item for item in chosen if self.only is None or item["number"] == self.only]

    def run_check(self, base_tip: str, sha: str) -> tuple[int, str]:
        """Il controllo del ramo principale della copia, sugli oggetti che `base_tip` non ha; (codice, uscita)."""
        script, elenco = self.copy / "tools" / "controllo_catture.py", self.copy / "tools" / "catture-eccezioni.json"
        command = [sys.executable, "-I", str(script), "--radice", str(self.copy), "--elenco", str(elenco), "intervallo", base_tip, sha]
        try:
            result = subprocess.run(command, capture_output=True, text=True, timeout=TIMEOUT_SECONDS, env=tool_env(), preexec_fn=limits, check=False)
        except subprocess.TimeoutExpired:
            return 2, "il controllo non ha finito in tempo"
        return result.returncode, (result.stdout + result.stderr).strip()

    def check_pull(self, info: dict) -> str:
        number, sha = info["number"], info["sha"]
        try:
            if not due(json.loads(gh_api([f"repos/{self.repo}/commits/{sha}/statuses?per_page=100"]) or "[]")) and not self.force:
                return "fatta"
            self.post(sha, "pending", "in corso")
            git(self.copy, "fetch", "--quiet", "origin", f"+refs/pull/{number}/head:refs/controlli-catture/pr/{number}")
            if git(self.copy, "rev-parse", f"refs/controlli-catture/pr/{number}").stdout.strip() != sha:
                self.say(f"PR {number}: la testa è cambiata durante il giro, si salta")
                return "saltata"
            git(self.copy, "fetch", "--quiet", "origin", f"+refs/heads/{info['base_ref']}:refs/controlli-catture/base/{number}")
            base_tip = git(self.copy, "rev-parse", f"refs/controlli-catture/base/{number}").stdout.strip()
            code, output = self.run_check(base_tip, sha)
        except (RuntimeError, subprocess.TimeoutExpired, OSError, ValueError) as error:
            self.say(f"PR {number}: {error}")
            self.post(sha, "error", f"controllo non eseguito: {type(error).__name__}")
            return "errore"
        url = self.log_url(number, sha, f"PR {number}, testa {sha}, base {base_tip}\n\n{output}\n") if code != 0 else ""
        if code == 0:
            self.post(sha, "success", "nessuna immagine vietata nei commit della PR")
            return "ok"
        rows = [line.strip() for line in output.splitlines() if FINDING.match(line)]
        if code == 1 and rows:  # un'uscita 1 senza nessuna riga di segnalazione non è «immagini vietate»: è un guasto del controllo
            self.post(sha, "failure", f"{len(rows)} immagini vietate o da classificare, per esempio {rows[0] if rows else '?'}", url)
            return "rosso"
        self.post(sha, "error", f"controllo non eseguito (uscita {code}): {output.splitlines()[-1] if output else ''}", url)
        return "errore"

    def run(self) -> int:
        try:
            for info in self.pulls():
                self.say(f"PR {info['number']} ({info['sha'][:7]}): {self.check_pull(info)}")
        except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as error:
            print(f"gh o git non utilizzabili: {error}", file=sys.stderr)
            return 7
        return 0


def parse(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "pampa-stack/shiftanything"))
    parser.add_argument("--copia", required=True, help="copia dedicata del repo, già al ramo principale")
    parser.add_argument("--solo", type=int, help="una sola PR")
    parser.add_argument("--forza", action="store_true", help="si rifà anche se c'è già l'esito")
    parser.add_argument("--dry-run", action="store_true", help="non scrive niente su GitHub")
    args, _ignored = parser.parse_known_args(argv)  # il giro passa a entrambi gli script gli stessi argomenti (`--stato`, ...)
    return args


def main(argv: list[str] | None = None) -> int:
    return Runner(parse(argv)).run()


if __name__ == "__main__":
    sys.exit(main())
