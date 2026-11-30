#!/usr/bin/env python3
"""Verifica Linux x64 A-L (mandato 30nov, issue #208): per ogni app del catalogo
bundled con nome A-L, ultima release GitHub: asset linux-x86_64 primario
(AppImage preferita), link vivo, SHA256 vs SHA256SUMS.txt, formato/ELF x86-64.
Download in /mnt/dati/tmp, cancellato subito dopo ogni app. Uso:
  python3 tools/verifica_linux.py [--solo id1,id2] [--out risultati.json]
Esito per app: ok (controllo automatico #208) / fallito con causa. Mai 'provata':
la prova completa installa/apri/rimuovi è separata e va scritta a mano nel rapporto.
"""
import argparse, hashlib, json, os, re, struct, sys, tomllib, urllib.request

TMP = "/mnt/dati/tmp"
UA = {"User-Agent": "ArtCraft-Launcher/verifica-30nov", "Accept": "application/vnd.github+json"}
PROVEN = {".appimage", ".deb", ".tar.gz"}  # ricette già provate su Linux (#208)

def get(url, timeout=60):
    return urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=timeout)

def fmt_of(name):
    low = name.lower()
    for suf, fmt in [(".appimage","AppImage"),(".tar.gz","tar.gz"),(".deb","deb"),
                     (".flatpak","flatpak"),(".pkg.tar.zst","pkg.tar.zst"),(".rpm","rpm")]:
        if low.endswith(suf): return fmt
    return "?"

def elf_arch(path):
    with open(path, "rb") as f: head = f.read(20)
    if head[:4] != b"\x7fELF": return None
    return {62:"x86-64",183:"aarch64",243:"riscv64",3:"x86"}.get(struct.unpack("<H", head[18:20])[0], "?")

def check_app(app):
    repo, aid = app["repo"], app["id"]
    r = {"app": app["name"], "id": aid, "repo": repo, "esito": "fallito", "causa": "", "formato": "", "asset": "", "tag": ""}
    try:
        rel = json.load(get(f"https://api.github.com/repos/{repo}/releases/latest"))
    except Exception as e:
        r["causa"] = f"release latest non raggiungibile: {e}"; return r
    r["tag"] = rel.get("tag_name","")
    assets = {a["name"]: a for a in rel.get("assets", [])}
    cands = [n for n in assets if "linux-x86_64" in n and not n.endswith((".asc",".zsync",".sig",".json"))]
    if not cands:
        r["causa"] = "nessun asset linux-x86_64 nella latest release"; return r
    # primario: quello che il launcher sceglie (AppImage prima, poi tar.gz) — crates/core platform.rs
    cands.sort(key=lambda n: (0 if n.lower().endswith(".appimage") else 1 if n.lower().endswith(".tar.gz") else 2, n))
    name = cands[0]; r["asset"] = name; r["formato"] = fmt_of(name)
    r["formati_linux_x64"] = sorted({fmt_of(n) for n in cands})
    sums = assets.get("SHA256SUMS.txt")
    if not sums:
        r["causa"] = "SHA256SUMS.txt assente nella release"; return r
    try:
        txt = get(sums["browser_download_url"]).read().decode()
    except Exception as e:
        r["causa"] = f"SHA256SUMS.txt non scaricabile: {e}"; return r
    want = None
    for line in txt.splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[-1].lstrip("*").strip() == name: want = parts[0].lower()
    if not want:
        r["causa"] = f"{name} assente in SHA256SUMS.txt"; return r
    dest = os.path.join(TMP, name)
    try:
        h = hashlib.sha256()
        with get(assets[name]["browser_download_url"], timeout=300) as resp, open(dest, "wb") as f:
            while chunk := resp.read(1 << 20):
                h.update(chunk); f.write(chunk)
        got = h.hexdigest()
        if got != want:
            r["causa"] = f"hash diverso: catalogo/SHA256SUMS {want[:16]}… scaricato {got[:16]}…"; return r
        r["sha256"] = got
        if r["formato"] == "AppImage":
            arch = elf_arch(dest)
            if arch != "x86-64":
                r["causa"] = f"ELF non x86-64: {arch}"; return r
        r["esito"] = "ok"
        r["causa"] = "" if ("." + r["formato"].lower() if r["formato"]!="AppImage" else ".appimage") in PROVEN else "formato senza ricetta provata"
        if r["causa"]: r["esito"] = "fallito"
    except Exception as e:
        r["causa"] = f"download fallito: {e}"; return r
    finally:
        if os.path.exists(dest): os.remove(dest)
    return r

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--solo", default=""); ap.add_argument("--out", default="")
    a = ap.parse_args()
    catalog = tomllib.load(open("crates/core/catalog.toml","rb"))["apps"]
    apps = [x for x in catalog if x["name"][0].upper() <= "L"]  # divisione Regia 30nov: A-L qui, M-Z su AX42
    if a.solo: apps = [x for x in apps if x["id"] in a.solo.split(",")]
    os.makedirs(TMP, exist_ok=True)
    out = []
    for app in apps:
        r = check_app(app); out.append(r); print(json.dumps(r, ensure_ascii=False), flush=True)
    if a.out: json.dump(out, open(a.out,"w"), ensure_ascii=False, indent=1)
    print(f"TOTALE {len(out)} ok={sum(1 for r in out if r['esito']=='ok')} falliti={sum(1 for r in out if r['esito']!='ok')}")
    return 0 if all(r["esito"]=="ok" for r in out) else 1

if __name__ == "__main__": sys.exit(main())
