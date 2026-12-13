"""Read macOS release assets on Linux without launching code.

    systemd-run --user --scope -p MemoryMax=4G python3 tools/lettura_statica_mac_linux.py \
        elenco.json esiti.json --work target/lettura-mac-linux

Input: [{id, asset, url, sha256, bytes}], optionally with a unique key per asset.
Run with 7zip, libarchive-tools, llvm-18 and bubblewrap (Ubuntu Noble).
The receipt records the CMS signer team separately from Apple trust, which
is checked by the launcher at install time.
"""

import argparse
import fcntl
import hashlib
import json
import os
import re
import resource
import shutil
import stat
import struct
import subprocess
import tempfile
import time
from pathlib import Path
from urllib.parse import urlsplit
from xml.parsers.expat import ExpatError

from macho_team import read_team

from lettura_statica_mac import (
    ARCHIVES, MIN_FREE, NESTED, NO_BUNDLE, OUT, PKG, load_plist, read_bundle_metadata,
    read_expanded_pkg, walk,
)

LINUX_ARCHIVES = (*ARCHIVES, ".tar", ".tbz2")
MAX_DOWNLOAD = 2_200_000_000
MAX_FILE = 8 * 1024**3
MAX_PLIST = 16 * 1024**2
ARCHIVE_ARGS = ["bsdtar", "--no-same-owner", "--no-same-permissions", "--no-xattrs", "-xf", "/input"]


class Unreadable(ValueError):
    """The package could not be inspected with the supported readers."""


class Retryable(Unreadable):
    """An environmental failure that may clear on retry."""


def set_file_limit():
    resource.setrlimit(resource.RLIMIT_FSIZE, (MAX_FILE, MAX_FILE))


def sandbox(args, source, output=None):
    """Expose one input, system binaries, and an isolated output directory."""
    command = [
        "bwrap", "--unshare-all", "--die-with-parent", "--clearenv",
        "--setenv", "PATH", "/usr/bin", "--setenv", "LC_ALL", "C.UTF-8",
        "--ro-bind", "/usr", "/usr", "--ro-bind", "/lib", "/lib",
        "--ro-bind", "/bin", "/bin", "--ro-bind", "/lib64", "/lib64", "--dev", "/dev",
        "--ro-bind", str(source), "/input",
    ]
    if output is not None:
        command += ["--bind", str(output), "/output", "--chdir", "/output"]
    command += ["--remount-ro", "/", "--", *args]
    with tempfile.TemporaryFile(dir=output or source.parent) as log:
        with subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT, preexec_fn=set_file_limit) as process:
            deadline = time.monotonic() + 300
            try:
                while process.poll() is None:
                    if time.monotonic() >= deadline or (output and shutil.disk_usage(output).free < MIN_FREE):
                        raise Retryable("limite di tempo o spazio durante l'estrazione")
                    try:
                        process.wait(timeout=0.25)
                    except subprocess.TimeoutExpired:
                        continue
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
        log.seek(0)
        return process.returncode, log.read(2 * 1024**2).decode("utf-8", "replace")


def extract(args, source, directory):
    code, diagnostic = sandbox(args, source, directory)
    lines = diagnostic.splitlines()
    errors = [line for line in lines if line.startswith("ERROR:")]
    # Authors can give the drag-and-drop shortcut any name. Match its target
    # and require that the extractor suppressed every reported error.
    ignored_shortcuts = (
        args[0] == "7z" and code == 2 and errors
        and all(re.fullmatch(r"ERROR: Dangerous link path was ignored : [^:]+ : /Applications", line)
                for line in errors)
        and lines[-1:] == [f"Sub items Errors: {len(errors)}"]
    )
    if code and not ignored_shortcuts:
        if code < 0 or code == 137 or "no space left on device" in diagnostic.lower():
            raise Retryable(f"estrazione interrotta ({args[0]}, codice {code})")
        raise Unreadable(f"estrazione rifiutata ({args[0]}, codice {code})")
    for parent, directories, files in os.walk(directory, followlinks=False):
        for name in directories + files:
            mode = (Path(parent) / name).lstat().st_mode
            if not (stat.S_ISDIR(mode) or stat.S_ISREG(mode) or stat.S_ISLNK(mode)):
                raise Unreadable("file speciale nell'archivio")
    return diagnostic


def dmg_license(package):
    # UDIF trailer and resource plist as described in libyal/libmodi's
    # documentation/Mac OS disk image types.asciidoc (UDIF footer).
    with package.open("rb") as stream:
        size = package.stat().st_size
        if size < 512:
            raise Unreadable("trailer UDIF assente")
        stream.seek(-512, os.SEEK_END)
        trailer = stream.read(512)
        offset, length = struct.unpack_from(">QQ", trailer, 216)
        if trailer[:4] != b"koly" or not 0 < length <= MAX_PLIST or offset + length > size - 512:
            raise Unreadable("plist UDIF non disponibile")
        stream.seek(offset)
        plist = load_plist(stream.read(length))
    resources = plist.get("resource-fork") if isinstance(plist, dict) else None
    if not isinstance(resources, dict) or not resources.get("blkx"):
        raise Unreadable("risorse UDIF illeggibili")
    return bool(resources.keys() & {"LPic", "TEXT", "styl", "STR#"})


def open_archive(package, directory, found):
    directory.mkdir()
    if package.name.lower().endswith(".dmg"):
        found["license"] = dmg_license(package) or found.get("license", False)
        diagnostic = extract(["7z", "x", "-bd", "-bb0", "-y", "-snc", "-snt", "/input"], package, directory)
        # 7-Zip exposes the volume name as a root folder for HFS/APFS.
        volumes = [path for path in directory.iterdir() if path.is_dir() and not path.is_symlink()]
        has_volume_wrapper = bool(set(diagnostic.splitlines()) & {"Type = HFS", "Type = APFS"})
        if has_volume_wrapper and len(volumes) == 1 and not volumes[0].name.endswith(".app"):
            return volumes[0]
    elif package.name.lower().endswith(LINUX_ARCHIVES):
        extract(ARCHIVE_ARGS, package, directory)
    else:
        raise Unreadable("formato di archivio non supportato")
    return directory


def archs(executable):
    code, details = sandbox(["llvm-lipo-18", "-archs", "/input"], executable.resolve())
    return details.split() if not code else ["script"]


def plist_string(info, key):
    value = info.get(key)
    return value if isinstance(value, str) else None


def bundle_reading(bundle):
    info_path = bundle / "Contents/Info.plist"
    if info_path.resolve().is_relative_to(bundle.resolve()) and info_path.is_file():
        if info_path.stat().st_size > MAX_PLIST:
            return {"error": "Info.plist illeggibile"}
    team = None

    def read_main(executable):
        nonlocal team
        architectures = archs(executable)
        if architectures != ["script"]:
            team = read_team(executable.resolve(), sandbox)
        return architectures

    reading = read_bundle_metadata(bundle, read_main)
    for key in ("bundle_id", "version", "minimum_macos"):
        if key in reading:
            reading[key] = plist_string(reading, key)
    if "error" not in reading:
        reading.update(signature=None, team=team)
    return reading


def expand_pkg(package, directory):
    directory.mkdir()
    extract(ARCHIVE_ARGS, package, directory)
    for entry in list(directory.iterdir()):
        if entry.name.endswith(".pkg") and entry.is_file() and not entry.is_symlink():
            with tempfile.TemporaryDirectory(dir=directory.parent) as temp:
                component = Path(temp) / "component"
                component.mkdir()
                extract(ARCHIVE_ARGS, entry, component)
                entry.unlink()
                component.rename(entry)
    for component in [directory, *sorted(directory.glob("*.pkg"))]:
        if not component.is_dir() or component.is_symlink():
            continue
        for name in ("Payload", "Scripts"):
            archive = component / name
            if archive.is_file() and not archive.is_symlink():
                with tempfile.TemporaryDirectory(dir=directory.parent) as temp:
                    contents = Path(temp) / name
                    contents.mkdir()
                    extract(ARCHIVE_ARGS, archive, contents)
                    archive.unlink()
                    contents.rename(archive)


def read_archive(package, folder, found, checks):
    current = package
    for level in range(3):
        root = open_archive(current, folder / f"contenuto-{level}", found)
        bundles, nested, binaries = (sorted(paths) for paths in walk(root, LINUX_ARCHIVES))
        bundles = [path for path in bundles if "__MACOSX" not in path.relative_to(root).parts]
        nested = [path for path in nested if "__MACOSX" not in path.relative_to(root).parts]
        if bundles or len(nested) != 1 or level == 2:
            break
        if nested[0].name.lower().endswith(".pkg"):
            found["pkg"] = True
            found["inner"] = str(nested[0].relative_to(root))
            checks["bundles"] = []
            read_pkg(nested[0], folder, found, checks)
            return
        current = nested[0]
        relative = str(current.relative_to(root))
        found.setdefault("inner", relative)
        checks.setdefault("nested_archives", []).append(relative)
    checks["bundles"] = [str(bundle.relative_to(root)) for bundle in bundles]
    if not bundles:
        checks["archive_entries"] = sorted(
            str(path.relative_to(root)) for path in root.rglob("*")
            if len(path.relative_to(root).parts) <= 3
        )[:100]
    found.update(nested=bool(nested), binaries=len(binaries), nested_level=level)
    found["programs"] = sorted(str(path.relative_to(root)) for path in binaries
                               if os.access(path, os.X_OK) and path.suffix not in (".dylib", ".so"))[:20]
    for bundle in bundles:
        reading = bundle_reading(bundle)
        found.setdefault("bundles", []).append({**reading, "depth": len(bundle.relative_to(root).parts)})
        info_path = bundle / "Contents/Info.plist"
        if "error" not in reading:
            info = load_plist(info_path.read_bytes())
            details = {"bundle": str(bundle.relative_to(root)), "archs": " ".join(reading["archs"])}
            details["identity"] = {key: plist_string(info, key) for key in (
                "CFBundleIdentifier", "CFBundleShortVersionString", "CFBundleVersion", "CFBundleExecutable")}
            details["team"] = reading["team"]
            details["privileged_helper"] = bool(info.get("SMPrivilegedExecutables"))
            checks.setdefault("bundle_checks", []).append(details)


def classify(found, checks):
    bundles = found.get("bundles", [])
    if found.get("pkg"):
        return PKG, found["pkg_reason"]
    if not bundles:
        if found.get("license"):
            return OUT, "immagine con licenza e senza un'app da copiare"
        if found.get("nested"):
            return NESTED, "l'app sta in un archivio dentro l'archivio"
        if found.get("binaries"):
            return NO_BUNDLE, "solo programmi da terminale, nessuna .app"
        return OUT, "nessuna app e nessun programma nel pacchetto"
    if len(bundles) != 1:
        return OUT, "più di un'app nel pacchetto"
    app = bundles[0]
    if app.get("error"):
        return OUT, app["error"]
    if "arm64" not in app["archs"]:
        return OUT, "il programma principale non è per Apple Silicon: " + " ".join(app["archs"])
    if found.get("license"):
        return OUT, "il DMG chiede di accettare una licenza"
    if app["depth"] != 1:
        return OUT, "l'app sta in una sottocartella del pacchetto"
    if found.get("nested_level"):
        return NESTED, "l'app sta in un archivio dentro l'archivio"
    if not app["bundle_id"] or not app["version"]:
        return OUT, "identità del bundle mancante"
    if any(entry["privileged_helper"] for entry in checks.get("bundle_checks", [])):
        return OUT, "helper privilegiato dichiarato"
    checks["scope"] = "user"
    return OUT, "firma e notarizzazione da verificare su macOS"


def air_stop(found, checks, fallback):
    """Use the Air's structural stop when the Linux evidence establishes it."""
    if found.get("license"):
        return "DMG non leggibile o con SLA: non montato, nessuna risposta"
    if checks.get("bundles") == []:
        return "nessun bundle app unico; eventuali pkg/helper non eseguiti"
    bundles = found.get("bundles", [])
    if len(bundles) == 1:
        arch = bundles[0].get("archs")
        if arch == ["script"]:
            return "architettura arm64 del main non verificabile: lipo rifiuta il file"
        if arch and "arm64" not in arch:
            return "nessuna architettura arm64 nel main del bundle"
    return fallback


def read_pkg(package, folder, found, checks):
    expanded = folder / "espanso"
    expand_pkg(package, expanded)
    reason = read_expanded_pkg(expanded, found, bundle_reading)
    found["pkg_reason"] = reason or "installatore .pkg, non un'app da copiare"
    checks["scope"] = "machine" if reason is None else None


def download(item, path):
    with path.open("wb") as stream:
        result = subprocess.run(
            ["curl", "--disable", "--proto", "=https", "--proto-redir", "=https", "-fLsS",
             "--max-time", "900", "--max-filesize", str(item["bytes"]), "--", item["url"]],
            stdout=stream, stderr=subprocess.DEVNULL, check=False,
        )
    if result.returncode:
        raise Retryable(f"download non riuscito (curl {result.returncode})")
    with path.open("rb") as stream:
        return path.stat().st_size == item["bytes"] and hashlib.file_digest(stream, "sha256").hexdigest() == item["sha256"]


def validate(item):
    asset = item["asset"]
    url = urlsplit(item["url"])
    if (asset in ("", ".", "..") or Path(asset).name != asset or "\\" in asset or "\0" in asset
            or url.scheme != "https" or not url.hostname or url.username or url.password
            or not re.fullmatch(r"[a-f0-9]{64}", item["sha256"])
            or type(item["bytes"]) is not int or not 0 < item["bytes"] <= MAX_DOWNLOAD):
        raise ValueError(f"asset non valido: {item['id']}")


def inspect(item, folder):
    result = {key: item[key] for key in ("id", "asset", "url", "sha256", "bytes")}
    result.update(reader="linux-cms-v2", at=time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), checks={}, structural_pass=False, hash_verified=False)
    found = {}
    checks = result["checks"]
    try:
        # Keep the download separate from tool-controlled paths.
        package = folder / "download" / item["asset"]
        package.parent.mkdir()
        if not download(item, package):
            return {**result, "rule": OUT, "why": "dimensione o SHA-256 discordanti"}
        result["hash_verified"] = True
        if package.name.lower().endswith(".pkg"):
            found["pkg"] = True
            result["pkg_notarized"] = None
            read_pkg(package, folder, found, checks)
        else:
            read_archive(package, folder, found, checks)
        rule, why = classify(found, checks)
        apps = found.get("bundles", [])
        return {**result, "rule": rule, "why": why, "license": bool(found.get("license")),
                "inner": found.get("inner"), "programs": None if apps else found.get("programs"),
                "apps": len(apps), "app": apps[0] if len(apps) == 1 else None,
                "stop": air_stop(found, checks, why), "structural_pass": checks.get("scope") == "user"}
    except (OSError, ValueError, RuntimeError, ExpatError) as error:
        return {**result, "rule": OUT, "why": str(error) if isinstance(error, Unreadable) else type(error).__name__,
                "retry": isinstance(error, (Retryable, OSError))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("elenco", type=Path)
    parser.add_argument("esiti", type=Path)
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    items = json.loads(args.elenco.read_text())
    keys = [str(item.get("key", item["id"])) for item in items]
    if len(set(keys)) != len(keys):
        parser.error("chiavi duplicate nell'elenco")
    for item in items:
        validate(item)
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    for binary in ("curl", "bwrap", "7z", "bsdtar", "llvm-lipo-18", "openssl"):
        if not shutil.which(binary):
            parser.error(f"programma richiesto: {binary}")
    with (work / ".linux-static.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            parser.error("lettura già in corso nella directory di lavoro")
        code, diagnostic = sandbox(["true"], Path(lock.name))
        if code:
            parser.error(f"sandbox non disponibile: {diagnostic.strip()}")
        done = json.loads(args.esiti.read_text()) if args.esiti.exists() else {}
        for key, item in zip(keys, items):
            matched = done.get(key, {})
            if matched.get("reader") == "linux-cms-v2" and all(matched.get(field) == item[field] for field in ("asset", "url", "sha256", "bytes")) and not matched.get("retry"):
                continue
            if shutil.disk_usage(work).free < MIN_FREE + 3 * item["bytes"]:
                raise SystemExit("Spazio insufficiente per continuare")
            with tempfile.TemporaryDirectory(prefix="pacchetto-", dir=work) as temporary:
                done[key] = inspect(item, Path(temporary))
            with tempfile.NamedTemporaryFile(mode="w", dir=args.esiti.parent, delete=False) as receipt:
                json.dump(done, receipt, ensure_ascii=False, indent=1, sort_keys=True)
                receipt.write("\n")
            Path(receipt.name).replace(args.esiti)
            print(len(done), item["id"], "struttura conforme" if done[key]["structural_pass"] else done[key]["rule"], done[key]["why"], flush=True)


if __name__ == "__main__":
    main()
