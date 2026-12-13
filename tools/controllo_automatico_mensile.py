#!/usr/bin/env python3
"""Il giro mensile del controllo automatico (#208): rilancia `controllo_automatico.py build` e prepara la PR.

Gli esiti di `auto-checked-platforms.json` scadono dopo 30 giorni (`STALE_DAYS`): dopo, «Installa» sparisce. Questo è lo script
(percorso fisso, nessuna valutazione) che li rinnova ogni mese, nell'ordine scritto in
`docs/verification/standard-installabile/README.md`:

1. ramo `f/controllo-automatico-AAAA-MM-GG` da origin/main (con `--apri-pr`; se esiste già online il giro non rifà niente: apre solo la PR che mancava);
2. `picks`: la scelta del pacchetto del launcher (serve `cargo`: AX42 o un Mac, mai VPS1; senza, lo script si ferma e lo dice);
3. le letture Mac: su un Mac `mac-list` + `lettura_statica_mac.py` (rilegge solo i file cambiati: ciò che è già in
   `lettura-mac.json` si salta); altrove si riusa `lettura-mac.json` com'è e si scrive nella PR che le letture non sono rinnovate;
4. `build` (GraphQL a gruppi e cache su disco), poi gli archivi Linux (`lettura_archivio_linux.py` +
   `linux-merge`) e le voci Windows (`windows-da-esiti`);
5. `check` del dato, `counts` prima e dopo, il test del controllo automatico;
6. commit dei soli file del controllo e PR con i conteggi (`--apri-pr`; altrimenti solo il testo in `CARTELLA/pr/pr.md`, fuori dalla copia).

    python3 tools/controllo_automatico_mensile.py --cache CARTELLA [--apri-pr] [--picks FILE]

`--picks FILE` salta il passo 2 e usa un risultato di `picks` già fatto (per chi non ha cargo). Non c'è nessun merge: la PR resta
aperta per una persona, che guarda i conteggi. Un passo che fallisce ferma tutto prima del commit (esce con 1, scrive quale, e riporta i file del controllo com'erano). Esce con 1 anche se `gh pr create` fallisce. Con `--apri-pr` gira solo su un Mac (le letture Mac), una macchina sola. Se non arriva in fondo (errore, SIGTERM di systemd) i file del controllo tornano com'erano; una copia già modificata si ferma prima, senza ripristinare niente. Senza `--apri-pr` il risultato sta in `CARTELLA/risultato/` e la copia resta pulita.
Il timer: `deploy/shiftanything-controllo-mensile.timer` (il giorno 1 e il 15 di ogni mese: un esito vale 30 giorni, uno al mese lascerebbe buchi).
"""

import argparse
import json
import platform
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pr_automatica
from standard_installabile import write_json

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / "tools"
AUTO = "apps/shiftanything-tauri-proof/auto-checked-platforms.json"
STANDARD = "docs/verification/standard-installabile"
FILE_DEL_CONTROLLO = [AUTO, f"{STANDARD}/counts.json", f"{STANDARD}/esiti.json", f"{STANDARD}/lettura-mac.json", f"{STANDARD}/senza-app.json"]
SISTEMI = ("macos/arm64", "linux/x64", "windows/x64")


class Fermo(RuntimeError):
    pass


def esegui(comando, radice, run, timeout=7200):
    risultato = run(comando, cwd=radice, capture_output=True, text=True, check=False, timeout=timeout)
    if risultato.returncode:
        coda = (risultato.stderr or risultato.stdout or "").strip()[-400:]
        raise Fermo(f"{' '.join(str(c) for c in comando[:3])}…: {coda}")
    return risultato.stdout


def conteggi(radice, run, scrivi=False):
    comando = [sys.executable, str(radice / "tools" / "controllo_automatico.py"), "counts"]
    if scrivi:
        comando += ["--out", str(radice / STANDARD / "counts.json")]
    return json.loads(esegui(comando, radice, run))


def giro(cache, radice=ROOT, run=subprocess.run, picks=None, e_mac=None, ha_cargo=None):
    """I passi 2-5. Torna (conteggi prima, dopo, note). Solleva Fermo se un passo fallisce."""
    e_mac = platform.system() == "Darwin" if e_mac is None else e_mac
    ha_cargo = shutil.which("cargo") is not None if ha_cargo is None else ha_cargo
    controllo = [sys.executable, str(radice / "tools" / "controllo_automatico.py")]
    cache.mkdir(parents=True, exist_ok=True)
    note = []
    prima = conteggi(radice, run)
    if picks is None:
        if not ha_cargo:
            raise Fermo("manca cargo: il giro mensile gira su AX42 o su un Mac (o con --picks FILE di un `picks` già fatto)")
        picks = cache / "picks.json"
        esegui([*controllo, "picks", "--cache", str(cache / "release"), "--out", str(picks)], radice, run)
    esiti_mac = cache / "esiti-mac.json"
    shutil.copyfile(radice / STANDARD / "lettura-mac.json", esiti_mac)  # ciò che è già letto non si rilegge
    if e_mac:
        elenco = cache / "mac-list.json"
        esegui([*controllo, "mac-list", "--cache", str(cache / "release"), "--out", str(elenco)], radice, run)
        esegui([sys.executable, str(radice / "tools" / "lettura_statica_mac.py"), str(elenco), str(esiti_mac), "--work", str(cache / "mac-work")], radice, run)
    else:
        note.append("Letture Mac non rinnovate (serve un Mac): i pacchetti Mac cambiati dall'ultimo giro non hanno «Installa» finché non si rileggono.")
    esegui([*controllo, "build", "--cache", str(cache / "release"), "--picks", str(picks), "--mac", str(esiti_mac)], radice, run)
    letture_linux = cache / "letture-linux.json"
    lavoro_linux = cache / "linux-work"
    if lavoro_linux.exists():
        shutil.rmtree(lavoro_linux)  # una cartella vuota ogni volta: ci si scaricano i pacchetti da leggere
    lavoro_linux.mkdir()
    esegui([sys.executable, str(radice / "tools" / "lettura_archivio_linux.py"), "--esiti", str(radice / STANDARD / "esiti.json"),
            "--cartella", str(lavoro_linux), "--out", str(letture_linux)], radice, run)
    esegui([*controllo, "linux-merge", "--letture", str(letture_linux)], radice, run)
    esegui([*controllo, "windows-da-esiti"], radice, run)
    esegui([*controllo, "check"], radice, run)
    esegui([sys.executable, "-m", "unittest", "discover", "-s", "tools/tests", "-p", "test_controllo_automatico.py"], radice, run)
    return prima, conteggi(radice, run, scrivi=True), note


def testo_pr(oggi, prima, dopo, note):
    righe = [f"Il giro mensile del controllo automatico ({oggi}): gli esiti scadono dopo 30 giorni, qui sono rinnovati.", "",
             "| Sistema | App con «Installa» prima | dopo |", "|---|---:|---:|"]
    for sistema in SISTEMI:
        righe.append(f"| {sistema} | {prima.get('sistemi', prima).get(sistema, {}).get('dopo', '?')} | {dopo.get('sistemi', dopo).get(sistema, {}).get('dopo', '?')} |")
    righe += ["", "Fatto da `tools/controllo_automatico_mensile.py`, nell'ordine del README di `docs/verification/standard-installabile/`: "
              "`picks`, letture Mac, `build`, archivi Linux, Windows dagli esiti, `check` e il test del controllo automatico (tutti passati: "
              "uno che fallisce ferma lo script prima del commit)."]
    righe += ["", *[f"- {n}" for n in note]] if note else []
    righe += ["", "Da guardare prima di unire: le app che escono dal dato (conteggio in calo) e quelle che entrano. Nessun merge automatico.", "",
              "🤖 Generated with [Claude Code](https://claude.com/claude-code)"]
    return "\n".join(righe)


def copia_risultato(cache, radice=None):
    """Senza --apri-pr il risultato sta nella cache (i file del controllo, con lo stesso percorso) e la copia torna pulita."""
    radice = Path(radice) if radice else Path(pr_automatica.ROOT)
    destinazione = Path(cache) / "risultato"
    for relativo in FILE_DEL_CONTROLLO:
        sorgente = Path(radice) / relativo
        if sorgente.is_file():
            (destinazione / relativo).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(sorgente, destinazione / relativo)
    return destinazione


def registra_traguardi(prima, dopo, pending):
    nuovi = []
    for categoria, raggiunti in dopo.get("traguardi", {}).items():
        precedenti = set(prima.get("traguardi", {}).get(categoria, []))
        for numero in sorted(set(raggiunti) - precedenti):
            nuovi.append({"categoria": categoria, "numero": numero, "totale": dopo[categoria]})
    write_json(pending, nuovi)


def avvisa_traguardi(pending, link):
    if not pending.is_file():
        return
    messaggi = json.loads(pending.read_text(encoding="utf-8"))
    for indice, item in enumerate(messaggi):
        oggetto = f"Sh*ftAnything: traguardo {item['numero']} {item['categoria']}"
        testo = f"Conteggio misurato: {item['totale']}. Dati del giro: {link}"
        try:
            esegui(["orca", "orchestration", "send", "--to", "bot:Regia", "--type", "status",
                    "--subject", oggetto, "--body", testo], ROOT, subprocess.run, timeout=30)
        except (Fermo, FileNotFoundError):
            ripiego = subprocess.run(["scrivi-alla-regia", oggetto], input=testo + "\n", text=True,
                                    capture_output=True, check=False, timeout=30)
            if ripiego.returncode:
                raise Fermo(f"consegna alla Regia fallita: {oggetto}")
            print(ripiego.stdout.strip())
        write_json(pending, messaggi[indice + 1:])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path, help="cartella di lavoro (e dove vanno il testo della PR e, senza --apri-pr, il risultato)")
    parser.add_argument("--picks", type=Path, help="un risultato di `picks` già fatto: salta cargo")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create (solo da un Mac)")
    parser.add_argument("--consenti-senza-mac", action="store_true",
                        help="con --apri-pr da una macchina che non è un Mac: le letture Mac non si rinnovano e i pacchetti Mac cambiati perdono «Installa»")
    argomenti = parser.parse_args(argv)
    oggi = datetime.now(timezone.utc).date().isoformat()
    ramo = f"f/controllo-automatico-{oggi}"  # la data intera: un giro al giorno al massimo, il 1 e il 15 non si pestano mai
    titolo = f"Controllo automatico: rinnovo del {oggi}"
    pending = argomenti.cache / f"traguardi-{oggi}.json"
    try:
        with pr_automatica.Guardia() as guardia:
            pr_automatica.verifica_pulita()  # una copia già modificata si ferma qui e NON si ripristina: le modifiche non sono del giro
            if argomenti.apri_pr and platform.system() != "Darwin" and not argomenti.consenti_senza_mac:
                raise Fermo("il rinnovo con PR gira su un Mac: da qui le letture Mac non si rinnovano e i pacchetti Mac cambiati perderebbero «Installa» "
                            "(una macchina sola: due PR dello stesso giorno non si uniscono). Senza --apri-pr si può provare ovunque.")
            if argomenti.apri_pr and not pr_automatica.prepara_ramo(ramo):
                esito = pr_automatica.riprendi(ramo, titolo, argomenti.cache / "pr")
                guardia.finito()
                if not esito["errore"] and esito["pr"]:
                    avvisa_traguardi(pending, esito["pr"])
                print(f"{esito['nota']} {esito['pr'] or ''}".strip(), file=sys.stderr if esito["errore"] else sys.stdout)
                return 1 if esito["errore"] else 0
            guardia.attiva(lambda: FILE_DEL_CONTROLLO)  # il giro modifica i JSON del controllo: se non arriva in fondo (errore, SIGTERM) tornano com'erano
            prima, dopo, note = giro(argomenti.cache, picks=argomenti.picks)
            if argomenti.apri_pr:
                registra_traguardi(prima, dopo, pending)
            esito = pr_automatica.pubblica(ramo, titolo, testo_pr(oggi, prima, dopo, note), FILE_DEL_CONTROLLO, titolo, argomenti.cache / "pr",
                                           apri_pr=argomenti.apri_pr)
            if argomenti.apri_pr:
                guardia.finito()
                if not esito["errore"] and esito["pr"]:
                    avvisa_traguardi(pending, esito["pr"])
            else:
                esito["nota"] += f" Risultato in {copia_risultato(argomenti.cache)} (la copia è tornata pulita)."
            print(f"{titolo}. {esito['nota']} {esito['pr'] or ''}".strip(), file=sys.stderr if esito["errore"] else sys.stdout)
            for sistema in SISTEMI:
                print(f"  {sistema}: {prima.get('sistemi', prima).get(sistema, {}).get('dopo')} → {dopo.get('sistemi', dopo).get(sistema, {}).get('dopo')}")
            return 1 if esito["errore"] else 0
    except (Fermo, pr_automatica.Errore, pr_automatica.Interrotto, OSError, ValueError, subprocess.TimeoutExpired) as errore:
        print(f"FERMO: {errore}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
