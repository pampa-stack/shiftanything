"""Il catalogo firmato che l'app scarica da sola (#10).

Produce il file delle piattaforme verificate (`apps/shiftanything-tauri-proof/verified-platforms.json`),
controllato contro le schede (`crates/core/curated.json`), poi lo firma con Ed25519. La chiave privata
non entra mai nella repo né in argv: si legge solo dalla variabile d'ambiente indicata (predefinita
`SHIFT_CATALOG_SIGNING_KEY`, testo PEM PKCS#8).

    python3 tools/catalogo_remoto.py build --out DIR      # scrive DIR/shift-catalog-v1.json; alza la sequenza solo se i dati sono cambiati
    python3 tools/catalogo_remoto.py check                # esce 1 se l'edizione incorporata non coincide coi dati
    python3 tools/catalogo_remoto.py sign --in DIR/shift-catalog-v1.json --out DIR/shift-catalog-v1.signed [--key-env NOME]
    python3 tools/catalogo_remoto.py verify --in DIR/shift-catalog-v1.signed --public-key PEM

Il file pubblicato (`shift-catalog-v1.signed`) ha come prima riga la firma in base64 e poi i byte
firmati, uno stesso file e una sola richiesta per l'app.

Il formato è letto da `crates/core/src/shift_catalog.rs`; i tetti qui sotto devono restare uguali ai suoi.
"""

import argparse
import base64
import hashlib
import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
VERIFIED = ROOT / "apps" / "shiftanything-tauri-proof" / "verified-platforms.json"
EDITION = ROOT / "apps" / "shiftanything-tauri-proof" / "catalog-edition.json"
FORMAT = 1
MAX_BYTES = 4 << 20
MAX_IDS = 2000
MAX_SYSTEMS = 8
MAX_ARCHITECTURES = 8
MAX_ID_LEN = 80
# The same rules as `id_ok` and `name_ok` in crates/core/src/shift_catalog.rs.
ID_RULE = re.compile(r"[a-z0-9._-]+")
NAME_RULE = re.compile(r"[a-z0-9_]{1,16}")
PUBLIC_KEY = ROOT / "crates" / "core" / "assets" / "shift-catalog-public-key.pem"
MAX_SIGNATURE_BYTES = 128


class Refused(Exception):
    """Un controllo non torna: non si scrive e non si firma."""


def read_json(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def counts_of(verified):
    return {os_name: {arch: len(ids) for arch, ids in archs.items()} for os_name, archs in verified.items()}


def content_digest(verified):
    canonical = json.dumps(verified, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def check_inputs(cards, verified):
    """Le stesse regole che l'app applica a un file ricevuto, ricalcolate dalle fonti."""
    ids = [card["id"] for card in cards]
    if len(set(ids)) != len(ids):
        raise Refused("id duplicato tra le schede")
    if not cards:
        raise Refused("nessuna scheda")
    if len(verified) > MAX_SYSTEMS:
        raise Refused("troppi sistemi")
    for os_name, archs in verified.items():
        if len(archs) > MAX_ARCHITECTURES:
            raise Refused(f"{os_name}: troppe architetture")
        if not NAME_RULE.fullmatch(os_name) or not all(NAME_RULE.fullmatch(arch) for arch in archs):
            raise Refused(f"{os_name}: nome di sistema o architettura non valido")
        for arch, listed in archs.items():
            if any(not isinstance(i, str) or len(i) > MAX_ID_LEN or not ID_RULE.fullmatch(i) for i in listed):
                raise Refused(f"{os_name}/{arch}: id non valido")
            if len(listed) > MAX_IDS or len(set(listed)) != len(listed):
                raise Refused(f"{os_name}/{arch}: id doppi o oltre il tetto di {MAX_IDS}")
            unknown = sorted(set(listed) - set(ids))
            if unknown:
                raise Refused(f"{os_name}/{arch}: id verificati senza scheda: {', '.join(unknown[:5])}")


def load_edition():
    return read_json(EDITION) if EDITION.exists() else {"sequence": 0, "date": "1970-01-01", "content_sha256": "", "file_sha256": ""}


def render(edition, verified):
    document = {
        "format": FORMAT,
        "sequence": edition["sequence"],
        "date": edition["date"],
        "verified_platforms": verified,
        "counts": counts_of(verified),
    }
    # Chiavi ordinate: lo stesso testo lo ricostruisce il test Rust dell'edizione incorporata (BTreeMap).
    data = (json.dumps(document, separators=(",", ":"), ensure_ascii=False, sort_keys=True) + "\n").encode("utf-8")
    if len(data) > MAX_BYTES:
        raise Refused(f"il file è {len(data)} byte: il tetto è {MAX_BYTES}")
    return data


def build(out_dir, today=None):
    cards, verified, edition = read_json(CARDS), read_json(VERIFIED), load_edition()
    check_inputs(cards, verified)
    digest = content_digest(verified)
    if digest != edition["content_sha256"]:
        day = (today or datetime.now(timezone.utc)).strftime("%Y-%m-%d")
        edition = {"sequence": edition["sequence"] + 1, "date": day, "content_sha256": digest}
        edition["file_sha256"] = hashlib.sha256(render(edition, verified)).hexdigest()
        EDITION.write_text(json.dumps(edition, indent=2) + "\n", encoding="utf-8")
    data = render(edition, verified)
    if hashlib.sha256(data).hexdigest() != edition["file_sha256"]:
        raise Refused("il file prodotto non ha l'hash registrato nell'edizione")
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    (out / "shift-catalog-v1.json").write_bytes(data)
    return edition


def check_edition():
    cards, verified, edition = read_json(CARDS), read_json(VERIFIED), load_edition()
    check_inputs(cards, verified)
    if content_digest(verified) != edition["content_sha256"]:
        raise Refused("i dati sono cambiati senza una nuova edizione: lancia `build`")
    if hashlib.sha256(render(edition, verified)).hexdigest() != edition["file_sha256"]:
        raise Refused("l'hash del file registrato nell'edizione non coincide: lancia `build`")


def check_document(data):
    """Controlli prima di firmare: il file è davvero quello che l'app accetterà."""
    if len(data) > MAX_BYTES:
        raise Refused("il file supera il tetto")
    document = json.loads(data.decode("utf-8"))
    if document.get("format") != FORMAT or not isinstance(document.get("sequence"), int) or document["sequence"] < 1:
        raise Refused("formato o sequenza non validi")
    check_inputs(read_json(CARDS), document["verified_platforms"])
    if document["counts"] != counts_of(document["verified_platforms"]):
        raise Refused("i conteggi non tornano con gli id elencati")
    edition = load_edition()
    if (document["sequence"], document["date"], hashlib.sha256(data).hexdigest()) != (edition["sequence"], edition["date"], edition["file_sha256"]):
        raise Refused("il file non è quello dell'edizione incorporata: lancia `build`")


def private_key(env_name):
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import load_pem_private_key

    pem = os.environ.get(env_name)
    if not pem:
        raise Refused(f"la variabile d'ambiente {env_name} è vuota o assente")
    key = load_pem_private_key(pem.encode("utf-8"), password=None)
    if not isinstance(key, Ed25519PrivateKey):
        raise Refused("la chiave non è Ed25519")
    return key


def check_public_key(key, public_pem):
    """La chiave che firma deve essere quella che l'app ha incorporato, altrimenti tutte le app rifiuterebbero il file."""
    from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat, load_pem_public_key

    if b"-----BEGIN PUBLIC KEY-----" not in public_pem:
        raise Refused("la chiave pubblica nel repo non è ancora configurata: nessuna app accetterebbe il file")
    wanted = load_pem_public_key(public_pem).public_bytes(Encoding.Raw, PublicFormat.Raw)
    if key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw) != wanted:
        raise Refused("la chiave privata non corrisponde alla pubblica incorporata nell'app")


def sign(data, key, public_pem):
    """Il file pubblicato: riga di firma, poi i byte firmati."""
    check_public_key(key, public_pem)
    check_document(data)
    line = base64.b64encode(key.sign(data)) + b"\n"
    if len(line) > MAX_SIGNATURE_BYTES:
        raise Refused("firma troppo lunga")
    key.public_key().verify(base64.b64decode(line.strip(), validate=True), data)
    return line + data


def verify(signed, public_pem):
    from cryptography.hazmat.primitives.serialization import load_pem_public_key

    line, newline, data = signed.partition(b"\n")
    if not newline or len(line) > MAX_SIGNATURE_BYTES:
        raise Refused("manca la riga di firma")
    load_pem_public_key(public_pem).verify(base64.b64decode(line.strip(), validate=True), data)
    check_document(data)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check")
    build_cmd = commands.add_parser("build")
    build_cmd.add_argument("--out", required=True)
    sign_cmd = commands.add_parser("sign")
    sign_cmd.add_argument("--in", dest="source", required=True)
    sign_cmd.add_argument("--out", required=True)
    sign_cmd.add_argument("--key-env", default="SHIFT_CATALOG_SIGNING_KEY")
    verify_cmd = commands.add_parser("verify")
    verify_cmd.add_argument("--in", dest="source", required=True)
    verify_cmd.add_argument("--public-key", required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "check":
            check_edition()
        elif args.command == "build":
            edition = build(args.out)
            print(f"edizione {edition['sequence']} del {edition['date']} scritta in {args.out}")
        elif args.command == "sign":
            data = Path(args.source).read_bytes()
            Path(args.out).write_bytes(sign(data, private_key(args.key_env), PUBLIC_KEY.read_bytes()))
            print(f"firmato: {args.out}")
        else:
            verify(Path(args.source).read_bytes(), Path(args.public_key).read_bytes())
            print("firma e conteggi validi")
    except Refused as why:
        print(f"RIFIUTATO: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
