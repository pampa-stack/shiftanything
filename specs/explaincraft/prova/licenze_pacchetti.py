#!/usr/bin/env python3
"""Elenca licenza e peso di ogni pacchetto Python installato, e le librerie native che portano.

Uso: <venv>/bin/python -I licenze_pacchetti.py > licenze.tsv

Legge solo i metadati già installati (importlib.metadata). Confronta con
l'elenco delle licenze ammesse da standards/licences.md di storytold/craft-contrib
(copia sotto, da riallineare se l'elenco cambia) e segna ciò che non c'è.
"""
import importlib.metadata as md
import os
import re
import sys

ALLOWED = {
    "ISC", "MIT", "BSD-2-Clause", "BSD-3-Clause", "Apache-2.0", "Apache-2.0 WITH LLVM-exception",
    "Unicode-3.0", "Zlib", "BSL-1.0", "0BSD", "Unlicense", "IJG", "NCSA", "CDLA-Permissive-2.0",
    "CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0", "OFL-1.1", "Ubuntu-font-1.0", "Bitstream-Vera",
    "LicenseRef-Public-Domain", "MPL-2.0",  # MPL-2.0 solo per dipendenze usate senza modifiche
}

NORMALIZE = {
    "MIT License": "MIT", "Apache License 2.0": "Apache-2.0", "Apache Software License": "Apache-2.0",
    "3-Clause BSD License": "BSD-3-Clause", "BSD 3-Clause": "BSD-3-Clause", "BSD-3": "BSD-3-Clause",
}

CLASSIFIER_TO_SPDX = {
    "License :: OSI Approved :: MIT License": "MIT",
    "License :: OSI Approved :: BSD License": "BSD (generico: 2 o 3 clausole? da verificare)",
    "License :: OSI Approved :: Apache Software License": "Apache-2.0",
    "License :: OSI Approved :: ISC License (ISCL)": "ISC",
    "License :: OSI Approved :: Mozilla Public License 2.0 (MPL 2.0)": "MPL-2.0",
    "License :: OSI Approved :: Python Software Foundation License": "PSF-2.0",
    "License :: OSI Approved :: GNU Lesser General Public License v3 (LGPLv3)": "LGPL-3.0",
    "License :: OSI Approved :: GNU Lesser General Public License v2 or later (LGPLv2+)": "LGPL-2.1+",
    "License :: OSI Approved :: GNU General Public License v3 (GPLv3)": "GPL-3.0",
    "License :: OSI Approved :: The Unlicense (Unlicense)": "Unlicense",
}


def license_of(dist) -> str:
    meta = dist.metadata
    expr = meta.get("License-Expression")
    if expr:
        return expr.strip()
    found = [CLASSIFIER_TO_SPDX.get(c, c.split("::")[-1].strip()) for c in meta.get_all("Classifier") or [] if c.startswith("License ::")]
    if found:
        return " / ".join(sorted(set(found)))
    text = (meta.get("License") or "").strip().splitlines()
    return text[0][:80] if text and len(text[0]) < 80 else "?"


def size_of(dist) -> int:
    total = 0
    for f in dist.files or []:
        try:
            total += os.path.getsize(dist.locate_file(f))
        except OSError:
            pass
    return total


def main() -> int:
    rows = []
    for dist in md.distributions():
        name = dist.metadata["Name"]
        lic = license_of(dist)
        parts = [NORMALIZE.get(p.strip(), p.strip()) for p in re.split(r"\s+(?:AND|OR|/)\s+|\s*;\s*", lic)]
        ok = all(p in ALLOWED for p in parts if p)
        rows.append((name, dist.version, lic, size_of(dist), "ok" if ok else "DA VERIFICARE"))
    rows.sort(key=lambda r: -r[3])
    print("pacchetto\tversione\tlicenza\tbyte\tesito")
    for r in rows:
        print("\t".join(str(x) for x in r))

    print()
    print("# librerie native dentro le ruote (cartelle *.libs):")
    for p in sys.path:
        if not p.endswith("site-packages"):
            continue
        for d in sorted(os.listdir(p)):
            if d.endswith(".libs"):
                for f in sorted(os.listdir(os.path.join(p, d))):
                    print(f"{d}/{f}\t{os.path.getsize(os.path.join(p, d, f))}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
