"""Il catalogo AI come feed firmato `shift-ai-v1` (0.30, PR 7, #578).

    python3 tools/catalogo_ai.py build --out shift-ai-v1.json          # da crates/core/ai.json
    python3 tools/catalogo_remoto.py sign --in shift-ai-v1.json --out shift-ai-v1.signed
    python3 tools/catalogo_remoto.py verify --in shift-ai-v1.signed --public-key crates/core/assets/shift-catalog-public-key.pem
    python3 tools/catalogo_ai.py misura --voci 10000                  # peso, firma e caricamento di un feed sintetico

Stessa busta del feed Repo: riga di firma Ed25519 (chiave già incorporata nell'app), poi i byte firmati. Tetti: 10.000 voci e
16 MiB di JSON firmato. Le voci hanno la forma di `ai.json`, meno `compatible`: si ricava da `kind` e da `ai-programmi.json`
(stesso calcolo di `ai_catalogo.compatibili`), così 10.000 voci pesano circa un quinto in meno. Il file incorporato in app
resta a 500 voci (`ai_catalogo.TETTO`) finché i client non leggono il feed.
"""

import argparse
import copy
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_catalogo as ai_tool  # noqa: E402
from catalogo_remoto import FORMAT_AI, MAX_REPO_BYTES, Refused, no_duplicate_keys  # noqa: E402

MAX_ENTRIES = 10_000


def serializza(documento):
    blob = (json.dumps(documento, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    if len(blob) > MAX_REPO_BYTES:
        raise ValueError(f"il feed AI pesa {len(blob)} byte, oltre il tetto di {MAX_REPO_BYTES}")
    return blob


def feed_da_catalogo(catalogo):
    """Il documento del feed: le voci di `ai.json` senza `compatible` (si ricava al caricamento)."""
    if len(catalogo["entries"]) > MAX_ENTRIES:
        raise ValueError(f"oltre {MAX_ENTRIES} voci")
    voci = [{chiave: valore for chiave, valore in voce.items() if chiave != "compatible"} for voce in catalogo["entries"]]
    voci.sort(key=lambda voce: (-voce["stars"]["count"], voce["id"]))
    return {"format": FORMAT_AI, "checked_on": catalogo["checked_on"], "filter": catalogo["filter"], "sources": catalogo["sources"], "entries": voci}


def catalogo_da_feed(documento, programmi):
    """Il contrario: rimette `compatible` perché le regole di `ai_catalogo.controlla` siano le stesse del file incorporato."""
    voci = [{**voce, "compatible": ai_tool.compatibili(voce["kind"], programmi)} for voce in documento["entries"]]
    return {"format": 1, "checked_on": documento["checked_on"], "filter": documento["filter"], "sources": documento["sources"], "entries": voci}


def validate_document(documento):
    """Tutte le regole del catalogo AI, con il tetto del feed. Alza ValueError/KeyError/TypeError se qualcosa non torna."""
    if documento.get("format") != FORMAT_AI:
        raise ValueError("formato non shift-ai-v1")
    voci = documento.get("entries")
    if not isinstance(voci, list) or len(voci) > MAX_ENTRIES:
        raise ValueError(f"servono al massimo {MAX_ENTRIES} voci")
    if any("compatible" in voce for voce in voci):
        raise ValueError("`compatible` non va nel feed: si ricava da kind")
    try:
        ai_tool.controlla(catalogo_da_feed(documento, ai_tool.leggi_json(ai_tool.PROGRAMMI)), ai_tool.leggi_json(ai_tool.PROGRAMMI),
                          ai_tool.leggi_json(ai_tool.CATEGORIE), ai_tool.app_del_catalogo(), tetto=MAX_ENTRIES)
    except ai_tool.Errore as errore:
        raise ValueError(str(errore)) from errore


def build(percorso_ai=ai_tool.AI):
    documento = feed_da_catalogo(ai_tool.leggi_json(percorso_ai))
    validate_document(documento)
    json.loads(serializza(documento), object_pairs_hook=no_duplicate_keys)
    return serializza(documento)


def voci_sintetiche(catalogo, quante):
    """Per misurare il peso: le voci vere ripetute con id e repo nuovi (non passano i controlli di frase doppia, non servono lì)."""
    base = catalogo["entries"]
    voci = []
    for numero in range(quante):
        voce = copy.deepcopy(base[numero % len(base)])
        nome = f"sintetico{numero}/repo{numero}"
        voce.update({"id": ai_tool.id_voce(nome), "repo": f"https://github.com/{nome}"})
        voci.append(voce)
    return voci


def misura(quante):
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    import base64

    catalogo = ai_tool.leggi_json(ai_tool.AI)
    catalogo = {**catalogo, "entries": voci_sintetiche(catalogo, quante)}
    inizio = time.perf_counter()
    blob = serializza(feed_da_catalogo(catalogo))
    t_build = time.perf_counter() - inizio
    chiave = Ed25519PrivateKey.generate()
    inizio = time.perf_counter()
    riga = base64.b64encode(chiave.sign(blob)) + b"\n"
    t_firma = time.perf_counter() - inizio
    inizio = time.perf_counter()
    chiave.public_key().verify(base64.b64decode(riga.strip()), blob)
    t_verifica = time.perf_counter() - inizio
    inizio = time.perf_counter()
    letto = json.loads(blob)
    t_lettura = time.perf_counter() - inizio
    return {"voci": len(letto["entries"]), "byte": len(blob), "mib": round(len(blob) / 2**20, 2), "tetto_mib": MAX_REPO_BYTES / 2**20,
            "secondi": {"costruzione": round(t_build, 3), "firma": round(t_firma, 3), "verifica": round(t_verifica, 3), "lettura_json": round(t_lettura, 3)}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sotto = parser.add_subparsers(dest="comando", required=True)
    sotto.add_parser("build").add_argument("--out", required=True)
    sotto.add_parser("misura").add_argument("--voci", type=int, default=MAX_ENTRIES)
    argomenti = parser.parse_args(argv)
    try:
        if argomenti.comando == "build":
            blob = build()
            Path(argomenti.out).write_bytes(blob)
            print(f"{len(json.loads(blob)['entries'])} voci, {len(blob)} byte")
        else:
            print(json.dumps(misura(argomenti.voci), indent=2))
    except (ValueError, KeyError, TypeError, Refused) as errore:
        print(f"RIFIUTATO: {errore}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
