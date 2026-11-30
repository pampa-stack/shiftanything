"""Isola git dalla configurazione di chi lancia i test (#144).

Si importa in testa a ogni modulo di test che lancia git, direttamente o da uno script (`import isola_git  # noqa: F401`).
All'import cambia l'ambiente di tutto il processo: i sottoprocessi (git, e gli script bash che lo chiamano) lo ereditano.
Senza, un `core.hooksPath` globale o un `user.*` dell'utente risponde dentro i repo temporanei e cambia l'esito dei test
(6 rossi sul Pro e su VPS1, 30 nov 2026).

`HOME` non si cambia: con `GIT_CONFIG_GLOBAL` impostato git non legge `~/.gitconfig`, e un `HOME` diverso cambierebbe l'esito
di altri test (Chromium si cerca in `~/.cache/ms-playwright`).
"""
import atexit
import os
import shutil
import tempfile

# Variabili che un test lanciato da un hook di git (pre-push) eredita e che farebbero lavorare git sul repo sbagliato.
EREDITATE = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_COMMON_DIR", "GIT_PREFIX",
             "GIT_NAMESPACE", "GIT_CEILING_DIRECTORIES", "GIT_CONFIG", "GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS")


def isola() -> None:
    for name in EREDITATE:
        os.environ.pop(name, None)
    os.environ["GIT_CONFIG_GLOBAL"] = os.devnull
    os.environ["GIT_CONFIG_NOSYSTEM"] = "1"
    os.environ["GIT_TERMINAL_PROMPT"] = "0"
    # git legge anche `$XDG_CONFIG_HOME/git/ignore` (un file ignorato globalmente sparisce da `git add -A`) e `attributes`.
    # Una volta sola per processo: il segno è la variabile che porta la cartella che abbiamo creato noi.
    if MARCA not in os.environ or os.environ[MARCA] != os.environ.get("XDG_CONFIG_HOME"):
        vuota = tempfile.mkdtemp(prefix="isola-git-")
        atexit.register(shutil.rmtree, vuota, ignore_errors=True)
        os.environ["XDG_CONFIG_HOME"] = os.environ[MARCA] = vuota


MARCA = "ISOLA_GIT_XDG"
isola()
