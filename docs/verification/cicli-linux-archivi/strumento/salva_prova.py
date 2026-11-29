#!/usr/bin/env python3
"""Copy the proof of one cycle from target/archivi/ciclo/<id>/proof into docs/verification/cicli-linux-archivi/<id>.

Usage: salva_prova.py <id>. Captures are renamed previous.png (old version) and current.png (new one);
only plain-text app logs are kept (no browser databases)."""
import pathlib
import shutil
import sys

app = sys.argv[1]
src = pathlib.Path("target/archivi/ciclo") / app / "proof"
dst = pathlib.Path("docs/verification/cicli-linux-archivi") / app
dst.mkdir(parents=True, exist_ok=True)
for name in ("lifecycle.log", "desktop-entry.txt", "hashes.tsv", "user-data-before.txt", "user-data-before-remove.txt", "left-after-remove.txt", "scritture.txt", "entry-old.sha256", "entry-new.sha256"):
    if (src / name).exists():
        shutil.copy(src / name, dst / name)
for phase, target in (("open-old", "previous"), ("open-new", "current")):
    shutil.copy(src / "out" / f"{phase}.png", dst / f"{target}.png")
    shutil.copy(src / "out" / f"{phase}-window.txt", dst / f"{target}-window.txt")
    if (src / "out" / f"{phase}-first.png").exists():
        shutil.copy(src / "out" / f"{phase}-first.png", dst / f"{target}-first.png")
    logs = dst / f"{target}-app-logs"
    shutil.rmtree(logs, ignore_errors=True)
    for log in sorted((src / "out" / f"{phase}-logs").glob("*")) if (src / "out" / f"{phase}-logs").is_dir() else []:
        data = log.read_bytes()
        if data and b"\0" not in data and len(data) < 100_000:
            logs.mkdir(exist_ok=True)
            (logs / log.name.lstrip(".")).write_bytes(data)
print("saved", dst)
