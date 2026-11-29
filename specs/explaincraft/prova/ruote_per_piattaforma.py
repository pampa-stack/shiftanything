#!/usr/bin/env python3
"""Dal poetry.lock di deepwiki-open: ogni pacchetto con codice nativo ha una ruota per ciascun sistema?

Uso: python3 -I ruote_per_piattaforma.py <poetry.lock> [cp312]

Legge solo i nomi dei file elencati nel lock (nessuna rete). Una ruota "pura"
(py3-none-any) vale per tutti. Per le altre cerca una ruota con il tag Python
dato (di base cp312, oppure abi3) per Windows x64, macOS arm64, Linux x64 e Linux arm64.
Se per un sistema manca la ruota, pip cadrebbe sul sorgente: serve un compilatore.
"""
import re
import sys
import tomllib

PLATFORMS = {
    "windows-x64": re.compile(r"win_amd64"),
    "macos-arm64": re.compile(r"macosx_\d+_\d+_(arm64|universal2)"),
    "linux-x64": re.compile(r"manylinux\w*_x86_64|musllinux\w*_x86_64"),
    "linux-arm64": re.compile(r"manylinux\w*_aarch64|musllinux\w*_aarch64"),
}


def main() -> int:
    lock = tomllib.load(open(sys.argv[1], "rb"))
    py = sys.argv[2] if len(sys.argv) > 2 else "cp312"
    native, missing_any = 0, 0
    print("pacchetto\t" + "\t".join(PLATFORMS) + "\tnote")
    for pkg in sorted(lock["package"], key=lambda p: p["name"].lower()):
        if "main" not in pkg.get("groups", ["main"]):
            continue
        wheels = [f["file"] for f in pkg["files"] if f["file"].endswith(".whl")]
        if wheels and all(w.endswith("py3-none-any.whl") or w.endswith("none-any.whl") for w in wheels):
            continue
        native += 1
        row, gaps = [], []
        for name, rx in PLATFORMS.items():
            ok = any(rx.search(w) and (py in w or "abi3" in w or "py3-none" in w or "py2.py3-none" in w) for w in wheels)
            row.append("sì" if ok else "NO")
            if not ok:
                gaps.append(name)
        marker = pkg.get("markers", "")
        if gaps:
            missing_any += 1
        print(f'{pkg["name"]}=={pkg["version"]}\t' + "\t".join(row) + "\t" + (f"marker: {marker}" if marker else ""))
    print(f"# pacchetti con codice nativo: {native}; con almeno un buco: {missing_any}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
