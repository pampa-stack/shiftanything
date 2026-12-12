"""Lettura statica dei pacchetti Mac dello standard: scarica, legge firma e architettura, cancella.

Va eseguito su un Mac Apple Silicon di lavoro. L'app non viene mai aperta né eseguita: si usano
solo strumenti di Apple in lettura (`hdiutil`, `codesign`, `spctl`, `lipo`, `plutil`). A un'immagine con
licenza non si risponde mai: per leggere solo nome, identificativo e firma dell'app se ne fa una copia
senza finestra di licenza (`hdiutil convert`, come fa Homebrew), che si cancella subito; l'esito resta
«licenza con consenso» e il launcher mostra il testo alla persona. Le regole di lettura
vengono da `docs/verification/cicli-mac-026/parte-4/static-air.py` (PR #441).

    python3 lettura_statica_mac.py elenco.json esiti.json --work CARTELLA

`elenco.json`: `[{id, url, asset, sha256, bytes}]`. La cartella di lavoro è nuova o già di questo
script (file `.lettura-statica`); i percorsi da cancellare si scrivono in `da-cancellare.txt` prima
di crearli e si cancellano solo quelli. Una seconda esecuzione salta ciò che è già in `esiti.json`.
"""

import argparse
import hashlib
import json
import os
import plistlib
import shutil
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path, PurePosixPath

MIN_FREE = 6 * 1024**3
MACHO = (b"\xcf\xfa\xed\xfe", b"\xfe\xed\xfa\xcf", b"\xca\xfe\xba\xbe", b"\xbe\xba\xfe\xca", b"\xca\xfe\xba\xbf", b"\xce\xfa\xed\xfe")
ARCHIVES = (".dmg", ".zip", ".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".pkg")

# What the launcher needs to install the package. `nessuna` is the only one it does today.
NONE, UNSIGNED_CONSENT, LICENSE_CONSENT = "nessuna", "apri_senza_firma_con_consenso", "licenza_dmg_con_consenso"
NO_BUNDLE, NESTED, PKG = "eseguibile_senza_app", "archivio_nell_archivio", "installatore_pkg"
OUT = "fuori"
# What `codesign` says of a program signed only by the linker, in a bundle nobody sealed: macOS runs
# it, and the launcher installs it with the person's consent (`install/macos_consent.rs`).
UNSEALED = "code has no resources but signature indicates they must be present"
# What `codesign --strict` refuses and the signature never seals (#503). The launcher takes only these off its private copy,
# before verifying it (`copy_bundle` in `crates/native/src/install.rs`); the reading does the same, on a copy of its own.
FINDER_ATTRIBUTES = ("com.apple.FinderInfo", "com.apple.ResourceFork")
APPLE_DOUBLE_MAGIC = b"\x00\x05\x16\x07"


def command(args, timeout=300):
    result = subprocess.run(args, capture_output=True, timeout=timeout, check=False)
    return result.returncode, result.stdout.decode("utf-8", "replace"), result.stderr.decode("utf-8", "replace")


def strip_finder_metadata(bundle, run=command):
    """Toglie dalla COPIA `bundle` solo `com.apple.FinderInfo` e `com.apple.ResourceFork`, i file AppleDouble `._*` e le cartelle
    `__MACOSX`, come il launcher: mai altri attributi, mai un link seguito."""
    for name in FINDER_ATTRIBUTES:
        code, _, why = run(["/usr/bin/xattr", "-d", "-r", "-s", name, str(bundle)], 600)
        if code:
            raise RuntimeError(f"pulizia della copia non riuscita: {why.strip()[-200:]}")
    for parent, dirs, files in os.walk(bundle, followlinks=False):
        for name in list(dirs):
            path = Path(parent) / name
            if name == "__MACOSX" and not path.is_symlink():
                shutil.rmtree(path)
                dirs.remove(name)
        for name in files:
            path = Path(parent) / name
            if name.startswith("._") and path.is_file() and not path.is_symlink():
                with path.open("rb") as stream:
                    if stream.read(4) == APPLE_DOUBLE_MAGIC:
                        path.unlink()


def staged_copy(bundle, stage, run=command):
    """La copia privata che il launcher verificherebbe: `ditto` come lui, poi `strip_finder_metadata`. La firma si legge su questa."""
    stage.mkdir(parents=True, exist_ok=True)
    target = stage / bundle.name
    code, _, why = run(["/usr/bin/ditto", "--rsrc", "--extattr", "--noacl", str(bundle), str(target)], 900)
    if code:
        raise RuntimeError(f"copia dell'app non riuscita: {why.strip()[-200:]}")
    strip_finder_metadata(target, run)
    return target


def signature_of(bundle, run=command):
    """`developer_id_notarizzata`, `non_developer_id`, `non_firmata` or `firma_non_valida`, with the team."""
    code, _, details = run(["/usr/bin/codesign", "-dv", "--verbose=2", str(bundle)])
    if code:
        return ("non_firmata" if "not signed at all" in details else "firma_non_valida"), None
    fields = dict(line.split("=", 1) for line in details.splitlines() if "=" in line)
    team = fields.get("TeamIdentifier")
    team = None if team in (None, "not set") else team
    code, _, why = run(["/usr/bin/codesign", "--verify", "--all-architectures", "--deep", "--strict", str(bundle)])
    if code:
        return ("non_developer_id" if UNSEALED in why else "firma_non_valida"), None
    if team is None:
        return "non_developer_id", None
    # The same requirement the launcher applies: Developer ID Application of this team, notarized.
    requirement = ('=anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and '
                   f'certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "{team}"')
    if run(["/usr/bin/codesign", "--verify", "--all-architectures", "--strict", "-R", requirement, str(bundle)])[0]:
        return "non_developer_id", team
    code, out, err = run(["/usr/sbin/spctl", "--assess", "--type", "execute", "--ignore-cache", "--no-cache", "-vv", str(bundle)])
    if code or "source=Notarized Developer ID" not in out + err:
        return "non_developer_id", team
    if run(["/usr/bin/codesign", "--verify", "--check-notarization", "-R=notarized", str(bundle)])[0]:
        return "non_developer_id", team
    return "developer_id_notarizzata", team


def load_plist(data):
    """Un file di configurazione Apple, anche quando è un XML che comincia con `<!DOCTYPE` senza la riga `<?xml` (GUI.for.SingBox, #451):
    macOS lo legge, `plistlib` riconosce l'XML solo da `<?xml` o `<plist`. Un file davvero illeggibile alza `ValueError`."""
    try:
        return plistlib.loads(data)
    except plistlib.InvalidFileException:
        body = data.lstrip(b"\xef\xbb\xbf \t\r\n")
        if not body.startswith(b"<!DOCTYPE"):
            raise
        return plistlib.loads(b'<?xml version="1.0" encoding="UTF-8"?>\n' + body)


def read_bundle(bundle, run=command, stage=None):
    """`stage`: una cartella dove fare la copia privata su cui si verifica la firma, come fa il launcher (il pacchetto aperto è in sola lettura e può
    portare attributi del Finder che `codesign --strict` rifiuta). Senza, si verifica il bundle così com'è."""
    info_path = bundle / "Contents/Info.plist"
    if not info_path.is_file() or not info_path.resolve().is_relative_to(bundle.resolve()):
        return {"error": "Info.plist assente o fuori dal bundle"}
    try:
        info = load_plist(info_path.read_bytes())
    except (ValueError, OSError):
        return {"error": "Info.plist illeggibile"}
    executable = bundle / "Contents/MacOS" / str(info.get("CFBundleExecutable") or "")
    found = {"bundle_name": bundle.name.removesuffix(".app"), "bundle_id": info.get("CFBundleIdentifier"),
             "version": info.get("CFBundleShortVersionString"), "minimum_macos": info.get("LSMinimumSystemVersion")}
    if not executable.is_file() or not executable.resolve().is_relative_to(bundle.resolve()):
        return {**found, "error": "eseguibile principale assente"}
    code, archs, _ = run(["/usr/bin/lipo", "-archs", str(executable)])
    found["archs"] = archs.split() if not code else ["script"]
    found["signature"], found["team"] = signature_of(staged_copy(bundle, stage, run) if stage else bundle, run)
    return found


def walk(directory):
    """Bundles, nested archives and Mach-O files of an opened package; links are never followed."""
    bundles, nested, binaries = [], [], []
    for parent, dirs, files in os.walk(directory, followlinks=False):
        for name in list(dirs):
            path = Path(parent) / name
            if path.is_symlink():
                dirs.remove(name)
            elif name.endswith(".app"):
                bundles.append(path)
                dirs.remove(name)
        for name in files:
            path = Path(parent) / name
            if path.is_symlink() or not path.is_file():
                continue
            if name.lower().endswith(ARCHIVES):
                nested.append(path)
                continue
            try:
                with path.open("rb") as stream:
                    if stream.read(4) in MACHO:
                        binaries.append(path)
            except OSError:
                continue
    return bundles, nested, binaries


def open_package(package, directory, mounts, found):
    """Mounts or unpacks `package` into the empty `directory`; a reason when it cannot."""
    name = package.name.lower()
    if name.endswith(".dmg"):
        code, info, err = command(["/usr/bin/hdiutil", "imageinfo", "-plist", str(package)])
        if code:
            return "immagine non leggibile: " + err.strip()[-200:]
        if load_plist(info.encode()).get("Properties", {}).get("Software License Agreement"):
            found["license"] = True
            # A copy without the licence window, next to the download, only to read the bundle's identity.
            copy = directory.parent / f"{directory.name}-senza-finestra"
            code, _, err = command(["/usr/bin/hdiutil", "convert", str(package), "-format", "UDTO", "-o", str(copy)], 900)
            if code:
                return "copia senza finestra di licenza non riuscita: " + err.strip()[-200:]
            package = copy.with_name(copy.name + ".cdr")
        code, _, err = command(["/usr/bin/hdiutil", "attach", "-readonly", "-nobrowse", "-noautoopen", "-mountpoint",
                                str(directory), str(package)])
        if code:
            return "mount rifiutato: " + err.strip()[-200:]
        mounts.append(directory)
        return None
    listed, listing, _ = command(["/usr/bin/tar", "-tf", str(package)])
    if listed or any(Path(line).is_absolute() or ".." in Path(line).parts for line in listing.splitlines()):
        return "archivio non leggibile o con percorsi fuori dalla cartella"
    extract = (["/usr/bin/ditto", "-x", "-k", str(package), str(directory)] if name.endswith(".zip")
               else ["/usr/bin/tar", "--no-same-owner", "-xf", str(package), "-C", str(directory)])
    code, _, err = command(extract, 600)
    return "estrazione rifiutata: " + err.strip()[-200:] if code else None


def installed_under_applications(location, relative):
    """Where `relative` (in a component's Payload) lands with `install-location`; `None` outside `/Applications`.
    A location naming `..` never lands anywhere: it is refused wherever it points."""
    place = PurePosixPath(location or "/")
    if not place.is_absolute() or ".." in place.parts or ".." in relative.parts:
        return None
    installed = place.joinpath(*relative.parts)
    if ".." in installed.parts:
        return None
    return str(installed) if installed == PurePosixPath("/Applications") or PurePosixPath("/Applications") in installed.parents else None


def link_stays_inside(root, path):
    """A link the package carries is only metadata when what it names stays inside `root`."""
    try:
        target = os.readlink(path)
    except OSError:
        return False
    base = Path(target) if os.path.isabs(target) else path.parent / target
    return os.path.realpath(base).startswith(os.path.realpath(root) + os.sep)


PACKAGE_INFO_MAX_BYTES = 1_000_000


def package_location(path):
    """The `install-location` of a real `PackageInfo` (`<pkg-info install-location="…">`), `/` when
    the element names none, `None` when malformed. Parsed as XML, never searched as text; entity
    declarations are refused outright, so a hostile file cannot blow up the reading. A file past
    the size cap is never read, not even partially."""
    try:
        if path.stat().st_size > PACKAGE_INFO_MAX_BYTES:
            return None
        text = path.read_bytes()
    except OSError:
        return None
    if len(text) > PACKAGE_INFO_MAX_BYTES or b"<!doctype" in text.lower():
        return None
    try:
        root = ET.fromstring(text)
    except (ET.ParseError, RecursionError):
        return None
    if root.tag != "pkg-info":
        return None
    return root.get("install-location", "/")


def expand_and_read_pkg(package, folder, found, run=command):
    """Expands a `.pkg` and reads the app it installs in `/Applications`: `None` when it does, or the reason it
    has no «Installa» (scripts, destinations outside `/Applications`, no app or more than one)."""
    expanded = folder / "espanso"
    # `pkgutil` makes the destination itself: a leftover from an earlier run would mix two packages.
    shutil.rmtree(expanded, ignore_errors=True)
    code, _, err = run(["/usr/sbin/pkgutil", "--expand-full", str(package), str(expanded)], 600)
    if code:
        return "pacchetto non espandibile: " + err.strip()[-200:]
    if expanded.is_symlink() or not expanded.is_dir():
        return "contenuto espanso illeggibile"
    wrappers = sorted(path for path in expanded.iterdir() if path.name.endswith(".pkg") and (path.is_dir() or path.is_symlink()))
    if any(path.is_symlink() for path in wrappers):
        return "collegamento nel contenuto installato"
    if wrappers:
        components = wrappers
    elif (
        (expanded / "PackageInfo").is_file()
        and not (expanded / "PackageInfo").is_symlink()
        and (expanded / "Payload").is_dir()
        and not (expanded / "Payload").is_symlink()
    ):
        components = [expanded]
    else:
        return "nessun componente nel pacchetto"
    bundles, binaries = [], []
    for component in components:
        scripts = component / "Scripts"
        if scripts.is_symlink():
            return "collegamento nel contenuto installato"
        if scripts.exists():
            if not scripts.is_dir():
                return "script di installazione illeggibili"
            try:
                present = sorted(path.name for path in scripts.iterdir())
            except OSError:
                return "script di installazione illeggibili"
            if present:
                bad = [name for name in present if name.lower().startswith(("preinstall", "postinstall"))]
                return "script di installazione nel pacchetto: " + ", ".join((bad or present)[:4])
        info = component / "PackageInfo"
        if info.is_file() and not info.is_symlink():
            try:
                too_big = info.stat().st_size > PACKAGE_INFO_MAX_BYTES
            except OSError:
                too_big = False
            if too_big:
                return "PackageInfo troppo grande"
            location = package_location(info)
            if location is None:
                return "PackageInfo illeggibile"
            if (
                not isinstance(location, str)
                or not location.startswith("/")
                or len(location) > 300
                or any(ord(cell) < 32 for cell in location)
                or ".." in PurePosixPath(location).parts
            ):
                return "destinazione di installazione illeggibile"
        else:
            location = "/"
        payload = component / "Payload"
        if payload.is_symlink():
            return "collegamento nel contenuto installato"
        if not payload.is_dir():
            return "contenuto mancante nel componente"
        for parent, dirs, files in os.walk(payload, followlinks=False):
            for name in list(dirs):
                path = Path(parent) / name
                here = path.relative_to(payload)
                installed = installed_under_applications(location, here)
                if installed is None:
                    return "installa fuori da /Applications: " + str(here)[:100]
                if path.is_symlink():
                    if not name.endswith(".app") and link_stays_inside(payload, path):
                        dirs.remove(name)
                        continue
                    return "collegamento nel contenuto installato"
                if not path.is_dir():
                    return "collegamento nel contenuto installato"
                # /Applications/Foo.app can come from location=/, or from location=/Applications.
                # Walk its internals as well, so package links are still checked.
                if name.endswith(".app") and PurePosixPath(installed).parent == PurePosixPath("/Applications"):
                    bundles.append(path)
            for name in files:
                path = Path(parent) / name
                if path.is_symlink() and not link_stays_inside(payload, path):
                    return "collegamento nel contenuto installato"
                if not path.is_symlink() and not path.is_file():
                    return "collegamento nel contenuto installato"
                here = path.relative_to(payload)
                if installed_under_applications(location, here) is None:
                    return "installa fuori da /Applications: " + str(here)[:100]
                try:
                    with path.open("rb") as stream:
                        if stream.read(4) in MACHO:
                            binaries.append((payload, path))
                except OSError:
                    continue
    if len(bundles) != 1:
        found.update(bundles=[], nested=False, binaries=len(binaries),
                     programs=sorted(str(path.relative_to(home)) for home, path in binaries
                                     if os.access(path, os.X_OK) and path.suffix not in (".dylib", ".so"))[:20])
        return None
    app = bundles[0]
    # La firma si verifica sulla copia privata, come per gli archivi: il contenuto espanso può portare
    # gli attributi del Finder che `codesign --strict` rifiuta (#506).
    stage = folder / "copie" / "pkg-0"
    reading = read_bundle(app, run, stage=stage)
    shutil.rmtree(stage, ignore_errors=True)
    found.update(bundles=[{**reading, "depth": 1}], nested=False, binaries=0)
    return None


def classify(found):
    """The rule the launcher needs, and why, from what was read."""
    licensed = found.get("license")
    if found.get("pkg"):
        return PKG, "installatore .pkg, non un'app da copiare"
    bundles = found.get("bundles", [])
    if not bundles:
        if licensed:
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
    if app["signature"] == "non_firmata":
        return OUT, "non firmata"
    if app["signature"] == "firma_non_valida":
        return OUT, "firma presente ma non valida"
    if licensed:
        return LICENSE_CONSENT, "il DMG chiede di accettare una licenza"
    if app["signature"] == "non_developer_id":
        return UNSIGNED_CONSENT, "firmata, ma non Developer ID notarizzata"
    if app.get("depth") != 1:
        return OUT, "l'app sta in una sottocartella del pacchetto"
    if found.get("nested_level"):
        return NESTED, "l'app sta in un archivio dentro l'archivio"
    if not app.get("bundle_id") or not app.get("team"):
        return OUT, "identità del bundle mancante"
    return NONE, ""


def inspect(item, work, plan):
    package_name = item["asset"]
    assert package_name not in ("", ".", "..") and "/" not in package_name and item["url"].startswith("https://github.com/")
    assert all(c.isalnum() or c == "-" for c in item["id"])
    folder = work / "pacchetti" / item["id"]
    assert not folder.exists(), f"cartella già presente: {folder}"
    with plan.open("a", encoding="utf-8") as handle:
        handle.write(str(folder) + "\n")
    folder.mkdir(parents=True)
    mounts, found = [], {}
    result = {"id": item["id"], "asset": package_name, "sha256": item["sha256"], "at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    try:
        package = folder / package_name
        code, _, err = command(["/usr/bin/curl", "--proto", "=https", "--proto-redir", "=https", "-fLsS", "--max-time", "900",
                                "--max-filesize", "2200000000", "-o", str(package), item["url"]], 920)
        if code:
            return {**result, "rule": OUT, "why": "download non riuscito: " + err.strip()[-200:], "retry": True}
        digest = hashlib.sha256()
        with package.open("rb") as stream:
            for block in iter(lambda: stream.read(1 << 20), b""):
                digest.update(block)
        if digest.hexdigest() != item["sha256"]:
            return {**result, "rule": OUT, "why": "il file scaricato non ha l'hash pubblicato"}
        is_pkg = package_name.lower().endswith(".pkg")
        if is_pkg:
            code, out, _ = command(["/usr/sbin/pkgutil", "--check-signature", str(package)])
            signature = {line.strip() for line in out.splitlines()}
            result["pkg_notarized"] = not code and "Notarization: trusted by the Apple notary service" in signature
            blocked = expand_and_read_pkg(package, folder, found)
            if blocked is not None:
                return {**result, "rule": PKG, "why": blocked, "license": False,
                        "inner": None, "programs": None, "apps": 0, "app": None}
        else:
            current = package
            for level in range(2):
                directory = folder / f"contenuto-{level}"
                directory.mkdir()
                why = open_package(current, directory, mounts, found)
                if why:
                    return {**result, "rule": OUT, "why": why}
                bundles, nested, binaries = walk(directory)
                if bundles or len(nested) != 1 or level == 1:
                    found.update(bundles=[], nested=bool(nested), binaries=len(binaries), nested_level=level)
                    # The bare programs the launcher could wrap in a bundle of its own.
                    found["programs"] = sorted(str(b.relative_to(directory)) for b in binaries
                                               if os.access(b, os.X_OK) and b.suffix not in (".dylib", ".so"))[:20]
                    for number, bundle in enumerate(bundles):
                        reading = read_bundle(bundle, stage=folder / "copie" / f"{level}-{number}")
                        found["bundles"].append({**reading, "depth": len(bundle.relative_to(directory).parts)})
                        shutil.rmtree(folder / "copie" / f"{level}-{number}", ignore_errors=True)
                    break
                if nested[0].name.lower().endswith(".pkg"):
                    found["pkg"] = True
                    break
                found["inner"] = str(nested[0].relative_to(directory))
                current = nested[0]
        rule, why = classify(found)
        apps = found.get("bundles") or []
        if is_pkg and rule == NONE:
            team = apps[0].get("team")
            if not result["pkg_notarized"] or not team or not any(
                line.startswith("1. Developer ID Installer: ") and line.endswith(f" ({team})")
                for line in signature
            ):
                rule, why = PKG, "firma notarizzata del pacchetto o team dell'app non verificati"
        return {**result, "rule": rule, "why": why, "license": bool(found.get("license")),
                "inner": found.get("inner"), "programs": found.get("programs") if not apps else None,
                "apps": len(apps), "app": apps[0] if len(apps) == 1 else None}
    except Exception as error:  # one unreadable package must not stop the others
        return {**result, "rule": OUT, "why": f"lettura fallita: {type(error).__name__}", "retry": True}
    finally:
        for mount in reversed(mounts):
            if command(["/usr/bin/hdiutil", "detach", str(mount)])[0] and command(["/usr/bin/hdiutil", "detach", "-force", str(mount)])[0]:
                raise SystemExit(f"STOP: immagine ancora montata in {mount}; niente cancellato")
        assert str(folder) in plan.read_text(encoding="utf-8").splitlines()
        shutil.rmtree(folder)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("elenco", type=Path)
    parser.add_argument("esiti", type=Path)
    parser.add_argument("--work", type=Path, required=True)
    args = parser.parse_args(argv)
    assert sys.platform == "darwin" and os.uname().machine == "arm64", "serve un Mac Apple Silicon"
    work = args.work.resolve()
    if not work.exists():
        work.mkdir(parents=True)
        (work / ".lettura-statica").touch()
    assert (work / ".lettura-statica").is_file(), "la cartella di lavoro non è di questo script"
    done = json.loads(args.esiti.read_text(encoding="utf-8")) if args.esiti.exists() else {}
    for item in json.loads(args.elenco.read_text(encoding="utf-8")):
        old = done.get(item["id"])
        if old and old["sha256"] == item["sha256"] and not old.get("retry"):
            continue
        if shutil.disk_usage(work).free < MIN_FREE + 3 * item.get("bytes", 0):
            print(item["id"], "saltata: spazio insufficiente", flush=True)
            continue
        done[item["id"]] = inspect(item, work, work / "da-cancellare.txt")
        args.esiti.write_text(json.dumps(done, indent=1, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
        print(len(done), item["id"], done[item["id"]]["rule"], done[item["id"]]["why"], flush=True)
    print("FINE", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
