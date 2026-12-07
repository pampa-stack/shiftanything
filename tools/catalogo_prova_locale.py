"""File di prova per vedere l'elenco e le schede scaricati in una vera finestra (#10, #81), senza la chiave vera.

Crea una coppia di chiavi di prova che esiste solo in questa esecuzione (la privata non viene salvata) e due file v2:
uno buono e uno con firma rotta. Il buono ha la sequenza e la data di oggi, 10 app in meno per Linux (così il
conteggio cambia), tutte le schede vere e in più: una cambiata (testo e stelle di Handy), una con un campo di
identità cambiato (da scartare: LocalSend rinominata), una nuova e una nuova con testo ostile. Con `--serve` li
serve su 127.0.0.1.

    python3 tools/catalogo_prova_locale.py --out DIR                  # scrive DIR/prova.pub.pem, DIR/buono/ e DIR/rotto/
    python3 tools/catalogo_prova_locale.py --out DIR --serve buono    # e serve DIR/buono su http://127.0.0.1:8099/
    python3 tools/catalogo_prova_locale.py --out DIR --stress         # il file cambia le stelle di tutte le schede

Poi, con l'app costruita con `--features catalog-test-endpoint` (build di debug):
    SHIFT_CATALOG_TEST_BASE=http://127.0.0.1:8099/ SHIFT_CATALOG_TEST_PUBLIC_KEY_FILE=DIR/prova.pub.pem <app>
"""

import argparse
import base64
import copy
import functools
import http.server
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catalogo_remoto as tool

PORT = 8099
NEW_CARD = {
    "id": "prova-scheda-nuova", "name": "Prova Scheda Nuova", "author": "Chi Scrive", "level": "base", "category": "voce", "delivery": "desktop",
    "alternatives": ["Qualcosa di a pagamento"], "license": "MIT",
    "description": {"it": "Una scheda nata dal file firmato, senza una nuova versione.", "en": "A card that came from the signed file, with no new version."},
    "repo": "https://github.com/prova-org/prova-scheda-nuova", "website": "https://prova-scheda-nuova.example.org/",
    "logo": "https://raw.githubusercontent.com/prova-org/prova-scheda-nuova/main/logo.png", "screenshots": [],
    "license_url": "https://github.com/prova-org/prova-scheda-nuova#license", "media_source": None, "agent": [],
    "review": {"method": "fonti_ufficiali", "date": "2026-11-28", "source": "https://github.com/prova-org/prova-scheda-nuova"},
    "release": {"version": "v1.0.0", "date": "2026-11-28", "source": "https://github.com/prova-org/prova-scheda-nuova/releases/tag/v1.0.0", "packages": []},
    "stars": {"count": 321, "date": "2026-11-28", "source": "https://github.com/prova-org/prova-scheda-nuova/stargazers"},
}
HOSTILE_CARD = {
    **NEW_CARD, "id": "prova-ostile", "name": "<img src=x onerror=document.title='PWNED'>", "author": "\"><script>document.title='PWNED'</script>",
    "alternatives": ["<b onmouseover=alert(1)>x</b>", "&lt;i&gt;"],
    "description": {"it": "<img src=x onerror=document.title='PWNED'> \"'><svg onload=alert(1)>", "en": "javascript:alert(1) <style>*{display:none}</style>"},
    "repo": "https://github.com/prova-org/prova-ostile", "logo": "https://raw.githubusercontent.com/prova-org/prova-ostile/main/l.png",
    "license_url": "https://github.com/prova-org/prova-ostile", "review": None,
    "release": None, "stars": None,
}


def test_files():
    """(public PEM, good file, broken file); the private keys never leave this function."""
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

    verified = tool.read_json(tool.VERIFIED)
    edition = tool.load_edition()
    linux = sorted(verified["linux"]["x64"])
    verified["linux"]["x64"] = linux[:-10]
    document = {
        "format": tool.FORMAT,
        "sequence": edition["sequence"] + 1,
        "date": edition["date"],
        "verified_platforms": verified,
        "counts": tool.counts_of(verified),
    }
    body = (json.dumps(document, separators=(",", ":")) + "\n").encode()
    key, other = Ed25519PrivateKey.generate(), Ed25519PrivateKey.generate()
    good = base64.b64encode(key.sign(body)) + b"\n" + body
    broken = base64.b64encode(other.sign(body)) + b"\n" + body
    return key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo), good, broken, document


def day_sequence(today, extra=50):
    return int(today.strftime("%Y%m%d")) * 100 + extra


def test_files_v2(stress=False, today=None):
    """File v2 di prova, firmati da una chiave che esiste solo qui: tutte le schede vere, più
    una cambiata (testo e stelle), una con un campo di identità cambiato (da scartare), una nuova e una nuova col testo ostile.
    Con `stress` tutte le schede cambiano le stelle (misura del tempo di disegno nel caso peggiore)."""
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

    from datetime import datetime, timezone

    now = today or datetime.now(timezone.utc)
    day = now.strftime("%Y-%m-%d")
    verified = tool.read_json(tool.VERIFIED)
    verified["linux"]["x64"] = sorted(verified["linux"]["x64"])[:-10]
    cards = [tool.card_view(card) for card in tool.read_json(tool.CARDS)]
    by_id = {card["id"]: card for card in cards}
    changed = by_id["handy"]
    changed["description"] = {"it": "Descrizione cambiata dal file firmato di prova.", "en": "Description changed by the signed test file."}
    changed["stars"] = {**changed["stars"], "count": 123456, "date": day}
    by_id["localsend"]["name"] = "LocalSend Rinominata"  # identità cambiata: la scheda va scartata
    if stress:
        for card in cards:
            if card.get("stars"):
                card["stars"] = {**card["stars"], "count": card["stars"]["count"] + 1, "date": day}
    cards += [copy.deepcopy(NEW_CARD), copy.deepcopy(HOSTILE_CARD)]
    for card in cards[-2:]:
        for group in ("stars", "release"):
            if card.get(group):
                card[group]["date"] = day
    cards[-1] = {key: value for key, value in cards[-1].items() if value is not None}
    block = {"sequence": day_sequence(now), "date": day}
    document = json.loads(tool.render_v2(block, verified, cards))
    body = (json.dumps(document, separators=(",", ":"), ensure_ascii=False, sort_keys=True) + "\n").encode()
    key, other = Ed25519PrivateKey.generate(), Ed25519PrivateKey.generate()
    good = base64.b64encode(key.sign(body)) + b"\n" + body
    broken = base64.b64encode(other.sign(body)) + b"\n" + body
    return key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo), good, broken, document


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True)
    parser.add_argument("--serve", choices=("buono", "rotto"))
    parser.add_argument("--stress", action="store_true", help="il v2 cambia le stelle di tutte le schede (misura del tempo di disegno)")
    parser.add_argument("--port", type=int, default=PORT)
    args = parser.parse_args(argv)
    # Una sola coppia di chiavi di prova per tutti i file: l'app ne conosce una pubblica.
    public, good, broken, document = test_files_v2(args.stress)
    out = Path(args.out)
    for name, data in (("buono", good), ("rotto", broken)):
        (out / name).mkdir(parents=True, exist_ok=True)
        (out / name / "shift-catalog-v2.signed").write_bytes(data)
    (out / "prova.pub.pem").write_bytes(public)
    counts = document["counts"]
    print(f"v2: sequenza {document['sequence']}, data {document['date']}, schede {document['card_count']}, conteggi {json.dumps(counts)}")
    if args.serve:
        handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(out / args.serve))
        print(f"servo {out / args.serve} su http://127.0.0.1:{args.port}/ (Ctrl+C per fermare)")
        http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler).serve_forever()
    return 0


if __name__ == "__main__":
    sys.exit(main())
