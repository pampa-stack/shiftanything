#!/usr/bin/env python3
"""Fixed download names (#485): copies of the release files whose name carries no version, so that
`releases/latest/download/<name>` is the same link for every release.

The four copies are byte for byte the versioned files, and their rows in SHA256SUMS.txt have the same hash. `latest.json`
and the `.sig` files do not change and never name them: the updater uses the versioned names.

    link-fissi.py make VERSION ASSETS_DIR DMG   copies the DMG, DEB, tar.gz and setup into ASSETS_DIR under the fixed names
    link-fissi.py check VERSION ASSETS_DIR DMG_SHA256
                                                checks the copies, their rows in SHA256SUMS.txt and latest.json
"""

import hashlib
import json
import re
import shutil
import sys
from pathlib import Path
from urllib.parse import urlparse

# kind -> (versioned name with `{v}`, fixed name)
FILES = {
    "dmg": ("ShiftAnything-{v}-macos-arm64.dmg", "ShiftAnything-macos-arm64.dmg"),
    "deb": ("ShiftAnything-{v}-linux-amd64.deb", "ShiftAnything-linux-amd64.deb"),
    "tar": ("ShiftAnything-{v}-linux-amd64.tar.gz", "ShiftAnything-linux-amd64.tar.gz"),
    "setup": ("ShiftAnything-{v}-windows-x64-setup.exe", "ShiftAnything-windows-x64-setup.exe"),
}
FIXED_NAMES = tuple(fixed for _, fixed in FILES.values())
VERSION = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")


class Refused(Exception):
    pass


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def versioned(kind, version):
    return FILES[kind][0].format(v=version)


def make(version, assets, dmg):
    """Copies the four files under their fixed names into `assets`; the DMG comes from `dmg`, the others are in `assets`
    under their versioned names. Returns the fixed names. A copy that does not hash like its source is an error."""
    if not VERSION.match(version):
        raise Refused("expected a three-part stable version")
    assets = Path(assets)
    sources = {"dmg": Path(dmg), **{kind: assets / versioned(kind, version) for kind in ("deb", "tar", "setup")}}
    made = []
    for kind, source in sources.items():
        target = assets / FILES[kind][1]
        if not source.is_file() or source.is_symlink():
            raise Refused(f"{source.name} is missing: the fixed copy has nothing to copy")
        if target.exists() or target.is_symlink():
            raise Refused(f"{target.name} is already there")
        shutil.copyfile(source, target)
        if sha256(source) != sha256(target):
            target.unlink()
            raise Refused(f"{target.name} does not hash like {source.name}")
        made.append(target.name)
    return made


def parse_sums(text):
    rows = {}
    for line in text.splitlines():
        match = re.fullmatch(r"([0-9a-f]{64}) [ *](\S+)", line)
        if not match:
            raise Refused(f"SHA256SUMS.txt has a line that is not a checksum: {line!r}")
        if match[2] in rows:
            raise Refused(f"SHA256SUMS.txt lists {match[2]} twice")
        rows[match[2]] = match[1]
    return rows


def check(version, assets, dmg_sha256):
    """The copies are the versioned files, their rows say so, and `latest.json` does not name them."""
    assets = Path(assets)
    sums = parse_sums((assets / "SHA256SUMS.txt").read_text(encoding="utf-8"))
    for kind, (_, fixed) in FILES.items():
        path = assets / fixed
        if not path.is_file():
            raise Refused(f"{fixed} is missing")
        real = sha256(path)
        if sums.get(fixed) != real:
            raise Refused(f"the SHA256SUMS.txt row of {fixed} is missing or does not match the file")
        if kind == "dmg":
            expected = dmg_sha256
        else:
            versioned_path = assets / versioned(kind, version)
            expected = sha256(versioned_path) if versioned_path.is_file() else None
            if sums.get(versioned(kind, version)) not in (None, real):
                raise Refused(f"{fixed} and {versioned(kind, version)} have different rows in SHA256SUMS.txt")
        if expected != real:
            raise Refused(f"{fixed} is not the same file as the versioned one")
    manifest = json.loads((assets / "latest.json").read_text(encoding="utf-8"))
    for target, platform in manifest.get("platforms", {}).items():
        name = Path(urlparse(platform.get("url", "")).path).name
        if name in FIXED_NAMES:
            raise Refused(f"latest.json names {name} for {target}: the updater uses the versioned names")
    if any(fixed in json.dumps(manifest) for fixed in FIXED_NAMES):
        raise Refused("latest.json names a fixed link")
    for name in sums:
        if name.endswith(".sig") and any(name.startswith(fixed) for fixed in FIXED_NAMES):
            raise Refused(f"{name}: the fixed copies have no signature of their own")


def main(argv):
    try:
        if len(argv) == 5 and argv[1] == "make":
            for name in make(argv[2], argv[3], argv[4]):
                print(name)
        elif len(argv) == 5 and argv[1] == "check":
            check(argv[2], argv[3], argv[4])
            print("PASS fixed download names match the versioned files")
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except (Refused, OSError, ValueError) as why:
        print(f"error: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
