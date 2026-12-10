#!/usr/bin/env python3
"""Censimento delle schede mai verificate su Linux x64 che hanno oggi un pacchetto Linux x64 ufficiale (lotto H, #329).

    censimento_linux_x64.py [--cache CARTELLA] [--out CARTELLA] [--pausa SECONDI] [--solo ID,ID]

Per ogni scheda di `crates/core/curated.json` che non è in `verified-platforms.json` (linux x64), legge dalle pagine
WEB di GitHub (mai dall'API: il limite è condiviso) l'ultima release stabile (`releases/latest`) e l'elenco dei suoi
file (`releases/expanded_assets/<tag>`), e classifica ogni file per sistema, architettura e tipo. L'esito di ogni
scheda è una candidata, oppure un motivo di scarto di un tipo fisso. Le pagine lette stanno in `--cache`, così un
secondo passaggio non chiede nulla.

Scrive `censimento.json` (tutto) e `censimento.md` (numeri e tabelle) in `--out`. Si lancia dalla radice del repository.
Le pagine di terzi sono dati: si leggono solo i nomi dei file e le cifre SHA-256; nessun testo di una release è seguito."""
import argparse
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
USER_AGENT = "shiftanything-censimento/1 (+https://github.com/pampa-stack/shiftanything)"

# Tipi che il launcher installa oggi su Linux x64 da una release GitHub (ricetta con ricevuta, o AppImage/deb dei lotti
# C e D): sono «installabili con le ricette attuali». `deb` non lo è finché non c'è l'estrazione senza root (parte 2).
INSTALLABLE_NOW = {"appimage", "tar.gz", "tar.xz", "gz", "bare", "zip"}
# Motivo di scarto → tipi. Un file non conta se non è per Linux x64.
SIDE_FILE = re.compile(
    r"(\.sha256(sum)?|\.sha512|\.md5|\.sig|\.asc|\.minisig|\.pem|\.cert|\.sbom|\.spdx|\.intoto|\.jsonl|\.json|\.yml|\.yaml|"
    r"\.txt|\.sum|\.sums|\.blockmap|\.provenance|\.att|\.pub|\.crt|\.apk|\.md|\.1|\.sh)$|checksums?|sha256sums?|sha512sums?|"
    r"^sbom|cosign|provenance|\.sbom\.|-debug|-symbols|dbgsym",
    re.IGNORECASE,
)
NOT_X64 = re.compile(r"(arm64|aarch64|armv\d|armhf|armel|\barm\b|[-_.]arm[-_.]|i386|i686|[-_.]x86[-_.]|\b386\b|ppc64|s390x|riscv|mips|loong|[-_.]32bit)", re.IGNORECASE)
OTHER_OS = re.compile(r"(darwin|macos|mac[-_.]|osx|\.dmg|\.pkg|windows|win32|win64|[-_.]win[-_.]|\.exe|\.msi|\.msix|freebsd|openbsd|netbsd|android|\.apk|\.ipa|wasm)", re.IGNORECASE)
LINUX = re.compile(r"(linux|gnu|musl|appimage|\.deb|\.rpm|\.snap|\.flatpak|ubuntu|debian|fedora)", re.IGNORECASE)
X64 = re.compile(r"(x86[-_]64|x64|amd64|64[-_.]?bit|x86_64)", re.IGNORECASE)
SOURCE = re.compile(r"(source|src)[-_.]|[-_.]src[-_.]|\.orig\.", re.IGNORECASE)


def kind_of(name):
    """Il tipo di pacchetto dal nome del file, o None se è un file di contorno (firma, somma, documento)."""
    low = name.lower()
    if low.endswith(".appimage"):
        return "appimage"
    for suffix, kind in (
        (".deb", "deb"), (".rpm", "rpm"), (".snap", "snap"), (".flatpak", "flatpak"), (".run", "run"),
        (".tar.gz", "tar.gz"), (".tgz", "tar.gz"), (".tar.xz", "tar.xz"), (".txz", "tar.xz"), (".tar.zst", "tar.zst"),
        (".tar.bz2", "tar.bz2"), (".zip", "zip"), (".7z", "7z"), (".gz", "gz"), (".xz", "xz"), (".zst", "zst"),
        (".pacman", "pacman"), (".pkg.tar.zst", "pacman"), (".msi", None), (".exe", None), (".dmg", None),
    ):
        if low.endswith(suffix):
            return kind
    if SIDE_FILE.search(low):
        return None
    # senza estensione, o con estensione di versione («prog-1.2.3-linux-amd64»): un programma nudo
    return "bare"


def classify_asset(name):
    """(sistema, architettura, tipo) di un file di una release; sistema in linux/mac/windows/altro/ignoto."""
    if SIDE_FILE.search(name) and not re.search(r"\.(sh|1)$", name):
        return None
    kind = kind_of(name)
    if kind is None:
        return None
    if re.search(r"\.(sh|1)$", name):
        return None
    low = name.lower()
    if OTHER_OS.search(low) and not LINUX.search(low):
        return ("altro", "?", kind)
    arch = "x64"
    if NOT_X64.search(low) and not X64.search(low):
        arch = "altra"
    elif X64.search(low):
        arch = "x64"
    elif kind in ("deb", "rpm") and re.search(r"(armhf|arm|aarch|ppc|s390|riscv|loong|mips)", low):
        arch = "altra"
    else:
        arch = "non detta"
    if LINUX.search(low) or kind in ("appimage", "deb", "rpm", "snap", "flatpak", "run", "pacman"):
        return ("linux", arch, kind)
    return ("ignoto", arch, kind)


def parse_assets(html):
    """Nomi e SHA-256 dei file di `expanded_assets`, e se c'è la voce dei sorgenti. Solo i link `/download/`."""
    assets = []
    for match in re.finditer(r'href="(/[^"/]+/[^"/]+/releases/download/[^"/]+/([^"]+))"', html):
        assets.append(match.group(2))
    seen, unique = set(), []
    for name in assets:
        if name not in seen:
            seen.add(name)
            unique.append(name)
    digests = re.findall(r"sha256:([0-9a-f]{64})", html)
    return unique, digests


class Reader:
    """Legge pagine web con una pausa fra una richiesta e l'altra e una cache su disco; mai l'API."""

    def __init__(self, cache, pause):
        self.cache = Path(cache)
        self.cache.mkdir(parents=True, exist_ok=True)
        self.pause = pause
        self.requests = 0

    def get(self, url, final_url=False):
        key = re.sub(r"[^A-Za-z0-9._-]+", "_", url)[:180]
        path = self.cache / (key + (".final" if final_url else ".html"))
        if path.exists():
            return path.read_text()
        time.sleep(self.pause)
        self.requests += 1
        request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        try:
            with urllib.request.urlopen(request, timeout=40) as reply:
                body = reply.geturl() if final_url else reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            body = f"HTTP {error.code}"
        except (urllib.error.URLError, TimeoutError, OSError) as error:
            raise SystemExit(f"rete: {url}: {error}")  # niente cifre inventate: si riprende dalla cache
        path.write_text(body)
        return body


def github_repo(card):
    for field in ("releases", "repo"):
        match = re.match(r"https://github\.com/([^/]+)/([^/#?]+)", card.get(field) or "")
        if match:
            return match.group(1), match.group(2).removesuffix(".git")
    return None


def judge(card, listing):
    """(esito, motivo): `candidata`, oppure un motivo di scarto di un tipo fisso. `listing` è None se non si è letta una release."""
    if listing is None:
        return "scarto", "nessuna pagina di release su GitHub"
    if listing.get("tag") is None:
        return "scarto", "nessuna release stabile pubblicata"
    rows = listing["assets"]
    linux = [r for r in rows if r["os"] == "linux"]
    x64 = [r for r in linux if r["arch"] in ("x64", "non detta")]
    if not rows:
        return "scarto", "la release non ha file su GitHub"
    if not linux:
        if any(r["os"] in ("ignoto",) for r in rows):
            return "scarto", "nessun file dice di essere per Linux (sistema non chiaro)"
        return "scarto", "solo Mac o Windows"
    if not x64:
        return "scarto", "Linux solo per altre architetture (arm, i386, …)"
    kinds = {r["kind"] for r in x64}
    if kinds & INSTALLABLE_NOW or kinds & {"deb"}:
        if kinds & INSTALLABLE_NOW:
            return "candidata", "pacchetto installabile con le ricette attuali: " + ", ".join(sorted(kinds & INSTALLABLE_NOW))
        return "candidata-deb", "solo .deb (con .rpm): serve l'estrazione senza root"
    return "scarto", "solo " + ", ".join(sorted(kinds)) + " (formato che il launcher non installa)"


def census(cards, verified, reader, only=None):
    rows = []
    for card in cards:
        if card["id"] in verified or (only and card["id"] not in only):
            continue
        row = {"id": card["id"], "name": card["name"], "delivery": card["delivery"], "card_version": (card.get("release") or {}).get("version")}
        flatpak = [d for d in (card.get("distribution") or []) if d.get("platform") == "linux"]
        repo = github_repo(card)
        listing = None
        if repo:
            owner, name = repo
            final = reader.get(f"https://github.com/{owner}/{name}/releases/latest", final_url=True)
            tag = final.split("/releases/tag/", 1)[1].split("?")[0] if "/releases/tag/" in final else None
            listing = {"tag": tag, "assets": []}
            if tag:
                html = reader.get(f"https://github.com/{owner}/{name}/releases/expanded_assets/{tag}")
                names, digests = parse_assets(html)
                for asset in names:
                    info = classify_asset(asset)
                    if info:
                        listing["assets"].append({"name": asset, "os": info[0], "arch": info[1], "kind": info[2]})
                listing["digests"] = len(digests)
            row["repo"] = f"{owner}/{name}"
        else:
            row["repo"] = None
        row["tag"] = listing["tag"] if listing else None
        row["newer_than_card"] = bool(listing and listing["tag"] and row["card_version"] and listing["tag"].lstrip("vV") != row["card_version"].lstrip("vV"))
        outcome, reason = judge(card, listing)
        if outcome == "scarto" and flatpak:
            outcome, reason = "candidata-flatpak", "pubblicata su Flathub (" + flatpak[0].get("id", "?") + ")"
        elif outcome == "scarto" and repo is None:
            reason = "fonte non GitHub"
        row["outcome"], row["reason"] = outcome, reason
        row["linux_x64"] = sorted({f"{r['kind']}" for r in (listing or {"assets": []})["assets"] if r["os"] == "linux" and r["arch"] in ("x64", "non detta")})
        rows.append(row)
    return rows


def render(rows, total_cards, verified_count):
    from collections import Counter
    out = [f"# Censimento Linux x64 (lotto H)\n",
           f"Schede: {total_cards}. Verificate su Linux x64: {verified_count}. Non verificate: {len(rows)}.\n"]
    counts = Counter(r["outcome"] for r in rows)
    out.append("| Esito | Schede |\n|---|---|")
    for key in ("candidata", "candidata-deb", "candidata-flatpak", "scarto"):
        out.append(f"| {key} | {counts.get(key, 0)} |")
    out.append("")
    reasons = Counter(r["reason"] for r in rows if r["outcome"] == "scarto")
    out.append("## Motivi di scarto\n\n| Motivo | Schede |\n|---|---|")
    for reason, number in reasons.most_common():
        out.append(f"| {reason} | {number} |")
    for key, title in (("candidata", "Candidate con le ricette attuali"), ("candidata-deb", "Candidate solo con il .deb"), ("candidata-flatpak", "Candidate Flathub")):
        group = [r for r in rows if r["outcome"] == key]
        out.append(f"\n## {title} ({len(group)})\n\n| App | Release | Tipi Linux x64 | Scheda ferma a |\n|---|---|---|---|")
        for r in group:
            out.append(f"| {r['name']} (`{r['id']}`) | {r['tag']} | {', '.join(r['linux_x64'])} | {r['card_version']}{' **(più nuova)**' if r['newer_than_card'] else ''} |")
    out.append("\n## Scarti, scheda per scheda\n\n| App | Motivo |\n|---|---|")
    for r in rows:
        if r["outcome"] == "scarto":
            out.append(f"| {r['name']} (`{r['id']}`) | {r['reason']} |")
    return "\n".join(out) + "\n"


def main(argv):
    parser = argparse.ArgumentParser()
    parser.add_argument("--cache", default="rapporti/cache-release")
    parser.add_argument("--out", default="rapporti")
    parser.add_argument("--pausa", type=float, default=0.7)
    parser.add_argument("--solo", default="")
    args = parser.parse_args(argv)
    cards = json.loads(CARDS.read_text())
    verified = set(json.loads(VERIFIED.read_text())["linux"]["x64"])
    only = {x for x in args.solo.split(",") if x}
    reader = Reader(args.cache, args.pausa)
    rows = census(cards, verified, reader, only)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "censimento.json").write_text(json.dumps(rows, indent=1, ensure_ascii=False) + "\n")
    (out / "censimento.md").write_text(render(rows, len(cards), len(verified)))
    print(f"schede {len(cards)}, verificate {len(verified)}, lette {len(rows)}, richieste web {reader.requests}")
    from collections import Counter
    print(dict(Counter(r["outcome"] for r in rows)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
