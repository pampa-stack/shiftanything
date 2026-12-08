#!/usr/bin/env python3
"""Writes media-provenance.json for the captures of this report: file, SHA-256, machine, and how it was made.
Run from the report folder: python3 -I strumenti/media-provenance.py. Every capture is of one app window only, made inside the Windows 11 guest."""
import hashlib, json, pathlib
root = pathlib.Path(__file__).resolve().parent.parent
how = "CopyFromScreen in the Windows 11 x64 guest (VM A of AX42), cropped to the DWM bounds of the app's own window, which was brought to the front for the capture; read before the commit."
items = []
for png in sorted(root.glob('*/*.png')):
    rel = png.relative_to(root).as_posix()
    items.append({'file': rel, 'sha256': hashlib.sha256(png.read_bytes()).hexdigest(), 'macchina': 'vm-windows', 'cattura': 'finestra', 'come': how})
(root / 'media-provenance.json').write_text(json.dumps({'catture': items}, indent=2, ensure_ascii=False) + '\n')
print(len(items), 'captures')
