"""File di prova per vedere l'elenco scaricato in una vera finestra (#10), senza la chiave vera.

Crea una coppia di chiavi di prova che esiste solo in questa esecuzione (la privata non viene salvata),
un file buono (sequenza e data più nuove, 10 app in meno per Linux, così il conteggio cambia) e un
file con firma rotta. Con `--serve` li serve su 127.0.0.1.

    python3 tools/catalogo_prova_locale.py --out DIR                  # scrive DIR/prova.pub.pem, DIR/buono/ e DIR/rotto/
    python3 tools/catalogo_prova_locale.py --out DIR --serve buono    # e serve DIR/buono su http://127.0.0.1:8099/

Poi, con l'app costruita con `--features catalog-test-endpoint` (build di debug):
    SHIFT_CATALOG_TEST_BASE=http://127.0.0.1:8099/ SHIFT_CATALOG_TEST_PUBLIC_KEY_FILE=DIR/prova.pub.pem <app>
"""

import argparse
import base64
import functools
import http.server
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catalogo_remoto as tool

PORT = 8099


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


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True)
    parser.add_argument("--serve", choices=("buono", "rotto"))
    parser.add_argument("--port", type=int, default=PORT)
    args = parser.parse_args(argv)
    public, good, broken, document = test_files()
    out = Path(args.out)
    for name, data in (("buono", good), ("rotto", broken)):
        (out / name).mkdir(parents=True, exist_ok=True)
        (out / name / "shift-catalog-v1.signed").write_bytes(data)
    (out / "prova.pub.pem").write_bytes(public)
    counts = document["counts"]
    print(f"sequenza {document['sequence']}, data {document['date']}, conteggi {json.dumps(counts)}")
    if args.serve:
        handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(out / args.serve))
        print(f"servo {out / args.serve} su http://127.0.0.1:{args.port}/ (Ctrl+C per fermare)")
        http.server.ThreadingHTTPServer(("127.0.0.1", args.port), handler).serve_forever()
    return 0


if __name__ == "__main__":
    sys.exit(main())
