#!/usr/bin/env python3
"""Add one receipt (name, size, sha256) to `reviewed_assets` in crates/core/src/release.rs.

Usage: aggiungi_ricevuta.py <owner/repo> <tag> <asset name> <size> <sha256>
The arm for (repo, tag) is created when missing and rewritten in the multi-line form otherwise;
`cargo fmt` then lays it out. The size and the hash come from the file the cycle downloaded.
"""
import re
import sys

repo, tag, name, size, sha = sys.argv[1:6]
assert re.fullmatch(r"[0-9a-f]{64}", sha) and size.isdigit()
path = "crates/core/src/release.rs"
text = open(path, encoding="utf-8").read()
size_text = f"{int(size):,}".replace(",", "_")
entry = f'("{name}", {size_text}, "{sha}")'
start = text.index("fn reviewed_assets<'a>")
arm = re.compile(r'        \("' + re.escape(repo) + r'", "' + re.escape(tag) + r'"\) => ')
match = arm.search(text, start)
if match:
    # The arm ends at the first line that starts the next arm or the fallback, at the same indent.
    end = re.compile(r'\n        (\(\"|_ =>)').search(text, match.end())
    body = text[match.end():end.start() + 1]
    tuples = re.findall(r'\(\s*"[^"]+",\s*[\d_]+,\s*"[0-9a-f]{64}"\s*,?\s*\)', body)
    names = [re.search(r'"([^"]+)"', t).group(1) for t in tuples]
    assert tuples and body.count("(") - body.count("(\"") >= 0
    if name in names:
        sys.exit(f"{name} already has a receipt for {tag}")
    new = f'        ("{repo}", "{tag}") => &[\n' + "".join(f"            {t},\n" for t in [re.sub(r"\s+", " ", t) for t in tuples] + [entry]) + "        ],\n"
    text = text[:match.start()] + new + text[end.start() + 1:]
else:
    fallback = text.index("        _ => &[]", start)
    new = f'        ("{repo}", "{tag}") => &[{entry}],\n'
    text = text[:fallback] + new + text[fallback:]
open(path, "w", encoding="utf-8").write(text)
print(f"receipt {repo} {tag} {name}")
