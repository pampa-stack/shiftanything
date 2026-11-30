"""Offline: `isola_git` toglie ai test la configurazione di git di chi li lancia (#144).

Ogni caso gira in un processo nuovo, con una configurazione «dell'utente» finta in `HOME`, in `GIT_CONFIG_GLOBAL` e in `XDG_CONFIG_HOME`,
come quella del Pro e di VPS1 (un `core.hooksPath` globale con un `pre-push` che rifiuta).
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TESTS = Path(__file__).resolve().parent
PROGRAM = """
import isola_git, os, subprocess, sys
from pathlib import Path
work = Path(sys.argv[1])
def git(*args, cwd=None, check=True):
    return subprocess.run(["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid", *args], cwd=cwd, capture_output=True, text=True, check=check)
git("init", "-q", "--bare", "-b", "main", str(work / "remoto.git"))
git("init", "-q", "-b", "main", str(work / "copia"))
(work / "copia" / "a.txt").write_text("uno\\n")
git("add", "-A", cwd=work / "copia")
added = git("ls-files", cwd=work / "copia").stdout.split()
git("commit", "-q", "-m", "uno", cwd=work / "copia")
push = git("push", "-q", str(work / "remoto.git"), "main", cwd=work / "copia", check=False)
print("hooksPath=" + git("config", "--get", "core.hooksPath", check=False).stdout.strip())
print("aggiunti=" + ",".join(added))
print("push=" + str(push.returncode))
print("autore=" + git("log", "-1", "--format=%an", cwd=work / "copia").stdout.strip())
"""


def git_version() -> tuple[int, int]:
    found = re.search(r"(\d+)\.(\d+)", subprocess.run(["git", "--version"], capture_output=True, text=True, check=False).stdout)
    return (int(found.group(1)), int(found.group(2))) if found else (0, 0)


@unittest.skipIf(git_version() < (2, 32), "serve git 2.32 o più: prima GIT_CONFIG_GLOBAL non esiste e ~/.gitconfig risponde sempre")
class IsolaGitTests(unittest.TestCase):
    def test_la_configurazione_dell_utente_non_risponde_nei_repo_di_prova(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            hooks = root / "hooks"
            hooks.mkdir()
            (hooks / "pre-push").write_text("#!/bin/sh\necho 'rifiutato dal pre-push dell utente' >&2\nexit 1\n")
            (hooks / "pre-push").chmod(0o755)
            config = f"[core]\n\thooksPath = {hooks}\n\texcludesFile = {root / 'ignora'}\n"
            (root / "ignora").write_text("*.txt\n")
            home = root / "home"
            xdg = root / "xdg"
            (home).mkdir()
            (xdg / "git").mkdir(parents=True)
            (home / ".gitconfig").write_text(config)
            (xdg / "git" / "config").write_text(config)
            (xdg / "git" / "ignore").write_text("*.txt\n")
            (root / "globale").write_text(config)
            work = root / "lavoro"
            work.mkdir()
            for nome, extra in (("HOME e XDG", {}), ("GIT_CONFIG_GLOBAL", {"GIT_CONFIG_GLOBAL": str(root / "globale")}), ("variabili di un hook ereditate", {"GIT_DIR": str(root / "altrove"), "GIT_WORK_TREE": str(root / "altrove"), "GIT_INDEX_FILE": str(root / "indice"), "GIT_AUTHOR_NAME": "Altro", "GIT_COMMITTER_EMAIL": "altro@example.org"})):
                with self.subTest(nome):
                    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
                    env.update({"HOME": str(home), "XDG_CONFIG_HOME": str(xdg), **extra})
                    out = subprocess.run([sys.executable, "-c", PROGRAM, str(work)], cwd=TESTS, env=env, capture_output=True, text=True, check=False)
                    self.assertEqual(out.returncode, 0, out.stderr)
                    seen = dict(line.split("=", 1) for line in out.stdout.strip().splitlines())
                    self.assertEqual(seen["hooksPath"], "", "il hooksPath dell'utente risponde")
                    self.assertEqual(seen["aggiunti"], "a.txt", "l'ignora globale dell'utente nasconde un file")
                    self.assertEqual(seen["push"], "0", "il pre-push dell'utente ha fermato il push")
                    self.assertEqual(seen["autore"], "prova", "l'identità dell'ambiente ha vinto su quella del test")
                    for cartella in ("remoto.git", "copia"):
                        shutil.rmtree(work / cartella)


if __name__ == "__main__":
    unittest.main()
