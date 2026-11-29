#!/usr/bin/env python3
"""Take a lot app that failed its cycle back out of the code, so no recipe stays live without proof.

Usage: rimuovi_app.py <id> <CONST> <owner/repo>
Removes: the app's AppImage receipts (arms left empty go away; macOS/Windows receipts stay), its row in
LINUX_LOT_APPIMAGES and in the lot tests, its menu entry, and (for an app that had no identity before the
lot) its CraftApp constant, its COMMUNITY_RECIPES row and its tag branch."""
import pathlib
import re
import sys

app, const, repo = sys.argv[1:4]
rel = pathlib.Path("crates/core/src/release.rs")
text = rel.read_text()
start = text.index("fn reviewed_assets<'a>")
end = text.index("        _ => &[],", start)
body = text[start:end]
arm = re.compile(r'        \("' + re.escape(repo) + r'", "([^"]+)"\) => (.*?)(?=\n        \("|\Z)', re.S)
def fix(match):
    tuples = re.findall(r'\(\s*"[^"]+",\s*[\d_]+,\s*"[0-9a-f]{64}"\s*,?\s*\)', match.group(2))
    keep = [t for t in tuples if not re.match(r'\(\s*"[^"]*\.AppImage"', t)]
    if len(keep) == len(tuples):
        return match.group(0)
    if not keep:
        return ""
    return f'        ("{repo}", "{match.group(1)}") => &[\n' + "".join(f"            {re.sub(chr(10) + ' *', ' ', t)},\n" for t in keep) + "        ],"
body2 = arm.sub(fix, body)
body2 = re.sub(r"\n{2,}", "\n", body2)
text = text[:start] + body2 + text[end:]
text = text.replace(f"    crate::curated::{const},\n    // LOT-APPS-END", "    // LOT-APPS-END")
text = re.sub(r"\n            \(" + const + r", &\[[^\]]*\]\[\.\.\], \"[^\"]*\"\),", "", text)
text = text.replace(f"            curated::{const},\n            // LOT-IMPORTS-END", "            // LOT-IMPORTS-END")
rel.write_text(text)
cur = pathlib.Path("crates/core/src/curated.rs")
c = cur.read_text()
c = c.replace(f"            super::{const},\n            // LOT-VERIFIED-END", "            // LOT-VERIFIED-END")
c = re.sub(r"pub const " + const + r": crate::CraftApp = crate::CraftApp \{.*?\n\};\n\n", "", c, flags=re.S) if const in ("DOOP", "SONIC_VISUALISER", "ESEARCH", "BOLT_DIY", "OPENHANDS_CANVAS", "NIMBALYST") else c
if const in ("DOOP", "SONIC_VISUALISER", "ESEARCH", "BOLT_DIY", "OPENHANDS_CANVAS", "NIMBALYST"):
    c = c.replace(f"    {const},\n", "", 1)
cur.write_text(c)
nat = pathlib.Path("crates/native/src/desktop_entry.rs")
n = nat.read_text()
n = re.sub(r'        "' + re.escape(app) + r'" => \([^\n]*\),\n', "", n)
nat.write_text(n)
print("removed", app)
