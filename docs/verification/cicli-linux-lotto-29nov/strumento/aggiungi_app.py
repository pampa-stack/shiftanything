#!/usr/bin/env python3
"""Wire one lot app into the code, from the hashes the cycle measured.

Usage: aggiungi_app.py <id> <CONST> <owner/repo> <categories> <wm class or -> <next tag without receipt>
Reads target/lotto/<id>/proof/hashes.tsv (written by prepara.sh) and, in this order: adds the two
receipts to `reviewed_assets` (aggiungi_ricevuta.py), the app to LINUX_LOT_APPIMAGES, a row to the
selection test, and its menu categories and window class to desktop_entry.rs."""
import pathlib
import subprocess
import sys

app, const, repo, categories, wm, nxt = sys.argv[1:7]
here = pathlib.Path(__file__).parent
rows = [line.split("\t") for line in pathlib.Path(f"target/lotto/{app}/proof/hashes.tsv").read_text().splitlines()]
assert [r[0] for r in rows[-2:]] == ["old", "new"], rows
tags = []
for which, tag, name, size, sha in rows[-2:]:
    subprocess.run([sys.executable, "-I", str(here / "aggiungi_ricevuta.py"), repo, tag, name, size, sha], check=True)
    tags.append(tag)
path = pathlib.Path("crates/core/src/release.rs")
text = path.read_text()
for marker, line in (
    ("    // LOT-APPS-END\n", f"    crate::curated::{const},\n"),
    ("            // LOT-TABLE-END\n", f'            ({const}, &["{tags[0]}", "{tags[1]}"][..], "{nxt}"),\n'),
    ("            // LOT-IMPORTS-END\n", f"            curated::{const},\n"),
):
    assert marker in text
    text = text.replace(marker, line + marker)
path.write_text(text)
path = pathlib.Path("crates/native/src/desktop_entry.rs")
text = path.read_text()
anchor = '        "umi-ocr" => ("Graphics;Scanning;OCR;", Some("Umi-OCR")),\n'
wm_text = "None" if wm == "-" else f'Some("{wm}")'
assert anchor in text
path.write_text(text.replace(anchor, anchor + f'        "{app}" => ("{categories}", {wm_text}),\n'))
print("wired", app)
