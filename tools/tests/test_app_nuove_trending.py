"""Lo script delle app nuove (#208) e la PR automatica: nessuna rete, pagine finte."""
import json
import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import app_nuove_trending as nuove

SHA = "c" * 64
OGGI = date(2026, 12, 9)


def riga_trending(repo, stelle, descrizione):
    return (f'<article class="Box-row"><h2 class="h3 lh-condensed"><a href="/{repo}">x</a></h2>'
            f'<p class="col-9 color-fg-muted my-1 pr-4">{descrizione}</p>'
            f'<a href="/{repo}/stargazers" class="Link"><svg aria-label="star"></svg>\n  {stelle}</a></article>')


def pagina_repo(stelle, licenza="MIT", archiviato=False, descrizione="Un programma"):
    return (f'<meta name="description" content="{descrizione} Contribute to o/r development by creating an account on GitHub.">'
            f'"stargazerCount":{stelle} "spdxId":"{licenza}" "isArchived":{"true" if archiviato else "false"}')


def pagina_file(repo, tag, *file):
    html = ""
    for nome, digest, misura in file:
        html += (f'<a href="/{repo}/releases/download/{tag}/{nome}" class="x"><span>{nome}</span></a>'
                 f'<span class="Truncate-text">{"sha256:" + digest if digest else ""}</span><span> {misura} MB </span>')
    return html


class Rete:
    """Pagine finte per `scarica_pagina`: {url: testo o (testo, url finale)}; conta le richieste."""

    def __init__(self, pagine):
        self.pagine, self.richieste = pagine, []

    def __call__(self, url):
        self.richieste.append(url)
        if url not in self.pagine:
            raise OSError("404")
        valore = self.pagine[url]
        return valore if isinstance(valore, tuple) else (valore, url)


def mondo(repo, stelle, *, release=True, licenza="MIT", file=None):
    base = f"https://github.com/{repo}"
    pagine = {base: pagina_repo(stelle, licenza)}
    if release:
        tag = "v1.0"
        pagine[f"{base}/releases/latest"] = ('<relative-time datetime="2026-11-20T10:00:00Z"></relative-time>', f"{base}/releases/tag/{tag}")
        pagine[f"{base}/releases/expanded_assets/{tag}"] = pagina_file(repo, tag, *(file or [(f"{repo.split('/')[1]}-1.0-windows-x64-setup.exe", SHA, "40.5")]))
    else:
        pagine[f"{base}/releases/latest"] = ("", f"{base}/releases")
    return pagine


class TestAppNuove(unittest.TestCase):
    def test_trending_liste_e_pagine_si_leggono(self):
        self.assertEqual(nuove.da_trending(riga_trending("o/app", "12,345", "Un <b>editor</b>")), [("o/app", 12345)])
        testo = "[a](https://github.com/o/uno) https://github.com/O/Uno.git [b](https://github.com/topics/ai) https://github.com/p/due."
        self.assertEqual(nuove.da_lista(testo), ["o/uno", "p/due"])
        self.assertEqual(nuove.pagina_repo(pagina_repo(1500, "GPL-3.0", True, "Foto")), {"stars": 1500, "archived": True, "license": "GPL-3.0"})
        release = nuove.release_da_pagine("o/app", '<relative-time datetime="2026-11-20T10:00:00Z">', "https://github.com/o/app/releases/tag/v1.0",
                                          pagina_file("o/app", "v1.0", ("app%201.dmg", SHA, "1.5"), ("note.txt", None, "300 KB")))
        self.assertEqual((release["tag_name"], release["published_at"], [a["name"] for a in release["assets"]]), ("v1.0", "2026-11-20T10:00:00Z", ["app 1.dmg", "note.txt"]))
        self.assertEqual(release["assets"][0]["digest"], f"sha256:{SHA}")
        self.assertEqual(release["assets"][0]["size"], int(1.5 * 1024**2))
        self.assertIsNone(release["assets"][1]["digest"])
        self.assertEqual(nuove.release_da_pagine("o/app", "", "https://github.com/o/app/releases", ""), {"missing": True})

    def test_il_giro_propone_chi_passa_lo_standard_e_scarta_gli_altri_col_motivo(self):
        pagine = {"https://github.com/trending?since=daily": riga_trending("o/passa", "5,000", "Va")
                  + riga_trending("o/piccola", "300", "Poche") + riga_trending("o/gia", "9,000", "C'è già")
                  + riga_trending("o/senzalicenza", "8,000", "x") + riga_trending("o/senzarelease", "8,000", "y")
                  + riga_trending("o/senzahash", "8,000", "z")}
        pagine.update(mondo("o/passa", 5000))
        pagine.update(mondo("o/piccola", 300))
        pagine.update(mondo("o/senzalicenza", 8000, licenza="NOASSERTION"))
        pagine.update(mondo("o/senzarelease", 8000, release=False))
        pagine.update(mondo("o/senzahash", 8000, file=[("senzahash-1.0-windows-x64-setup.exe", None, "10")]))
        catalogo = [{"id": "gia", "name": "Gia", "repo": "https://github.com/O/Gia", "releases": "https://github.com/o/gia/releases"}]
        with tempfile.TemporaryDirectory() as cartella:
            rete = Rete(pagine)
            proposte, rapporto = nuove.esegui(catalogo, Path(cartella), 80, OGGI, rete, trending=("https://github.com/trending?since=daily",), liste=())
            self.assertEqual([p["id"] for p in proposte], ["passa"])
            scheda = proposte[0]
            self.assertEqual(scheda["proposta"]["sistemi"]["windows/x64"]["sha256"], SHA)
            self.assertEqual((scheda["license"], scheda["stars"], scheda["fonte"]), ("MIT", 5000, "trending"))
            self.assertIn("description.it", scheda["da_completare"])
            self.assertIn("description.en", scheda["da_completare"])
            self.assertNotIn("description", scheda)
            self.assertNotIn("Un programma", json.dumps({"giorno": OGGI.isoformat(), "schede": proposte}))
            self.assertNotIn("Va", json.dumps({"giorno": OGGI.isoformat(), "schede": proposte}))
            self.assertEqual(rapporto["gia_in_catalogo"], 1)
            motivi = " ".join(rapporto["scartati_perche"])
            for atteso in ("stelle non oltre 1000", "nessuna licenza", "nessuna release", "nessun hash pubblicato"):
                self.assertIn(atteso, motivi)
            self.assertNotIn("https://github.com/o/gia", " ".join(rete.richieste))  # chi è già in catalogo non costa richieste
            # Un secondo giro ricorda: niente richieste per i repository già valutati, e chi è stato proposto non si ripropone.
            prima = len(rete.richieste)
            proposte2, rapporto2 = nuove.esegui(catalogo, Path(cartella), 80, OGGI, rete, trending=("https://github.com/trending?since=daily",), liste=())
            self.assertEqual((proposte2, rapporto2["gia_valutati"]), ([], 5))
            self.assertEqual(len(rete.richieste) - prima, 1)  # solo la pagina Trending
            # Dopo due settimane gli scartati si rileggono, il proposto no.
            _, rapporto3 = nuove.esegui(catalogo, Path(cartella), 80, date(2026, 12, 24), rete, trending=("https://github.com/trending?since=daily",), liste=())
            self.assertEqual(rapporto3["valutati_oggi"], 4)

    def test_il_tetto_e_gli_errori(self):
        pagine = {"https://github.com/trending?since=daily": "".join(riga_trending(f"o/app{i}", "5,000", "x") for i in range(5))}
        for i in range(5):
            pagine.update(mondo(f"o/app{i}", 5000))
        del pagine["https://github.com/o/app3"]  # una pagina che non risponde
        with tempfile.TemporaryDirectory() as cartella:
            proposte, rapporto = nuove.esegui([], Path(cartella), 4, OGGI, Rete(pagine), trending=("https://github.com/trending?since=daily",), liste=())
            self.assertEqual(rapporto["valutati_oggi"], 4)
            self.assertEqual(rapporto["ancora_da_valutare"], 1)
            self.assertEqual(len(proposte), 3)
            self.assertEqual([e for e in rapporto["errori"] if "app3" in e], ["o/app3: OSError"])
            stato = json.loads((Path(cartella) / "stato.json").read_text(encoding="utf-8"))
            self.assertNotIn("o/app3", stato)  # un errore non si ricorda: si ritenta domani
        self.assertIn("**Proposte: 3.**", nuove.testo_rapporto(proposte, rapporto))

    def test_gli_id_non_collidono_col_catalogo(self):
        pagine = {"https://github.com/trending?since=daily": riga_trending("nuovo/app", "5,000", "x")}
        pagine.update(mondo("nuovo/app", 5000))
        with tempfile.TemporaryDirectory() as cartella:
            proposte, _ = nuove.esegui([{"id": "app", "name": "App", "repo": "https://github.com/altro/app"}], Path(cartella), 5, OGGI, Rete(pagine),
                                       trending=("https://github.com/trending?since=daily",), liste=())
            self.assertEqual(proposte[0]["id"], "app-2")

    def test_topic_riusa_api_e_licenze_in_cache_ed_esclude_repository_gia_noti(self):
        def riga(repo, stelle=2000, licenza="MIT"):
            return {"full_name": repo, "stargazers_count": stelle, "license": {"spdx_id": licenza},
                    "description": "testo della fonte da non copiare"}

        def api(endpoint):
            richieste.append(endpoint)
            self.assertIn("sort=stars&order=desc", endpoint)
            righe = [riga("Origine/Server"), riga("Origine/Stabile"), riga("Origine/Anteprima"),
                     riga("Origine/Gia"), riga("Origine/Scartata"), riga("Origine/Chiusa", licenza="NOASSERTION")]
            if "topic%3Aprivacy" in endpoint:
                righe = [riga("origine/server")]
            return {"total_count": len(righe), "items": righe}

        def release(repo):
            richieste.append(repo)
            if repo.endswith("/Stabile"):
                return None
            return {"tag_name": "v1.0", "draft": False, "prerelease": repo.endswith("/Anteprima"),
                    "published_at": OGGI.isoformat(), "assets": []}

        def pagina(url):
            richieste.append(url)
            self.assertTrue(url.endswith("/Origine/Server/HEAD/LICENSE"))
            return "MIT License\nPermission is hereby granted, free of charge", url

        cards = [{"id": "gia", "repo": "https://github.com/origine/gia/releases"}]
        richieste = []
        with tempfile.TemporaryDirectory() as cartella:
            for primo in (True, False):
                proposte, rapporto = nuove.esegui_topic(
                    cards, Path(cartella), OGGI, {"origine/scartata"}, api, release, pagina,
                    topics=("self-hosted", "privacy"))
                self.assertEqual([p["id"] for p in proposte], ["server"])
                self.assertEqual(proposte[0]["proposta"]["sistemi"], {})
                self.assertTrue(proposte[0]["license_url"].endswith("/HEAD/LICENSE"))
                self.assertEqual(rapporto["gia_in_catalogo"], 1)
                self.assertEqual(rapporto["gia_valutati"], 1)
                self.assertNotIn("testo della fonte", json.dumps(proposte))
                self.assertEqual(rapporto["richieste_release"], 3 if primo else 0)
                self.assertEqual(len(richieste), 6 if primo else 0)
                richieste.clear()

    def test_la_ricerca_topic_continua_oltre_la_prima_pagina(self):
        richieste = []

        def api(endpoint):
            richieste.append(endpoint)
            first_page = endpoint.endswith("page=1")
            items = [{"full_name": f"org/app-{i}", "stargazers_count": 3000 - i}
                     for i in (range(100) if first_page else range(100, 102))]
            return {"total_count": 102, "items": items}

        with tempfile.TemporaryDirectory() as cartella:
            result = nuove.cerca_topic("education", Path(cartella), api)
        self.assertEqual([row["repo"] for row in result[99:]], ["org/app-99", "org/app-100", "org/app-101"])
        self.assertTrue(richieste[-1].endswith("page=2"))


if __name__ == "__main__":
    unittest.main()
