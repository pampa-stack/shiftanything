#!/usr/bin/env python3
"""Quali archivi di `ai-install.json` il launcher sa aprire (#578).

Il codice (`crates/native/src/ai_install_pinned.rs`, `scan` + `unpack`) rifiuta un archivio
`.tar.gz` che contiene un link (simbolico o fisico) o un file speciale, una voce sparse GNU,
una cartella con dati, un'intestazione estesa (PAX o GNU-long) oltre 1 MiB, una chiave PAX
`size`/`GNU.sparse*`, un percorso che esce dalla cartella, più cartelle in cima, più di 20.000
voci (ogni intestazione conta, PAX e globali comprese) o più di 512 MiB spacchettati. Una voce
con Installa il cui archivio è rifiutato sarebbe un Installa che non funziona: questo strumento
legge ogni archivio in streaming (senza scrivere niente su disco), controlla anche che l'hash
sia quello del catalogo, e sposta in `unavailable` le voci che il codice rifiuterebbe, con il
motivo scritto in IT e EN. Idempotente. Mai un agente, mai `extractall`.

Uso: python3 tools/ai_install_archivi.py scansiona --cache archivi.json   # scarica tutti gli archivi (~4 GB), ~20 minuti
     python3 tools/ai_install_archivi.py applica --cache archivi.json     # riscrive ai-install.json
     python3 tools/ai_install_archivi.py check --cache archivi.json       # esce con 1 se una voce con Installa è da spostare
"""
import argparse
import concurrent.futures
import gzip
import hashlib
import json
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATI = ROOT / "crates/core/ai-install.json"
MAX_VOCI = 20_000
MAX_SPACCHETTATO = 512 * 1024 * 1024
MAX_ESTESA = 1024 * 1024

MOTIVI = {
    "archivio_con_link": (
        "L'archivio della versione contiene link o file speciali: per sicurezza il launcher non lo apre, quindi non si installa con un clic.",
        "The version's archive holds links or special files: for safety the launcher does not open it, so it is not installed in one click.",
    ),
    "archivio_troppo_vasto": (
        "L'archivio della versione ha troppi file (oltre 20.000) o pesa oltre 512 MiB spacchettato: non si installa con un clic.",
        "The version's archive has too many files (over 20,000) or is over 512 MiB unpacked: it is not installed in one click.",
    ),
    "archivio_non_sicuro": (
        "L'archivio della versione usa voci che il launcher rifiuta (sparse, cartelle con dati, intestazioni estese oltre 1 MiB, dimensioni PAX o percorsi che escono): non si installa con un clic.",
        "The version's archive uses entries the launcher refuses (sparse, folders with data, extended headers over 1 MiB, PAX sizes or escaping paths): it is not installed in one click.",
    ),
}


def classifica(voci):
    """`voci`: nome, tipo e dimensione di ogni intestazione dell'archivio, in ordine. Tipi:
    'file', 'dir', 'link', 'altro' (come prima) più 'sparse', 'estesa' (PAX/GNU-long oltre il
    tetto o no), 'dir_dati', 'paxsize' e 'insicuro' (percorsi che escono). 'paxglobale' è
    l'intestazione globale di GitHub: conta ma è sicura. Ritorna il codice del motivo per cui
    il launcher lo rifiuterebbe, oppure None. Le stesse regole di `scan` + `unpack` in
    ai_install_pinned.rs."""
    numero, totale, cime = 0, 0, set()
    link = False
    insicuro = False
    for nome, tipo, dimensione in voci:
        numero += 1
        if tipo == "paxglobale":
            continue
        if tipo == "estesa":
            # Entro il tetto è normale (PAX/GNU-long): conta ma non rifiuta né fa cima.
            if dimensione > MAX_ESTESA:
                return "archivio_non_sicuro"
            continue
        if tipo in ("sparse", "dir_dati", "paxsize", "insicuro"):
            insicuro = True
            continue
        cime.add(nome.split("/")[0] if "/" in nome else nome)
        if tipo in ("link", "altro"):
            link = True
        if tipo == "file":
            totale += dimensione
    if insicuro:
        return "archivio_non_sicuro"
    if link:
        return "archivio_con_link"
    if numero > MAX_VOCI or totale > MAX_SPACCHETTATO or len(cime) != 1:
        return "archivio_troppo_vasto"
    return None


def _leggi_ottale(campo):
    try:
        if campo[:1] >= b"\x80":
            # Codifica base-256 (binaria, big-endian): oltre 8 GiB non sta in ottale.
            return int.from_bytes(bytes(b & 0x7F if i == 0 else b for i, b in enumerate(campo)), "big")
        return int(campo.rstrip(b"\0 ").decode("ascii").strip() or "0", 8)
    except Exception:
        return None


def _nome_tar(blocco):
    nome = blocco[0:100].split(b"\0")[0].decode("utf-8", "replace")
    prefisso = blocco[345:500].split(b"\0")[0].decode("utf-8", "replace")
    return f"{prefisso}/{nome}" if prefisso else nome


def _chiave_pax_imposta_size(dati):
    """Come `pax_sets_size` in Rust: vera se un record PAX imposta `size` o `GNU.sparse*`,
    letta solo dalla chiave (mai dal valore di un percorso). Un record illeggibile conta."""
    resto = dati
    while resto:
        spazio = resto.find(b" ")
        if spazio < 0:
            return True
        try:
            lunghezza = int(resto[:spazio])
        except Exception:
            return True
        if lunghezza <= spazio + 1 or lunghezza > len(resto):
            return True
        record = resto[spazio + 1 : lunghezza]
        chiave = record.split(b"=", 1)[0]
        if chiave == b"size" or chiave.startswith(b"GNU.sparse"):
            return True
        resto = resto[lunghezza:]
    return False


def _pax_path(dati):
    """Il `path=` di un'intestazione PAX, se c'è (solo la chiave conta)."""
    resto = dati
    while resto:
        spazio = resto.find(b" ")
        if spazio < 0:
            return None
        try:
            lunghezza = int(resto[:spazio])
        except Exception:
            return None
        if lunghezza <= spazio + 1 or lunghezza > len(resto):
            return None
        record = resto[spazio + 1 : lunghezza]
        chiave, _, valore = record.partition(b"=")
        if chiave == b"path":
            return valore.decode("utf-8", "replace").rstrip("\0").removesuffix("\n")
        resto = resto[lunghezza:]
    return None


def _salta(gz, n):
    """Scarta `n` byte del flusso senza tenerli in memoria, a pezzi di 64 KiB."""
    while n > 0:
        pezzo = gz.read(min(n, 65536))
        if not pezzo:
            raise ValueError("archivio troncato")
        n -= len(pezzo)


def scansiona_tar(gz):
    """Legge il flusso decompresso a blocchi di 512 byte e rende le voci
    (nome, tipo, dimensione) con le stesse regole di `scan`: ogni intestazione conta,
    sparse e cartelle con dati rifiutate, estese oltre 1 MiB rifiutate, PAX `size`
    rifiutate. Risolve i nomi lunghi GNU e gli override `path=` PAX per la voce dopo.
    Come `scan` in Rust, non tiene mai in memoria il contenuto delle voci: i contenuti
    che servono (PAX, nomi lunghi) si leggono solo entro 1 MiB, gli altri si scorrono
    a pezzi, e una dimensione annunciata oltre il tetto si rifiuta prima di leggere."""
    voci = []
    lungo = None
    pax_path = None
    numero, totale = 0, 0
    while True:
        blocco = gz.read(512)
        if not blocco:
            break
        if len(blocco) < 512:
            raise ValueError("archivio troncato")
        if blocco == bytes(512):
            break
        if len(blocco) != 512:
            raise ValueError("archivio troncato")
        tipo = chr(blocco[156])
        dimensione = _leggi_ottale(blocco[124:136])
        if dimensione is None:
            raise ValueError("intestazione illeggibile")
        nome = _nome_tar(blocco)
        resto = dimensione + (-dimensione % 512)
        # Ogni intestazione conta, come in `scan`: oltre il tetto si registra la voce
        # e ci si ferma, così `classifica` rifiuta senza aver letto il contenuto.
        # `file` qui vuol dire voce di contenuto (i flag che sotto finiscono in
        # `insicuro` o `file` di `classifica`), come `declared` in `scan`.
        contenuto = tipo not in ("g", "x", "K", "L", "S", "5", "1", "2", "3", "4", "6")
        numero += 1
        if contenuto:
            totale += dimensione
        if numero > MAX_VOCI or totale > MAX_SPACCHETTATO:
            voci.append((nome, "file" if contenuto else "estesa", dimensione))
            break

        if tipo == "g":
            voci.append((nome or "pax_global_header", "paxglobale", dimensione))
            if dimensione > MAX_ESTESA:
                voci.append((nome, "paxsize", dimensione))
                break
            corpo = gz.read(dimensione) if dimensione else b""
            if len(corpo) < dimensione:
                raise ValueError("archivio troncato")
            _salta(gz, resto - dimensione)
            if _chiave_pax_imposta_size(corpo):
                voci.append((nome, "paxsize", dimensione))
            continue
        if tipo == "x":
            voci.append((nome, "estesa", dimensione))
            if dimensione > MAX_ESTESA:
                break
            corpo = gz.read(dimensione) if dimensione else b""
            if len(corpo) < dimensione:
                raise ValueError("archivio troncato")
            _salta(gz, resto - dimensione)
            if _chiave_pax_imposta_size(corpo):
                voci.append((nome, "paxsize", dimensione))
                continue
            override = _pax_path(corpo)
            if override:
                pax_path = override
            continue
        if tipo in ("K", "L"):
            voci.append((nome, "estesa", dimensione))
            if dimensione > MAX_ESTESA:
                break
            corpo = gz.read(dimensione) if dimensione else b""
            if len(corpo) < dimensione:
                raise ValueError("archivio troncato")
            _salta(gz, resto - dimensione)
            lungo = corpo.decode("utf-8", "replace").rstrip("\0")
            continue
        if tipo == "S":
            voci.append((nome, "sparse", dimensione))
            if dimensione > MAX_SPACCHETTATO:
                break
            _salta(gz, resto)
            continue
        if tipo == "5":
            if dimensione > 0:
                voci.append((nome, "dir_dati", dimensione))
                if dimensione > MAX_SPACCHETTATO:
                    break
                _salta(gz, resto)
            else:
                voci.append((nome, "dir", 0))
            continue
        if tipo in ("1", "2"):
            voci.append((pax_path or lungo or nome, "link", dimensione))
            lungo = pax_path = None
            _salta(gz, resto)
            continue
        if tipo in ("3", "4", "6"):
            voci.append((pax_path or lungo or nome, "altro", dimensione))
            lungo = pax_path = None
            _salta(gz, resto)
            continue
        # File regolari ('0', '\0', '7' e altri contigui): il nome lungo/PAX vale per questa voce.
        effettivo = pax_path or lungo or nome
        lungo = pax_path = None
        if not effettivo or effettivo.startswith("/") or any(p in ("", ".", "..") for p in effettivo.split("/")):
            voci.append((effettivo or nome, "insicuro", dimensione))
        else:
            voci.append((effettivo, "file", dimensione))
        _salta(gz, resto)
    return voci


class Conta:
    """Passa i byte a gzip e ne calcola l'hash, per confrontarlo con quello del catalogo."""

    def __init__(self, r):
        self.r, self.h = r, hashlib.sha256()

    def read(self, n=-1):
        b = self.r.read(n)
        self.h.update(b)
        return b


def leggi(voce):
    id_, src = voce
    req = urllib.request.Request(src["archive"], headers={"User-Agent": "ArtCraft-Launcher/archivi"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            conta = Conta(r)
            with gzip.GzipFile(fileobj=conta) as gz:
                voci = scansiona_tar(gz)
            while conta.read(1 << 20):
                pass
        if conta.h.hexdigest() != src["sha256"]:
            return id_, {"errore": "hash diverso dal catalogo"}
        motivo = classifica(voci)
        return id_, {"motivo": motivo, "voci": len(voci)}
    except Exception as e:  # rete o archivio illeggibile: si ripete, non si decide
        return id_, {"errore": str(e)[:120]}


def scansiona(cache):
    import concurrent.futures

    dati = json.loads(DATI.read_text(encoding="utf-8"))
    voci = [(e["id"], e["source"]) for e in dati["entries"] if e.get("source")]
    out = json.loads(Path(cache).read_text()) if Path(cache).exists() else {}
    da_fare = [v for v in voci if "errore" in out.get(v[0], {"errore": 1})]
    with concurrent.futures.ThreadPoolExecutor(3) as ex:
        for id_, esito in ex.map(leggi, da_fare):
            out[id_] = esito
            Path(cache).write_text(json.dumps(out, indent=1))
            if esito.get("motivo") or "errore" in esito:
                print(id_, esito, flush=True)
    sbagliate = sum(1 for v in out.values() if "errore" in v)
    print(f"{len(out)} archivi letti, {sum(1 for v in out.values() if v.get('motivo'))} da togliere, {sbagliate} con errore")
    return sbagliate == 0


def da_spostare(dati, esiti):
    return {e["id"]: esiti[e["id"]]["motivo"] for e in dati["entries"] if e.get("source") and esiti.get(e["id"], {}).get("motivo")}


def applica(cache, solo_controllo=False):
    esiti = json.loads(Path(cache).read_text())
    dati = json.loads(DATI.read_text(encoding="utf-8"))
    mancanti = [e["id"] for e in dati["entries"] if e.get("source") and "motivo" not in esiti.get(e["id"], {"errore": 1}) and "voci" not in esiti.get(e["id"], {})]
    if mancanti:
        sys.exit(f"{len(mancanti)} archivi non ancora letti (es. {mancanti[0]}): eseguire prima `scansiona`")
    spostare = da_spostare(dati, esiti)
    if solo_controllo:
        if spostare:
            sys.exit(f"{len(spostare)} voci con Installa hanno un archivio che il codice rifiuta: python3 tools/ai_install_archivi.py applica")
        print("ok")
        return
    dati["entries"] = [e for e in dati["entries"] if e["id"] not in spostare]
    dati["unavailable"] += [{"id": id_, "reason": motivo} for id_, motivo in sorted(spostare.items())]
    for motivo in set(spostare.values()):
        dati["reasons"][motivo] = {"it": MOTIVI[motivo][0], "en": MOTIVI[motivo][1]}
    dati["reasons"] = dict(sorted(dati["reasons"].items()))
    DATI.write_text(json.dumps(dati, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"spostate {len(spostare)} voci in `unavailable`; con Installa restano {len(dati['entries'])}")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("comando", choices=["scansiona", "applica", "check"])
    p.add_argument("--cache", required=True)
    a = p.parse_args()
    if a.comando == "scansiona":
        sys.exit(0 if scansiona(a.cache) else 1)
    applica(a.cache, solo_controllo=a.comando == "check")
