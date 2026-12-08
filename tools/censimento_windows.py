#!/usr/bin/env python3
"""Censimento delle schede mai verificate su Windows x64 che hanno un pacchetto Windows x64 ufficiale (lotto W4).

    censimento_windows.py --cache DIR --out DIR [--limit N] [--offline] [--workers 3] [--pausa 0.8]

Legge le schede (`crates/core/curated.json`), le piattaforme verificate (`verified-platforms.json`, windows x64) e le schede già
provate e non verificate (`docs/verification/cicli-windows-w4-026/gia-provate.tsv`). Per ogni scheda non verificata con un
repository GitHub legge la **pagina HTML delle release** e, per le ultime tre release stabili al massimo, la lista degli asset
(`/releases/expanded_assets/<tag>`): nessuna chiamata all'API GitHub, ogni pagina una volta sola, tenuta in `--cache`
(con `--offline` non si scarica nulla). Non apre i pacchetti: il tipo si ricava dal nome del file, e per un `.exe` senza
indicazioni va accertato scaricandolo.

Per ogni scheda scrive il **motivo** (uno solo, il primo che vale, nell'ordine di `MOTIVI`) in `censimento.tsv`, e in
`riepilogo.md` i totali per motivo e le candidate per tipo di pacchetto. Il numero delle candidate esce anche in stdout.
Solo libreria standard."""
import argparse
import concurrent.futures
import html
import json
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates/core/curated.json"
VERIFIED = ROOT / "apps/shiftanything-tauri-proof/verified-platforms.json"
TRIED = ROOT / "docs/verification/cicli-windows-w4-026/gia-provate.tsv"
RECENT = 3  # ultime release stabili guardate

# Il motivo di una scheda: il primo che vale. L'ultimo, "candidata", è l'unico che porta al ciclo.
MOTIVI = [
    ("verificata", "già verificata su Windows x64"),
    ("gia_provata", "già provata e non verificata, da non ripetere senza una causa nuova"),
    ("senza_finestra", "server (self-hosted) o strumento senza finestra: criterio da decidere"),
    ("fonte_non_github", "il repository non è su GitHub: le release non si leggono da qui"),
    ("release_illeggibili", "pagina delle release non leggibile o senza release"),
    ("solo_prerelease", "tutte le release recenti sono pre-release"),
    ("nessun_pacchetto", "nessun pacchetto Windows x64 nelle ultime release stabili"),
    ("solo_formati_non_installabili", "solo MSIX, APPX o 7z, formati che il launcher non installa"),
    ("una_sola_release", "un pacchetto dello stesso tipo in una sola release stabile: manca la versione precedente per l'aggiornamento"),
    ("candidata", "candidata: pacchetto Windows x64 dello stesso tipo in due release stabili"),
]
TIPI = ["msi", "setup_exe", "exe", "zip"]  # in ordine di preferenza
OTHER_OS = re.compile(r"linux|mac|darwin|osx|\.dmg|\.deb|\.rpm|\.appimage|android|\.apk|ios|freebsd", re.I)
NOT_X64 = re.compile(r"arm64|aarch64|armv7|\barm\b|ia32|i386|i686|x86(?!_64)|win32|32[-_.]?bit|-x32", re.I)
NOT_PACKAGE = re.compile(r"blockmap|\.sha\d*|sha256|sha512|checksums?|\.sig$|\.asc$|\.sbom|\.json$|\.yml$|\.yaml$|\.txt$|\.pdb$|\.sym|debug|symbols?", re.I)
UNSUPPORTED = re.compile(r"\.(msix|msixbundle|appx|appxbundle|7z|nupkg)$", re.I)
SETUP = re.compile(r"setup|install", re.I)
ZIP_WIN = re.compile(r"win|x64|x86_64|amd64|portable", re.I)


def classify_asset(name):
    """(tipo, scarto): il tipo di pacchetto Windows x64 che il nome dice, o il perché non lo è.

    tipo è uno di TIPI, oppure None con scarto in {"altro_sistema", "non_x64", "non_pacchetto", "formato"}; un nome che
    non è un pacchetto Windows e non è nemmeno un altro formato dà (None, "non_windows")."""
    if NOT_PACKAGE.search(name):
        return None, "non_pacchetto"
    if OTHER_OS.search(name):
        return None, "altro_sistema"
    if UNSUPPORTED.search(name):
        return None, "formato"
    if not re.search(r"\.(exe|msi|zip)$", name, re.I):
        return None, "non_windows"
    if NOT_X64.search(name):
        return None, "non_x64"
    if re.search(r"\.msi$", name, re.I):
        return "msi", None
    if re.search(r"\.exe$", name, re.I):
        return ("setup_exe" if SETUP.search(name) else "exe"), None
    return ("zip", None) if ZIP_WIN.search(name) else (None, "non_windows")


def parse_releases(page):
    """[(tag, prerelease)] delle release nella pagina, la più recente per prima."""
    out, seen = [], set()
    chunks = re.split(r'(?=<div data-view-component="true" class="Box-body">)', page)
    for chunk in chunks[1:]:
        match = re.search(r'href="/[^"/]+/[^"/]+/releases/tag/([^"]+)"', chunk)
        if not match:
            continue
        tag = html.unescape(match.group(1))
        if tag in seen:
            continue
        seen.add(tag)
        out.append((tag, "Pre-release" in chunk))
    return out


def parse_assets(page):
    """[nome] dei file scaricabili di una release."""
    names = []
    for item in re.split(r'<li data-view-component="true" class="Box-row', page)[1:]:
        match = re.search(r'href="(/[^"]+/releases/download/[^"]+)"', item)
        if match:
            names.append(html.unescape(match.group(1).rsplit("/", 1)[-1]))
    return names


def packages(names):
    """{tipo: [nomi]} dei pacchetti Windows x64 tra i nomi, e l'insieme dei motivi di scarto visti."""
    found, discarded = {}, set()
    for name in names:
        kind, why = classify_asset(name)
        if kind:
            found.setdefault(kind, []).append(name)
        elif why == "formato":
            discarded.add(why)
    return found, discarded


def decide(card_id, tried, verified, delivery, repo, releases):
    """(motivo, tipo, attuale, precedente). `releases` è None se illeggibile, altrimenti [(tag, prerelease, [nomi])] per le
    ultime release (le stabili hanno i nomi)."""
    if card_id in verified:
        return "verificata", "", "", ""
    if card_id in tried:
        return "gia_provata", "", "", ""
    if delivery != "desktop":
        return "senza_finestra", "", "", ""
    if not repo.startswith("https://github.com/"):
        return "fonte_non_github", "", "", ""
    if not releases:
        return "release_illeggibili", "", "", ""
    stable = [r for r in releases if not r[1]][:RECENT]
    if not stable:
        return "solo_prerelease", "", "", ""
    per_release = [packages(r[2]) for r in stable]
    if not any(found for found, _ in per_release):
        if any(d for _, d in per_release):
            return "solo_formati_non_installabili", "", "", ""
        return "nessun_pacchetto", "", "", ""
    for kind in TIPI:
        tags = [stable[i][0] for i, (found, _) in enumerate(per_release) if kind in found]
        if len(tags) >= 2:
            return "candidata", kind, tags[0], tags[1]
    return "una_sola_release", "", "", ""


class Reader:
    def __init__(self, cache, offline, pause):
        self.cache, self.offline, self.pause = Path(cache), offline, pause
        self.cache.mkdir(parents=True, exist_ok=True)

    def get(self, url):
        path = self.cache / (re.sub(r"[^A-Za-z0-9._-]", "_", url.removeprefix("https://github.com/")) + ".html")
        if path.exists():
            return path.read_text()
        if self.offline:
            raise FileNotFoundError(url)
        time.sleep(self.pause)
        request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
        with urllib.request.urlopen(request, timeout=40) as response:
            text = response.read().decode("utf-8", "replace")
        path.write_text(text)
        return text

    def releases(self, repo):
        """[(tag, prerelease, nomi)] o None se la pagina non si legge."""
        slug = repo.removeprefix("https://github.com/").strip("/")
        try:
            listed = parse_releases(self.get(f"https://github.com/{slug}/releases"))
        except urllib.error.HTTPError as error:
            if error.code == 429:
                raise
            return None
        except (urllib.error.URLError, FileNotFoundError, TimeoutError):
            return None
        out, stable = [], 0
        for tag, pre in listed:
            if pre or stable >= RECENT:
                out.append((tag, pre, []))
                continue
            stable += 1
            try:
                names = parse_assets(self.get(f"https://github.com/{slug}/releases/expanded_assets/{tag}"))
            except urllib.error.HTTPError as error:
                if error.code == 429:
                    raise
                names = []
            except (urllib.error.URLError, FileNotFoundError, TimeoutError):
                names = []
            out.append((tag, pre, names))
        return out


def load_tried():
    rows = TRIED.read_text().splitlines()[1:]
    return {line.split("\t")[0]: line.split("\t")[1] for line in rows if line.strip()}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cache", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--offline", action="store_true")
    ap.add_argument("--workers", type=int, default=3)
    ap.add_argument("--pausa", type=float, default=0.8)
    args = ap.parse_args(argv)
    cards = json.loads(CARDS.read_text())
    verified = set(json.loads(VERIFIED.read_text())["windows"]["x64"])
    tried = load_tried()
    reader = Reader(args.cache, args.offline, args.pausa)
    todo = [c for c in cards if c["id"] not in verified and c["id"] not in tried and c["delivery"] == "desktop" and c["repo"].startswith("https://github.com/")]
    if args.limit:
        todo = todo[: args.limit]
    fetched = {}
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        futures = {pool.submit(reader.releases, c["repo"]): c["id"] for c in todo}
        for future in concurrent.futures.as_completed(futures):
            try:
                fetched[futures[future]] = future.result()
            except urllib.error.HTTPError as error:
                print(f"GitHub risponde {error.code}: mi fermo, la cache tiene quanto letto", file=sys.stderr)
                pool.shutdown(cancel_futures=True)
                return 2
    # con --limit le schede da leggere ma non lette non entrano nel conto
    unread = {c["id"] for c in cards if c["id"] not in verified and c["id"] not in tried and c["delivery"] == "desktop" and c["repo"].startswith("https://github.com/")} - set(fetched)
    rows = []
    for card in cards:
        if card["id"] in unread:
            continue
        reason, kind, now, before = decide(card["id"], tried, verified, card["delivery"], card["repo"], fetched.get(card["id"]))
        rows.append((card["id"], card["name"], reason, kind, now, before, tried.get(card["id"], "")))
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "censimento.tsv").write_text("id\tnome\tmotivo\ttipo\tattuale\tprecedente\tnota\n" + "".join("\t".join(r) + "\n" for r in rows))
    totals = {key: 0 for key, _ in MOTIVI}
    for row in rows:
        totals[row[2]] += 1
    by_kind = {k: sum(1 for r in rows if r[2] == "candidata" and r[3] == k) for k in TIPI}
    lines = ["# Censimento Windows x64 (lotto W4)", "", f"Schede: {len(rows)}. Candidate: **{totals['candidata']}**.", "", "| Motivo | Schede |", "|---|---|"]
    lines += [f"| {text} | {totals[key]} |" for key, text in MOTIVI]
    lines += ["", "Candidate per tipo di pacchetto (dal nome del file; un `.exe` senza indicazioni va accertato scaricandolo): " + ", ".join(f"{k} {n}" for k, n in by_kind.items()) + "."]
    (out / "riepilogo.md").write_text("\n".join(lines) + "\n")
    print(f"candidate: {totals['candidata']} su {len(rows)} schede")
    for key, text in MOTIVI:
        print(f"  {totals[key]:4d}  {key}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
