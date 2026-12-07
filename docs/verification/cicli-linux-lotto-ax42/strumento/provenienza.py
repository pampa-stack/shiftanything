#!/usr/bin/env python3
"""Writes docs/verification/cicli-linux-lotto-ax42/media-provenance.json: one entry per window capture, bound by
SHA-256 (docs/catture-immagini.md). Every picture here was made of the window alone (`xwd -id`) under Xvfb in a
disposable Linux guest."""
import hashlib
import json
import pathlib

root = pathlib.Path("docs/verification/cicli-linux-lotto-ax42")
entries = []
for png in sorted(root.glob("*/*.png")):
    entries.append({
        "file": str(png.relative_to(root)),
        "sha256": hashlib.sha256(png.read_bytes()).hexdigest(),
        "macchina": "vm-linux",
        "cattura": "finestra",
        "come": "Xvfb nel guest Linux usa e getta, xwd -id della sola finestra dell'app",
    })
(root / "media-provenance.json").write_text(json.dumps({"catture": entries}, indent=2, ensure_ascii=False) + "\n")
print(len(entries), "captures")
