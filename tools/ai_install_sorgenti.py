#!/usr/bin/env python3
"""Sorgenti fissate delle voci AI skill e repo (#578, scheda AI 0.30, PR 4).

Deterministico, mai un agente. Per ogni voce `skill` e `repo` di `crates/core/ai.json` trova l'ultimo tag
stabile (release non bozza e non prerelease; altrimenti il tag con la versione più alta), lo risolve nel
commit intero, scarica l'archivio del tag da codeload.github.com IN STREAMING (niente file su disco, tetto
LIMITE_BYTE), ne calcola lo SHA-256 e, per le skill, elenca le cartelle con `SKILL.md`. Il risultato va in
una cache JSON (`--cache`), da cui `ai_install_dati.py` scrive `crates/core/ai-install.json`.
Una voce senza tag stabile, con archivio troppo grande o senza `SKILL.md` non ha una sorgente: porta il motivo.

Uso: python3 tools/ai_install_sorgenti.py --cache FILE [--solo ID,ID] [--limite N]
Il token GitHub viene da GITHUB_TOKEN o da `gh auth token`; mai stampato.
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AI = ROOT / "crates/core/ai.json"
LIMITE_BYTE = 64 * 1024 * 1024
MAX_SKILL = 200
VERSIONE = re.compile(r"^[vV]?(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:\.(\d+))?$")
_TOKEN = None


def token():
    global _TOKEN
    if _TOKEN is None:
        _TOKEN = os.environ.get("GITHUB_TOKEN") or subprocess.run(["gh", "auth", "token"], capture_output=True, text=True).stdout.strip()
    return _TOKEN


class _TogliTokenRedirect(urllib.request.HTTPRedirectHandler):
    """Mai inoltrare il token su un redirect: resta solo verso `api.github.com`."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        redirigida = super().redirect_request(req, fp, code, msg, headers, newurl)
        if redirigida is None:
            return None
        if urllib.parse.urlparse(redirigida.full_url).hostname != "api.github.com":
            redirigida.remove_header("Authorization")
        return redirigida


_APRITORE = urllib.request.build_opener(_TogliTokenRedirect)


def richiesta(url, accetta="application/vnd.github+json"):
    # Il token GitHub va solo verso `api.github.com`, mai verso codeload né altrove.
    headers = {"User-Agent": "ShiftAnything ai-install-sorgenti", "Accept": accetta}
    if urllib.parse.urlparse(url).hostname == "api.github.com" and token():
        headers["Authorization"] = f"Bearer {token()}"
    return _APRITORE.open(urllib.request.Request(url, headers=headers), timeout=60)


def apri_senza_token(url, accetta):
    # L'archivio di codeload non riceve mai il token, nemmeno al primo invio.
    req = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything ai-install-sorgenti", "Accept": accetta})
    return _APRITORE.open(req, timeout=60)


def api(path):
    for tentativo in range(3):
        try:
            with richiesta("https://api.github.com" + path) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            if e.code in (403, 429) and e.headers.get("x-ratelimit-remaining") == "0":
                time.sleep(max(1, int(e.headers.get("x-ratelimit-reset", "0")) - int(time.time())) + 1)
                continue
            if e.code >= 500 and tentativo < 2:
                time.sleep(2)
                continue
            raise
    return None


def versione(tag):
    m = VERSIONE.match(tag)
    return tuple(int(x or 0) for x in m.groups()) if m else None


def ultimo_tag(owner, repo):
    """(tag, motivo): il tag della release stabile più recente, o il tag-versione più alto."""
    rel = api(f"/repos/{owner}/{repo}/releases/latest")
    if rel and rel.get("tag_name") and not rel.get("draft") and not rel.get("prerelease"):
        return rel["tag_name"], None
    tags = api(f"/repos/{owner}/{repo}/tags?per_page=100") or []
    versioni = [(versione(t["name"]), t["name"]) for t in tags if versione(t["name"])]
    if versioni:
        return max(versioni)[1], None
    return None, "tag_assente"


def commit_del_tag(owner, repo, tag):
    dati = api(f"/repos/{owner}/{repo}/commits/{urllib.parse.quote(tag, safe='')}")
    sha = (dati or {}).get("sha", "")
    return sha if re.fullmatch(r"[0-9a-f]{40}", sha) else None


def archivio(owner, repo, tag):
    """Scarica l'archivio del tag in streaming: (sha256, byte, cartelle_skill) o (None, byte, motivo)."""
    url = f"https://codeload.github.com/{owner}/{repo}/tar.gz/refs/tags/{urllib.parse.quote(tag, safe='')}"
    h, contati, skill = hashlib.sha256(), [0], set()

    class Misura:
        def __init__(self, r):
            self.r = r

        def read(self, n=-1):
            blocco = self.r.read(n if n and n > 0 else 65536)
            contati[0] += len(blocco)
            if contati[0] > LIMITE_BYTE:
                raise OverflowError
            h.update(blocco)
            return blocco

    try:
        with apri_senza_token(url, "*/*") as r:
            with tarfile.open(fileobj=Misura(r), mode="r|gz") as tar:
                for membro in tar:
                    parti = membro.name.split("/", 1)
                    if len(parti) == 2 and membro.isfile() and (parti[1] == "SKILL.md" or parti[1].endswith("/SKILL.md")):
                        cartella = parti[1][: -len("SKILL.md")].rstrip("/")
                        # Mai fixture di prova come skill vere: cartelle di test o `site/public`.
                        segmenti = cartella.split("/") if cartella else []
                        if any(s in ("tests", "test", "fixtures", "__tests__", "node_modules", ".git") for s in segmenti):
                            continue
                        if cartella == "site/public" or cartella.endswith("/site/public") or "/site/public/" in cartella:
                            continue
                        skill.add(cartella)
            while Misura(r).read(65536):  # il resto dello stream, per l'hash di tutto il file
                pass
    except OverflowError:
        return None, contati[0], "archivio_troppo_grande"
    except (urllib.error.URLError, tarfile.TarError, OSError):
        return None, contati[0], "download_fallito"
    return h.hexdigest(), contati[0], sorted(skill)


def sorgente(voce):
    m = re.fullmatch(r"https://github\.com/([^/]+)/([^/]+?)(?:\.git)?/?", voce["repo"])
    if not m:
        return {"motivo": "non_github"}
    owner, repo = m.groups()
    tag, motivo = ultimo_tag(owner, repo)
    if not tag:
        return {"motivo": motivo}
    commit = commit_del_tag(owner, repo, tag)
    if not commit:
        return {"motivo": "tag_non_risolto", "tag": tag}
    sha, byte, extra = archivio(owner, repo, tag)
    if not sha:
        return {"motivo": extra, "tag": tag}
    out = {"tag": tag, "commit": commit, "archive": f"https://codeload.github.com/{owner}/{repo}/tar.gz/refs/tags/{urllib.parse.quote(tag, safe='')}", "sha256": sha, "bytes": byte}
    if voce["kind"] == "skill":
        if not extra:
            return {"motivo": "skill_assente", "tag": tag}
        if len(extra) > MAX_SKILL:
            return {"motivo": "troppe_skill", "tag": tag}
        out["skills"] = extra
    return out


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cache", required=True)
    p.add_argument("--solo")
    p.add_argument("--limite", type=int)
    a = p.parse_args()
    cache_path = Path(a.cache)
    cache = json.loads(cache_path.read_text()) if cache_path.exists() else {}
    voci = [e for e in json.loads(AI.read_text())["entries"] if e["kind"] in ("skill", "repo")]
    if a.solo:
        voci = [e for e in voci if e["id"] in a.solo.split(",")]
    fatte = 0
    for e in voci:
        if e["id"] in cache or (a.limite and fatte >= a.limite):
            continue
        cache[e["id"]] = sorgente(e)
        fatte += 1
        cache_path.write_text(json.dumps(cache, indent=1, sort_keys=True))
        print(f"{e['id']}: {cache[e['id']].get('tag') or cache[e['id']].get('motivo')}", flush=True)
    ok = sum(1 for v in cache.values() if "sha256" in v)
    print(f"cache: {len(cache)} voci, {ok} con tag e hash")


if __name__ == "__main__":
    main()
