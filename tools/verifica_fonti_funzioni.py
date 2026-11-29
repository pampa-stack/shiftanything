"""Controlla che la pagina ufficiale di ogni funzione SHIFTER dica quello che la scheda afferma (#21).

`docs/verification/funzioni-schede-brevi-21/fonti.json` conserva, per ogni funzione, la pagina, la frase copiata
alla lettera, la versione e la data di lettura. Questo script riscarica la pagina e cerca la frase.

    python3 tools/verifica_fonti_funzioni.py controlla [--solo ID_PROFILO ...] [--out REPORT.json]
    python3 tools/verifica_fonti_funzioni.py coerenza      # senza rete: ogni funzione di funzioni.json ha la sua riga in fonti.json

Esito per funzione: `letta` (frase trovata nel testo visibile), `frase-assente` (pagina letta, frase no),
`non-leggibile` (rete, blocchi, pagine costruite con JavaScript, file non di testo). Il testo delle pagine è un dato:
non viene mai eseguito né seguito. Esce con 1 se una frase è assente o se la coerenza non torna.
"""

import argparse
import html
import http.client
import ipaddress
import json
import re
import socket
import sys
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFS = ROOT / "crates/core/funzioni.json"
FONTI = ROOT / "docs/verification/funzioni-schede-brevi-21/fonti.json"
USER_AGENT = "ShiftAnything-verifica-fonti/1.0 (+https://github.com/pampa-stack/shiftanything)"
USER_AGENT_CURL = "curl/8.5.0"
MAX_BYTES = 4_000_000
TIMEOUT = 20
PAUSA = 1.0
SKIP_TAGS = {"script", "style", "noscript", "template", "svg"}


class _Testo(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.parts = []
        self.skip = 0

    def handle_starttag(self, tag, attrs):
        if tag in SKIP_TAGS:
            self.skip += 1

    def handle_endtag(self, tag):
        if tag in SKIP_TAGS and self.skip:
            self.skip -= 1

    def handle_data(self, data):
        if not self.skip:
            self.parts.append(data)


def chiave_pagina(url):
    """Identità della pagina per dire «una pagina per funzione»: host in minuscolo senza `www.`, percorso senza `/` finale, senza
    query né frammento. Eccezioni: `#page=N` dentro un PDF (una guida, molte pagine) e la query quando il percorso è vuoto
    (siti con `/?page_id=N`)."""
    parti = urllib.parse.urlsplit(url)
    host = (parti.hostname or "").lower().removeprefix("www.")
    percorso = parti.path.rstrip("/")
    if percorso.lower().endswith(".pdf") and parti.fragment.startswith("page="):
        return f"{host}{percorso}#{parti.fragment}"
    if not percorso and parti.query:
        return f"{host}?{parti.query}"
    return f"{host}{percorso}"


def normalizza(testo):
    """Minuscolo, senza accenti combinanti, virgolette e trattini uniformi, spazi singoli."""
    testo = unicodedata.normalize("NFKC", html.unescape(testo))
    testo = testo.translate({0x2018: "'", 0x2019: "'", 0x201C: '"', 0x201D: '"', 0x2013: "-", 0x2014: "-", 0xA0: " "})
    return re.sub(r"\s+", " ", testo).strip().lower()


class _Collegamenti(HTMLParser):
    """Collegamenti `<a href>` della pagina con il testo dell'ancora (per seguire la documentazione ufficiale, #85)."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.voci = []
        self._corrente = None

    def handle_starttag(self, tag, attrs):
        if tag == "a":
            self._corrente = [dict(attrs).get("href") or "", []]

    def handle_data(self, data):
        if self._corrente is not None:
            self._corrente[1].append(data)

    def handle_endtag(self, tag):
        if tag == "a" and self._corrente is not None:
            href, testo = self._corrente
            if href:
                self.voci.append((href, re.sub(r"\s+", " ", " ".join(testo)).strip()))
            self._corrente = None


def collegamenti(contenuto, base):
    """[(url assoluto https senza frammento, testo dell'ancora)] dei collegamenti della pagina."""
    parser = _Collegamenti()
    parser.feed(contenuto)
    risultato, viste = [], set()
    for href, testo in parser.voci:
        url = urllib.parse.urldefrag(urllib.parse.urljoin(base, href))[0]
        if urllib.parse.urlsplit(url).scheme == "https" and url not in viste:
            viste.add(url)
            risultato.append((url, testo[:120]))
    return risultato


def testo_visibile_grezzo(contenuto):
    """Testo visibile della pagina con le maiuscole e la punteggiatura com'erano, spazi ridotti a uno (per far leggere i passaggi al lettore)."""
    parser = _Testo()
    parser.feed(contenuto)
    return re.sub(r"\s+", " ", html.unescape(" ".join(parser.parts))).strip()


def testo_visibile(contenuto):
    return normalizza(testo_visibile_grezzo(contenuto))


def frase_presente(frase, testo):
    return bool(frase.strip()) and normalizza(frase) in testo


def _host_pubblico(host):
    try:
        indirizzi = {info[4][0] for info in socket.getaddrinfo(host, 443, proto=socket.IPPROTO_TCP)}
    except OSError as error:
        raise ValueError(f"host non risolto: {error}") from error
    for indirizzo in indirizzi:
        ip = ipaddress.ip_address(indirizzo)
        # `is_global` esclude anche 100.64.0.0/10 (CGNAT, spazio di Tailscale) che la lista di `is_private` e simili lascia passare.
        if not ip.is_global:
            raise ValueError("l'host punta a un indirizzo non pubblico")


class _SoloHttps(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if urllib.parse.urlsplit(newurl).scheme != "https":
            raise urllib.error.URLError("redirect verso un indirizzo non https")
        _host_pubblico(urllib.parse.urlsplit(newurl).hostname or "")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def scarica(url):
    """Testo visibile normalizzato della pagina, oppure ValueError con il motivo."""
    return normalizza(scarica_grezzo(url))


def scarica_grezzo(url):
    """Testo visibile della pagina con maiuscole e punteggiatura (non normalizzato), oppure ValueError con il motivo."""
    return scarica_con_collegamenti(url)[0]


def scarica_con_collegamenti(url):
    """(testo visibile non normalizzato, collegamenti della pagina) oppure ValueError con il motivo."""
    parti = urllib.parse.urlsplit(url)
    if parti.scheme != "https" or not parti.hostname:
        raise ValueError("fonte non https")
    _host_pubblico(parti.hostname)
    opener = urllib.request.build_opener(_SoloHttps())
    for agente in (USER_AGENT, USER_AGENT_CURL):
        richiesta = urllib.request.Request(url, headers={"User-Agent": agente, "Accept": "text/html,text/plain,*/*;q=0.5"})
        try:
            return _leggi(opener, richiesta)
        except urllib.error.HTTPError as error:
            # Alcuni siti (Adobe) rifiutano ogni User-Agent che non sia quello di curl: una seconda prova con quello, solo su 403
            # (un 429 è un limite di richieste: si rispetta, non si aggira).
            if error.code != 403 or agente == USER_AGENT_CURL:
                raise ValueError(f"HTTP {error.code}") from error
        except (urllib.error.URLError, TimeoutError, OSError) as error:
            raise ValueError(f"rete: {getattr(error, 'reason', error)}") from error
        except http.client.HTTPException as error:  # indirizzo con caratteri non validi, risposta malformata
            raise ValueError(f"rete: {error}") from error
    raise ValueError("pagina non letta")


def _leggi(opener, richiesta):
    with opener.open(richiesta, timeout=TIMEOUT) as risposta:
        tipo = (risposta.headers.get("Content-Type") or "").lower()
        if not any(kind in tipo for kind in ("text/", "html", "xml", "json", "markdown")):
            raise ValueError(f"contenuto non di testo ({tipo or 'senza tipo'})")
        grezzo = risposta.read(MAX_BYTES + 1)
        if len(grezzo) > MAX_BYTES:
            raise ValueError("pagina oltre 4 MB")
        codifica = risposta.headers.get_content_charset() or "utf-8"
    contenuto = grezzo.decode(codifica, errors="replace")
    if "json" in tipo or "markdown" in tipo or "text/plain" in tipo:
        return re.sub(r"\s+", " ", contenuto).strip(), []
    return testo_visibile_grezzo(contenuto), collegamenti(contenuto, richiesta.full_url)


def controlla(righe, scarica_pagina=scarica, pausa=PAUSA, dormi=time.sleep):
    """Per ogni riga di fonti.json: `letta`, `frase-assente` o `non-leggibile`. Una richiesta per pagina.
    Una riga con `state: unverified` («non trovata», #85) non ha frase: è `letta` se ogni pagina di `pages_read` si scarica con
    oltre 400 caratteri di testo, altrimenti `non-leggibile`."""
    pagine = {}
    ultimo = {}
    esiti = []

    def pagina_di(url):
        if url not in pagine:
            host = urllib.parse.urlsplit(url).hostname or ""
            attesa = pausa - (time.monotonic() - ultimo.get(host, -1e9))
            if attesa > 0:
                dormi(attesa)
            try:
                pagine[url] = scarica_pagina(url)
            except ValueError as error:
                pagine[url] = error
            ultimo[host] = time.monotonic()
        return pagine[url]

    for riga in righe:
        url = riga["source"]
        if riga.get("state") == "unverified":
            lette = [pagina_di(u) for u in riga.get("pages_read") or [url]]
            guaste = [p for p in lette if isinstance(p, ValueError) or len(p) < 400]
            esito, motivo = ("non-leggibile", "una pagina letta non si riscarica o è quasi vuota") if guaste else ("letta", "")
        else:
            pagina = pagina_di(url)
            if isinstance(pagina, ValueError):
                esito, motivo = "non-leggibile", str(pagina)
            elif frase_presente(riga["quote"], pagina):
                esito, motivo = "letta", ""
            elif len(pagina) < 400:
                esito, motivo = "non-leggibile", "pagina quasi vuota (costruita con JavaScript?)"
            else:
                esito, motivo = "frase-assente", "pagina letta, frase non trovata"
        esiti.append({"profile": riga["profile"], "feature": riga["feature"], "source": url, "esito": esito, "motivo": motivo,
                      **({"app_id": riga["app_id"]} if "app_id" in riga else {})})
    return esiti


def coerenza(difese, righe):
    """Senza rete: ogni funzione dei profili ha la sua riga di fonte (stessa pagina, stessa data) e viceversa."""
    problemi = []
    attese = {}
    for profilo in difese["shifter"]["profiles"]:
        for funzione in profilo["features"]:
            if "checked" in funzione:
                attese[(profilo["id"], funzione["id"])] = funzione
    viste = {}
    for riga in righe:
        chiave = (riga["profile"], riga["feature"])
        if chiave in viste:
            problemi.append(f"riga doppia: {chiave}")
        viste[chiave] = riga
        funzione = attese.get(chiave)
        if funzione is None:
            problemi.append(f"riga senza funzione datata in funzioni.json: {chiave}")
            continue
        if riga["source"] != funzione["source"] or riga["checked"] != funzione["checked"]:
            problemi.append(f"fonte o data diverse da funzioni.json: {chiave}")
        if not riga.get("quote", "").strip():
            problemi.append(f"frase vuota: {chiave}")
    problemi += [f"funzione datata senza riga in fonti.json: {chiave}" for chiave in attese if chiave not in viste]
    return problemi


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = parser.add_subparsers(dest="comando", required=True)
    c = sub.add_parser("controlla")
    c.add_argument("--solo", action="append", default=[], help="ID profilo (ripetibile)")
    c.add_argument("--fonti", type=Path, default=FONTI)
    c.add_argument("--out", type=Path)
    k = sub.add_parser("coerenza")
    k.add_argument("--fonti", type=Path, default=FONTI)
    args = parser.parse_args(argv)
    righe = json.loads(args.fonti.read_text(encoding="utf-8"))
    if args.comando == "coerenza":
        problemi = coerenza(json.loads(DEFS.read_text(encoding="utf-8")), righe)
        for problema in problemi:
            print(problema)
        print(f"coerenza: {len(righe)} righe, {len(problemi)} problemi")
        return 1 if problemi else 0
    if args.solo:
        righe = [riga for riga in righe if riga["profile"] in args.solo]
    esiti = controlla(righe)
    conti = {}
    for esito in esiti:
        conti[esito["esito"]] = conti.get(esito["esito"], 0) + 1
        if esito["esito"] != "letta":
            print(f"{esito['esito']}: {esito['profile']}/{esito['feature']} {esito['source']} {esito['motivo']}")
    print(json.dumps(conti, sort_keys=True))
    if args.out:
        args.out.write_text(json.dumps(esiti, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return 1 if conti.get("frase-assente") else 0


if __name__ == "__main__":
    sys.exit(main())
