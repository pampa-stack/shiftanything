#!/usr/bin/env python3
"""One update file per key (#497): `latest-<ID of the key>.json`, next to the old `latest.json`.

A launcher reads the update file that has the ID of ITS compiled key in the name, so a key that changes later has its own
file and the launchers that still trust the old key keep reading theirs, never one they cannot verify.

    file-per-chiave.py make VERSION ASSETS_DIR SIGNING_PUBKEY LAUNCHER_PUBKEY
        ASSETS_DIR/latest.json was signed with SIGNING_PUBKEY. Writes the same bytes as latest-<signing ID>.json; in a bridge
        release (the launchers compile another key than the one that signs) also as latest-<launcher ID>.json: the copies built
        in this release already are this version, so for them that file offers nothing, and they never find it missing.
    file-per-chiave.py carry VERSION ASSETS_DIR FILE...
        Takes into ASSETS_DIR the files of keys still in use (each latest-<ID>.json of an earlier release, signed by key ID,
        naming an older version), so they stay published in the latest release.
    file-per-chiave.py legacy VERSION ASSETS_DIR FILE SHA256 OLD_PUBKEY
        The launchers up to 0.27.1 read releases/latest/download/latest.json, which from the new release on means the new release's
        asset (#497, until 23 Dec 2026 it must stay the bridge). Replaces ASSETS_DIR/latest.json with FILE, byte for byte, after
        checking it: exactly the file with SHA256, signed by the old key OLD_PUBKEY, downloads of this repository only, every signature verified.
    file-per-chiave.py check VERSION ASSETS_DIR LAUNCHER_PUBKEY
        The file of the launcher key and every key file in ASSETS_DIR are as above. Prints the names.
"""

import base64
import binascii
import json
import re
import shutil
import sys
from pathlib import Path
from urllib.parse import urlparse

NAME = re.compile(r"^latest-([0-9A-F]{16})\.json$")
TARGETS = ("darwin-aarch64", "linux-x86_64-deb", "windows-x86_64")
VERSION = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")


class Refused(Exception):
    pass


def numbers(version):
    if not isinstance(version, str) or not VERSION.match(version):
        raise Refused(f"{version!r} is not a three-part stable version")
    return tuple(int(part) for part in version.split("."))


def _id(record, size):
    if len(record) != size or record[:2] not in (b"Ed", b"ED"):
        raise Refused("unexpected minisign record")
    return record[2:10][::-1].hex().upper()


def key_id(public_key):
    """The ID minisign prints for a Tauri public key (base64 of the two-line text)."""
    try:
        lines = base64.b64decode(public_key.strip(), validate=True).decode("utf-8").splitlines()
        return _id(base64.b64decode(lines[1], validate=True), 42)
    except (binascii.Error, UnicodeDecodeError, IndexError):
        raise Refused("not a Tauri public key")


def signature_key_id(signature):
    """The ID of the key that made a signature (the contents of a .sig file)."""
    try:
        lines = base64.b64decode(signature.strip(), validate=True).decode("utf-8").splitlines()
        return _id(base64.b64decode(lines[1], validate=True), 74)
    except (binascii.Error, UnicodeDecodeError, IndexError):
        raise Refused("not a Tauri signature")


def read_manifest(path):
    try:
        manifest = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as why:
        raise Refused(f"{Path(path).name} cannot be read: {why}")
    platforms = manifest.get("platforms") if isinstance(manifest, dict) else None
    if not isinstance(platforms, dict) or not all(isinstance(platforms.get(target), dict) for target in TARGETS):
        raise Refused(f"{Path(path).name} has not the three platforms")
    return manifest


def signers(manifest):
    return {signature_key_id(manifest["platforms"][target].get("signature", "")) for target in TARGETS}


def make(version, assets, signing_key, launcher_key):
    numbers(version)
    assets = Path(assets)
    source = assets / "latest.json"
    manifest = read_manifest(source)
    signing, launcher = key_id(signing_key), key_id(launcher_key)
    if manifest.get("version") != version or signers(manifest) != {signing}:
        raise Refused("latest.json is not this version signed by the signing key")
    names = [f"latest-{signing}.json"]
    if launcher != signing:
        names.append(f"latest-{launcher}.json")
    for name in names:
        shutil.copyfile(source, assets / name)
    return names


def check_carried(version, path):
    match = NAME.match(Path(path).name)
    if not match:
        raise Refused(f"{Path(path).name} is not named latest-<key ID>.json")
    manifest = read_manifest(path)
    if signers(manifest) != {match.group(1)}:
        raise Refused(f"{Path(path).name} has signatures of another key than the one in its name")
    if numbers(manifest.get("version")) >= numbers(version):
        raise Refused(f"{Path(path).name} offers version {manifest['version']}, not an older one than {version}")
    for target in TARGETS:
        url = urlparse(manifest["platforms"][target].get("url", ""))
        if url.scheme != "https" or f"/releases/download/v{manifest['version']}/" not in url.path:
            raise Refused(f"{Path(path).name}: the {target} package is not a release download of {manifest['version']}")
    return match.group(1)


def carry(version, assets, files):
    numbers(version)
    names = []
    for file in files:
        check_carried(version, file)
        target = Path(assets) / Path(file).name
        if target.exists():
            raise Refused(f"{target.name} is already in the release: it would be replaced")
        shutil.copyfile(file, target)
        names.append(target.name)
    return names


RELEASES = "https://github.com/pampa-stack/shiftanything/releases/download/"
VERIFIER = Path(__file__).resolve().parent / "verify-updater-signature.py"


def fetch(url, destination):
    """Downloads a release package (https only, from RELEASES) to `destination`."""
    import urllib.request

    if not url.startswith(RELEASES):
        raise Refused(f"{url} is not a download of this repository's releases")
    with urllib.request.urlopen(url, timeout=120) as response, open(destination, "wb") as out:  # noqa: S310 - prefix checked above
        shutil.copyfileobj(response, out)


def legacy(version, assets, file, sha256, old_public_key):
    """Puts the bridge file in place of latest.json. It is accepted only if it is exactly the file whose SHA-256 is given, it is signed
    by the OLD registered key (a manifest signed with the new key is refused: it is not the bridge), it points only to downloads of
    this repository's releases, and every signature verifies for real, with verify-updater-signature.py, on the package it points to."""
    import hashlib
    import subprocess
    import tempfile

    numbers(version)
    data = Path(file).read_bytes()
    if hashlib.sha256(data).hexdigest() != sha256.strip().lower():
        raise Refused("the legacy latest.json is not the file with the given SHA-256")
    manifest = read_manifest(file)
    offered = numbers(manifest.get("version"))
    if offered >= numbers(version):
        raise Refused(f"the legacy latest.json offers {manifest['version']}, not an older version than {version}")
    if signers(manifest) != {key_id(old_public_key)}:
        raise Refused("the legacy latest.json is not signed by the old registered key")
    prefix = f"{RELEASES}v{manifest['version']}/"
    with tempfile.TemporaryDirectory() as scratch:
        for target in TARGETS:
            platform = manifest["platforms"][target]
            url = platform.get("url", "")
            if not url.startswith(prefix) or "/" in url[len(prefix):] or not url[len(prefix):]:
                raise Refused(f"the legacy {target} package is not a download of {prefix}")
            package = Path(scratch) / target / url[len(prefix):]
            package.parent.mkdir()
            fetch(url, package)
            Path(f"{package}.sig").write_text(platform["signature"])
            result = subprocess.run([sys.executable, str(VERIFIER), old_public_key, str(package), manifest["version"]], capture_output=True, text=True)
            if result.returncode != 0:
                raise Refused(f"the legacy signature for {target} does not verify with the old key: {result.stderr.strip()}")
    target = Path(assets) / "latest.json"
    if not target.is_file():
        raise Refused("latest.json is not in the release folder yet")
    target.write_bytes(data)
    return ["latest.json"]


def check(version, assets, launcher_key):
    numbers(version)
    assets = Path(assets)
    launcher = key_id(launcher_key)
    files = sorted(path for path in assets.glob("latest-*.json"))
    if f"latest-{launcher}.json" not in {path.name for path in files}:
        raise Refused(f"latest-{launcher}.json, the file of the launchers' key, is missing")
    for path in files:
        match = NAME.match(path.name)
        if not match:
            raise Refused(f"{path.name} is not named latest-<key ID>.json")
        manifest = read_manifest(path)
        if signers(manifest) == {match.group(1)}:
            continue
        # Only the bridge case: the file of the key the launchers compile, when this very release is signed by another key.
        if not (match.group(1) == launcher and manifest.get("version") == version):
            raise Refused(f"{path.name} has signatures of another key than the one in its name")
    return [path.name for path in files]


def main(argv):
    try:
        if len(argv) == 6 and argv[1] == "make":
            names = make(argv[2], argv[3], argv[4], argv[5])
        elif len(argv) >= 4 and argv[1] == "carry":
            names = carry(argv[2], argv[3], argv[4:])
        elif len(argv) == 7 and argv[1] == "legacy":
            names = legacy(argv[2], argv[3], argv[4], argv[5], argv[6])
        elif len(argv) == 5 and argv[1] == "check":
            names = check(argv[2], argv[3], argv[4])
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except (Refused, OSError) as why:
        print(f"error: {why}", file=sys.stderr)
        return 1
    for name in names:
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
