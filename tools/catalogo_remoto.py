"""Il catalogo firmato che l'app scarica da sola (#10).

Produce il file delle piattaforme verificate (`apps/shiftanything-tauri-proof/verified-platforms.json`),
controllato contro le schede (`crates/core/curated.json`), poi lo firma con Ed25519. La chiave privata
non entra mai nella repo né in argv: si legge solo dalla variabile d'ambiente indicata (predefinita
`SHIFT_CATALOG_SIGNING_KEY`, testo PEM PKCS#8).

    python3 tools/catalogo_remoto.py build --out DIR [--release]  # scrive DIR/shift-catalog-v1.json e DIR/shift-catalog-v2.json; alza la sequenza solo se i dati sono cambiati
    python3 tools/catalogo_remoto.py release --out DIR    # il punto unico del rilascio: build --release, poi check --release; dice se l'edizione va committata
    python3 tools/catalogo_remoto.py check [--release]    # esce 1 se i dati o le schede non sono validi; con --release anche se l'edizione (v1 e v2) è vecchia rispetto ai dati

L'edizione (`catalog-edition.json`: sequenza, data, hash) si rigenera **solo al rilascio** (#344). Una PR di dati non la tocca: `build` senza
`--release` non la scrive, e `check` senza `--release` non chiede che sia aggiornata. Così due PR di dati non si bloccano a vicenda.

    python3 tools/catalogo_remoto.py sign --in DIR/shift-catalog-v1.json --out DIR/shift-catalog-v1.signed [--key-env NOME]
    python3 tools/catalogo_remoto.py sign --in DIR/shift-catalog-v2.json --out DIR/shift-catalog-v2.signed
    python3 tools/catalogo_remoto.py verify --in DIR/shift-catalog-v1.signed --public-key PEM

Il file pubblicato (`shift-catalog-v1.signed`) ha come prima riga la firma in base64 e poi i byte
firmati, uno stesso file e una sola richiesta per l'app.

Il v2 (`shift-catalog-v2.signed`, #81) porta in più le schede (`cards`, solo le chiavi della scheda) e `card_count`; la sua
`sequence` è `AAAAMMGGnn` e dice il giorno di `date`. Il v1 resta com'è: la 0.22.0 legge solo quello.

Il formato è letto da `crates/core/src/shift_catalog.rs`; i tetti qui sotto devono restare uguali ai suoi.
"""

import argparse
import base64
import hashlib
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
VERIFIED = ROOT / "apps" / "shiftanything-tauri-proof" / "verified-platforms.json"
AUTO_CHECKED = ROOT / "apps" / "shiftanything-tauri-proof" / "auto-checked-platforms.json"
EDITION = ROOT / "apps" / "shiftanything-tauri-proof" / "catalog-edition.json"
FORMAT = 1
FORMAT_V2 = 2
FORMAT_REPO = "shift-repo-v1"
MAX_REPO_BYTES = 16 << 20
# Il feed delle release (#661, `tools/feed_rilasci.py`): ha un `schema`, non un `format`, e un tetto suo.
SCHEMA_RELEASES = "shift-releases-v1"
MAX_RELEASES_BYTES = 24 << 20
MAX_CARDS = 2500
# Le chiavi di una scheda che viaggiano nel file (le stesse che `crates/core/src/shift_cards.rs` legge); `functions` resta incorporato.
CARD_KEYS = (
    "id name author level delivery category description alternatives license repo website logo screenshots license_url media_source "
    "review agent release stars popularity platform_support platform_scope_complete distribution releases edition screenshot_credits"
).split()
CARD_ID_RULE = re.compile(r"[a-z0-9][a-z0-9-]{1,63}")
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


def no_duplicate_keys(pairs):
    """Una chiave doppia in un oggetto: serde e Python terrebbero l'ultima in silenzio, qui è un errore."""
    keys = [key for key, _ in pairs]
    if len(set(keys)) != len(keys):
        raise Refused("chiave doppia in un oggetto JSON: " + ", ".join(sorted({k for k in keys if keys.count(k) > 1})))
    return dict(pairs)


def read_json(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle, object_pairs_hook=no_duplicate_keys)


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


def card_view(card):
    """La scheda come viaggia nel file: solo le chiavi della scheda (niente `functions`, che resta incorporato)."""
    return {key: card[key] for key in CARD_KEYS if key in card}


def check_cards(cards):
    """Forma delle schede del v2. Le regole di merito (link, testi, nomi) le applica l'app alla ricezione."""
    if not cards or len(cards) > MAX_CARDS:
        raise Refused(f"{len(cards)} schede: devono essere tra 1 e {MAX_CARDS}")
    ids = [card.get("id") for card in cards]
    if any(not isinstance(i, str) or not CARD_ID_RULE.fullmatch(i) for i in ids):
        raise Refused("un id di scheda non è nella forma ammessa")
    if len(set(ids)) != len(ids):
        raise Refused("id duplicato tra le schede")


def load_auto_checked():
    return read_json(AUTO_CHECKED) if AUTO_CHECKED.exists() else {}


def check_auto_checked(auto, cards, verified):
    """Forma del dato del controllo automatico (#208): le regole di `controllo_automatico.py`."""
    import controllo_automatico

    try:
        controllo_automatico.validate(auto, {card["id"] for card in cards}, verified)
    except controllo_automatico.Refused as why:
        raise Refused(str(why)) from why


def content_digest_v2(verified, cards, auto=None):
    canonical = json.dumps({"verified": verified, "cards": cards, "auto": auto or {}}, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def next_sequence_v2(previous, today):
    """`AAAAMMGGnn`: il primo del giorno dopo l'ultimo già usato."""
    base = int(today.strftime("%Y%m%d")) * 100
    return max(previous + 1, base + 1)


def date_of_sequence(sequence):
    digits = str(sequence // 100)
    return f"{digits[:4]}-{digits[4:6]}-{digits[6:]}"


def render_v2(block, verified, cards, auto=None):
    document = {
        "format": FORMAT_V2,
        "sequence": block["sequence"],
        "date": block["date"],
        "verified_platforms": verified,
        "counts": counts_of(verified),
        "cards": cards,
        "card_count": len(cards),
        "auto_checked": auto or {},
    }
    data = (json.dumps(document, separators=(",", ":"), ensure_ascii=False, sort_keys=True) + "\n").encode("utf-8")
    if len(data) > MAX_BYTES:
        raise Refused(f"il file v2 è {len(data)} byte: il tetto è {MAX_BYTES}")
    return data


def build(out_dir, today=None, write_edition=True):
    cards, verified, edition = read_json(CARDS), read_json(VERIFIED), load_edition()
    check_inputs(cards, verified)
    digest = content_digest(verified)
    changed = False
    if digest != edition["content_sha256"]:
        day = (today or datetime.now(timezone.utc)).strftime("%Y-%m-%d")
        v2 = edition.get("v2")
        edition = {"sequence": edition["sequence"] + 1, "date": day, "content_sha256": digest}
        edition["file_sha256"] = hashlib.sha256(render(edition, verified)).hexdigest()
        if v2:
            edition["v2"] = v2
        changed = True
    data = render(edition, verified)
    if hashlib.sha256(data).hexdigest() != edition["file_sha256"]:
        raise Refused("il file prodotto non ha l'hash registrato nell'edizione")
    views = [card_view(card) for card in cards]
    check_cards(views)
    auto = load_auto_checked()
    check_auto_checked(auto, cards, verified)
    v2_digest = content_digest_v2(verified, views, auto)
    block = edition.get("v2") or {"sequence": 0, "date": "1970-01-01", "content_sha256": ""}
    if v2_digest != block["content_sha256"]:
        sequence = next_sequence_v2(block["sequence"], today or datetime.now(timezone.utc))
        edition["v2"] = {"sequence": sequence, "date": date_of_sequence(sequence), "content_sha256": v2_digest}
        changed = True
    if changed and write_edition:
        EDITION.write_text(json.dumps(edition, indent=2) + "\n", encoding="utf-8")
    data_v2 = render_v2(edition["v2"], verified, views, auto)
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    (out / "shift-catalog-v1.json").write_bytes(data)
    (out / "shift-catalog-v2.json").write_bytes(data_v2)
    return edition


HEX64 = re.compile(r"[0-9a-f]{64}")


def check_edition_shape(edition):
    """Il file dell'edizione è ben fatto, qualunque cosa dicano i dati: vale in ogni PR."""
    if not isinstance(edition.get("sequence"), int) or edition["sequence"] < 1:
        raise Refused("l'edizione non ha una sequenza valida")
    try:
        datetime.strptime(edition.get("date", ""), "%Y-%m-%d")
    except ValueError as why:
        raise Refused("l'edizione non ha una data valida") from why
    if not all(isinstance(edition.get(key), str) and HEX64.fullmatch(edition[key]) for key in ("content_sha256", "file_sha256")):
        raise Refused("gli hash dell'edizione non sono sha256")
    block = edition.get("v2")
    if not block or not isinstance(block.get("sequence"), int):
        raise Refused("manca l'edizione v2: lancia `release`")
    if date_of_sequence(block["sequence"]) != block.get("date"):
        raise Refused("la sequenza v2 non dice il giorno della sua data")
    if not isinstance(block.get("content_sha256"), str) or not HEX64.fullmatch(block["content_sha256"]):
        raise Refused("l'hash dell'edizione v2 non è uno sha256")


def check_edition_data(cards, verified, edition, auto, release=False):
    """Il controllo, su dati già letti (dal disco o da un commit). Senza `release` (ogni PR): dati e schede validi, edizione ben fatta;
    l'edizione può essere più vecchia dei dati, perché si rigenera solo al rilascio. Con `release`: l'edizione v1 e v2 deve essere
    quella dei dati e delle schede di adesso."""
    check_inputs(cards, verified)
    views = [card_view(card) for card in cards]
    check_cards(views)
    check_auto_checked(auto, cards, verified)
    render_v2({"sequence": 1, "date": "1970-01-01"}, verified, views, auto)  # il tetto di 4 MiB
    check_edition_shape(edition)
    if not release:
        return
    if content_digest(verified) != edition["content_sha256"]:
        raise Refused("l'elenco delle verificate è cambiato dopo l'ultima edizione: lancia `release --out DIR` e committa l'edizione")
    if hashlib.sha256(render(edition, verified)).hexdigest() != edition["file_sha256"]:
        raise Refused("l'hash del file registrato nell'edizione non coincide: lancia `release --out DIR`")
    if content_digest_v2(verified, views, auto) != edition["v2"]["content_sha256"]:
        raise Refused("le schede sono cambiate dopo l'ultima edizione v2: lancia `release --out DIR` e committa l'edizione")


def check_edition(release=False):
    check_edition_data(read_json(CARDS), read_json(VERIFIED), load_edition(), load_auto_checked(), release)


def check_edition_at(commit, root=ROOT):
    """Il controllo `release` sui file di `commit`, non della cartella: i pacchetti vengono da un commit, e una cartella aggiornata
    dopo la compilazione non deve far passare un'edizione vecchia (#369)."""
    resolved = subprocess.run(["git", "-C", str(root), "rev-parse", "--verify", "--end-of-options", f"{commit}^{{commit}}"],
                              capture_output=True, text=True, timeout=30)
    if resolved.returncode != 0:
        raise Refused(f"il commit {commit} non c'è in questa repo")
    sha = resolved.stdout.strip()

    def data(path, default=None):
        relative = None
        for base in (Path(root).resolve(), ROOT.resolve()):  # the repo given, else this repo's own layout
            try:
                relative = Path(path).resolve().relative_to(base).as_posix()
                break
            except ValueError:
                continue
        if relative is None:
            raise Refused(f"{path} non è dentro la repo")
        shown = subprocess.run(["git", "-C", str(root), "show", f"{sha}:{relative}"], capture_output=True, timeout=30)
        if shown.returncode != 0:
            if default is None:
                raise Refused(f"{relative} manca nel commit {sha}")
            return default
        return json.loads(shown.stdout.decode("utf-8"), object_pairs_hook=no_duplicate_keys)

    check_edition_data(data(CARDS), data(VERIFIED), data(EDITION), data(AUTO_CHECKED, {}), release=True)
    return sha


def fetch_main(root=ROOT, hidden=()):
    """Aggiorna `origin/main` prima di confrontarci l'edizione: senza `fetch` il confronto userebbe una main vecchia. `fetch` lancia ssh,
    helper delle credenziali e hook: le variabili in `hidden` (la chiave privata del catalogo) non arrivano a nessuno di loro."""
    env = {name: value for name, value in os.environ.items() if name not in hidden}
    try:
        return subprocess.run(["git", "-C", str(root), "fetch", "--quiet", "origin", "main"], capture_output=True, timeout=120, env=env).returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        return False


def git_text(*args):
    return subprocess.run(["git", "-C", str(EDITION.parent), *args], capture_output=True, text=True, timeout=30)


def edition_on_main(main_ref="refs/remotes/origin/main"):
    """Vero se `catalog-edition.json` è uguale a quello di `origin/main` (come l'ultima `fetch` l'ha lasciato), falso se è diverso o se
    `origin/main` non c'è, None se non siamo in una repo git. La firma pretende «già su main»: l'edizione firmata è quella che esce."""
    try:
        if git_text("rev-parse", "--is-inside-work-tree").returncode != 0:
            return None
        top = git_text("rev-parse", "--show-toplevel").stdout.strip()
        relative = EDITION.resolve().relative_to(Path(top).resolve()).as_posix()
        shown = subprocess.run(["git", "-C", top, "show", f"{main_ref}:{relative}"], capture_output=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired, ValueError):
        return None
    return shown.returncode == 0 and shown.stdout == EDITION.read_bytes()


def edition_committed():
    """Vero se `catalog-edition.json` è uguale a quello dell'ultimo commit, falso se ha modifiche, None se non si può sapere (niente git, file fuori da una repo)."""
    try:
        folder = str(EDITION.parent)
        inside = subprocess.run(["git", "-C", folder, "rev-parse", "--is-inside-work-tree"], capture_output=True, text=True, timeout=30)
        if inside.returncode != 0:
            return None
        tracked = subprocess.run(["git", "-C", folder, "ls-files", "--error-unmatch", "--", EDITION.name], capture_output=True, text=True, timeout=30)
        changed = subprocess.run(["git", "-C", folder, "status", "--porcelain", "--", EDITION.name], capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return None
    return tracked.returncode == 0 and not changed.stdout.strip()


def read_signed_document(data):
    if len(data) > MAX_RELEASES_BYTES:
        raise Refused("il file supera il tetto")
    document = json.loads(data.decode("utf-8"), object_pairs_hook=no_duplicate_keys)
    if not isinstance(document, dict):
        raise Refused("il documento non è un oggetto JSON")
    if len(data) > MAX_REPO_BYTES and document.get("schema") != SCHEMA_RELEASES:
        raise Refused("il file supera il tetto")
    return document


def check_document(data):
    """Controlli prima di firmare: il file è davvero quello che l'app accetterà."""
    document = read_signed_document(data)
    if document.get("schema") == SCHEMA_RELEASES:
        from feed_rilasci import Refused as FeedRefused, check_parsed

        try:
            check_parsed(document)
        except FeedRefused as error:
            raise Refused(f"feed delle release non valido: {error}") from error
        return
    if document.get("format") == FORMAT_REPO:
        from catalogo_repo import validate_entries

        try:
            validate_entries(document.get("entries"))
        except (KeyError, TypeError, ValueError) as error:
            raise Refused(f"catalogo Repo non valido: {error}") from error
        return
    if len(data) > MAX_BYTES:
        raise Refused("il file supera il tetto")
    if document.get("format") == FORMAT_V2:
        return check_document_v2(data, document)
    if document.get("format") != FORMAT or not isinstance(document.get("sequence"), int) or document["sequence"] < 1:
        raise Refused("formato o sequenza non validi")
    check_inputs(read_json(CARDS), document["verified_platforms"])
    if document["counts"] != counts_of(document["verified_platforms"]):
        raise Refused("i conteggi non tornano con gli id elencati")
    edition = load_edition()
    if (document["sequence"], document["date"], hashlib.sha256(data).hexdigest()) != (edition["sequence"], edition["date"], edition["file_sha256"]):
        raise Refused("il file non è quello dell'edizione incorporata: lancia `build`")


def utc_today():
    return datetime.now(timezone.utc).date()


def check_document_v2(data, document):
    sequence = document.get("sequence")
    if not isinstance(sequence, int) or sequence < 1 or date_of_sequence(sequence) != document.get("date"):
        raise Refused("la sequenza v2 non dice il giorno della sua data")
    cards = document.get("cards")
    if not isinstance(cards, list) or document.get("card_count") != len(cards):
        raise Refused("le schede e il loro numero non tornano")
    check_cards(cards)
    check_inputs(read_json(CARDS), document["verified_platforms"])
    if document["counts"] != counts_of(document["verified_platforms"]):
        raise Refused("i conteggi non tornano con gli id elencati")
    edition = load_edition()
    block = edition.get("v2") or {}
    if (sequence, document["date"]) != (block.get("sequence"), block.get("date")):
        raise Refused("il file v2 non è quello dell'ultima edizione: lancia `build` e committa l'edizione")
    views = [card_view(card) for card in read_json(CARDS)]
    auto = document.get("auto_checked") or {}
    check_auto_checked(auto, read_json(CARDS), document["verified_platforms"])
    if cards != views or auto != load_auto_checked() or content_digest_v2(document["verified_platforms"], cards, auto) != block.get("content_sha256"):
        raise Refused("le schede del file non sono quelle di `curated.json` (o l'edizione è vecchia): lancia `build`")
    if datetime.strptime(document["date"], "%Y-%m-%d").date() > utc_today() + timedelta(days=1):
        raise Refused("la data del file v2 è dopo domani: l'app lo rifiuterebbe")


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
    check_cmd = commands.add_parser("check")
    check_cmd.add_argument("--release", action="store_true", help="chiede anche che l'edizione v2 coincida con le schede (all'uscita)")
    check_cmd.add_argument("--commit", help="con --release: controlla i file di questo commit, non quelli della cartella")
    build_cmd = commands.add_parser("build")
    build_cmd.add_argument("--out", required=True)
    build_cmd.add_argument("--release", action="store_true", help="scrive anche `catalog-edition.json` (solo al rilascio: una PR di dati non lo tocca)")
    release_cmd = commands.add_parser("release", help="il punto unico del rilascio: rigenera l'edizione, la controlla, dice se va committata")
    release_cmd.add_argument("--out", required=True)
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
            if args.commit:
                if not args.release:
                    raise Refused("--commit vale solo con --release")
                print(f"edizione pronta per il rilascio nel commit {check_edition_at(args.commit)}")
            else:
                check_edition(args.release)
        elif args.command == "build":
            edition = build(args.out, write_edition=args.release)
            print(f"edizione {edition['sequence']} del {edition['date']} scritta in {args.out}")
            if not args.release:
                print("catalog-edition.json NON scritto: si rigenera solo al rilascio (`release --out DIR`), una PR di dati non lo tocca", file=sys.stderr)
        elif args.command == "release":
            edition = build(args.out, write_edition=True)
            check_edition(release=True)
            print(f"edizione {edition['sequence']} (v2 {edition['v2']['sequence']}) del {edition['date']} scritta in {args.out} e controllata")
            if edition_committed() is False:
                print("catalog-edition.json è cambiato: committalo (e fallo entrare in main) PRIMA di firmare", file=sys.stderr)
        elif args.command == "sign":
            data = Path(args.source).read_bytes()
            # Repo and the release feed have their own document and publishing cycle. The v1/v2 app edition
            # must still match the committed edition on main before signing.
            kind = read_signed_document(data)
            if kind.get("format") != FORMAT_REPO and kind.get("schema") != SCHEMA_RELEASES:
                check_edition(release=True)
                if edition_committed() is False:
                    raise Refused("catalog-edition.json ha modifiche non committate: committa l'edizione prima di firmare")
                if edition_on_main() is not None and not fetch_main(hidden=(args.key_env,)):
                    raise Refused("`git fetch origin main` non è riuscito: senza la main aggiornata non si può sapere se l'edizione è già su main")
                if edition_on_main() is False:
                    raise Refused("catalog-edition.json non è quello di origin/main (fai `git fetch`): unisci prima l'edizione in main, poi firma")
            Path(args.out).write_bytes(sign(data, private_key(args.key_env), PUBLIC_KEY.read_bytes()))
            print(f"firmato: {args.out}")
        else:
            verify(Path(args.source).read_bytes(), Path(args.public_key).read_bytes())
            print("firma e documento validi")
    except Refused as why:
        print(f"RIFIUTATO: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
