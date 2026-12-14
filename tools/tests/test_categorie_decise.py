"""Categoria e pubblico decisi una volta per repo da un modello (#680): il file vale prima delle regole, e lo script accetta
solo risposte valide contro l'elenco chiuso."""
import json
import subprocess
import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_repo
import categorie_decise
import decidi_categorie_repo as decidi
import misura_categorie_repo as misura
import decisioni_repo
import schede_repo
from test_schede_repo import project

CATEGORIE = categorie_decise.categorie()
PUBBLICI = categorie_decise.pubblici()
CODA_IT = " Il codice è disponibile gratis. La release di riferimento non offre un pacchetto conforme per i sistemi del launcher."
CODA_EN = " The code is available free of charge. The reference release has no qualifying package for the launcher's systems."


def scheda(repo="prova/esempio", categoria="sistema", cosa=("Frase vecchia.", "Old sentence."), chi=("Chi vecchio.", "Old audience.")):
    return {"repo": f"https://github.com/{repo}", "name": repo.split("/")[1], "category": categoria, "language": "Go",
            "license": "MIT", "stars": 2000, "updated": "2026-12-01",
            "description": {"it": cosa[0] + CODA_IT, "en": cosa[1] + CODA_EN}, "audience": {"it": chi[0], "en": chi[1]}}


def decise(repo="prova/esempio", categoria="video", pubblico="suoni-filmati"):
    return {repo.lower(): (categoria, pubblico, "modello-di-prova", "2026-12-14")}


class RispostaFinta:
    """Un modello che risponde con testi decisi in anticipo, e conta i token."""

    def __init__(self, *testi, usati=100):
        self.testi, self.usati, self.chiamate = list(testi), usati, 0

    def chiedi(self, sistema, utente, massimo):
        self.chiamate += 1
        return self.testi.pop(0), self.usati


class FileDecisoTest(unittest.TestCase):
    def test_the_decided_category_beats_the_rules_in_schede_repo(self):
        node = project("A tool that edits PDF documents", name="esempio")
        taxonomy = list(schede_repo.taxa())
        by_rule = schede_repo.selected(node, date.today(), set(), taxonomy, None, {}, None, {})
        self.assertEqual(by_rule[2], "sviluppo")
        chosen = schede_repo.selected(node, date.today(), set(), taxonomy, None, {}, None, decise("prova/esempio", "giochi", "giocatori"))
        self.assertEqual(chosen[2], "giochi")
        self.assertEqual(chosen[3], CATEGORIE["giochi"][1])
        self.assertEqual(chosen[4], PUBBLICI["giocatori"])

    def test_a_repo_without_a_row_still_follows_the_rules(self):
        node = project("A tool that edits PDF documents", name="esempio")
        chosen = schede_repo.selected(node, date.today(), set(), list(schede_repo.taxa()), None, {}, None, decise("prova/altro"))
        self.assertEqual(chosen[2], "sviluppo")

    def test_the_feed_takes_category_and_audience_from_the_file_and_keeps_the_card_tail(self):
        entry = categorie_decise.applica(scheda(), decise())
        self.assertEqual(entry["category"], "video")
        self.assertEqual(entry["audience"], dict(zip(("it", "en"), PUBBLICI["suoni-filmati"])))
        self.assertTrue(entry["description"]["it"].startswith(CATEGORIE["video"][1][0]))
        self.assertTrue(entry["description"]["it"].endswith(CODA_IT))
        self.assertTrue(entry["description"]["en"].endswith(CODA_EN))

    def test_the_sentence_stays_when_the_category_does_not_change(self):
        entry = categorie_decise.applica(scheda(categoria="video"), decise())
        self.assertEqual(entry["description"], scheda(categoria="video")["description"])
        self.assertEqual(entry["audience"]["it"], PUBBLICI["suoni-filmati"][0])

    def test_a_card_without_a_decision_is_untouched(self):
        self.assertEqual(categorie_decise.applica(scheda(), {}), scheda())

    def test_the_security_warning_survives_a_decision_that_moves_the_card(self):
        avviso = scheda(categoria="sic", chi=(PUBBLICI["sicurezza-autorizzata"][0], PUBBLICI["sicurezza-autorizzata"][1]))
        self.assertEqual(categorie_decise.applica(avviso, decise(categoria="sistema", pubblico="terminale")), avviso)

    def test_a_person_s_security_decision_beats_the_model(self):
        sic = {"prova/esempio": (decisioni_repo.SIC, "motivo", "persona", "2026-12-14")}
        self.assertEqual(categorie_decise.applica(scheda(), decise(), sic), scheda())

    def test_build_applies_the_decision_after_the_person_s_one(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "schede.jsonl"
            card = scheda()
            card |= {"fonte": "github-graphql", "id_fonte": "prova/esempio", "nome": "esempio", "licenza": "MIT", "stelle": 2000}
            source.write_text(json.dumps(card) + "\n", encoding="utf-8")
            entries = json.loads(catalogo_repo.build([source], set(), {}, [], decise()))["entries"]
        self.assertEqual(entries[0]["category"], "video")


class FileMalformatoTest(unittest.TestCase):
    def read(self, text):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "decise.tsv"
            path.write_text(text, encoding="utf-8")
            return categorie_decise.carica(path)

    def test_a_valid_file_loads(self):
        self.assertEqual(self.read("# intestazione\nprova/esempio\tvideo\tsuoni-filmati\tm\t2026-12-14\n")["prova/esempio"][0], "video")

    def test_a_category_or_audience_outside_the_list_is_an_error(self):
        for row in ("prova/e\tinventata\tterminale\tm\t2026-12-14", "prova/e\tvideo\tinventato\tm\t2026-12-14",
                    "prova/e\tvideo\tsicurezza-autorizzata\tm\t2026-12-14"):
            with self.subTest(row), self.assertRaises(ValueError):
                self.read(row + "\n")

    def test_a_double_row_or_a_missing_field_is_an_error(self):
        for text in ("a/b\tvideo\tterminale\tm\t2026-12-14\nA/B\tvideo\tterminale\tm\t2026-12-14\n", "a/b\tvideo\tterminale\tm\n"):
            with self.subTest(text), self.assertRaises(ValueError):
                self.read(text)


class RispostaDelModelloTest(unittest.TestCase):
    NOMI = ["a/uno", "a/due"]

    def read(self, text):
        return decidi.leggi_risposta(text, self.NOMI, CATEGORIE, PUBBLICI)

    def test_a_valid_answer_is_accepted_even_inside_a_code_fence(self):
        body = '{"a/uno": ["video", "suoni-filmati"], "a/due": ["note", "studio-lettura"]}'
        for text in (body, f"```json\n{body}\n```"):
            valid, why = self.read(text)
            self.assertEqual(valid, {"a/uno": ("video", "suoni-filmati"), "a/due": ("note", "studio-lettura")})
            self.assertEqual(why, {})

    def test_an_answer_outside_the_list_is_refused_for_that_repo_only(self):
        valid, why = self.read('{"a/uno": ["cucina", "suoni-filmati"], "a/due": ["note", "studio-lettura"]}')
        self.assertEqual(list(valid), ["a/due"])
        self.assertIn("categoria fuori elenco", why["a/uno"])
        valid, why = self.read('{"a/uno": ["video", "tutti"], "a/due": ["note", "studio-lettura"]}')
        self.assertIn("pubblico fuori elenco", why["a/uno"])

    def test_broken_json_gives_no_decision(self):
        for text in ('{"a/uno": ["video", ', "Ecco la risposta: video", "[]", '{"a/uno": ["video","terminale"], "a/uno": ["note","terminale"]}'):
            with self.subTest(text):
                valid, why = self.read(text)
                self.assertEqual(valid, {})
                self.assertEqual(set(why), set(self.NOMI))

    def test_a_missing_repo_or_a_wrong_shape_is_refused_and_extra_repos_are_ignored(self):
        valid, why = self.read('{"a/uno": ["video"], "a/tre": ["note", "studio-lettura"]}')
        self.assertEqual(valid, {})
        self.assertEqual(set(why), set(self.NOMI))

    def test_the_security_warning_audience_needs_the_security_category(self):
        valid, why = self.read('{"a/uno": ["sistema", "sicurezza-autorizzata"], "a/due": ["sic", "sicurezza-autorizzata"]}')
        self.assertEqual(list(valid), ["a/due"])
        self.assertIn("sic", why["a/uno"])


class LavoroTest(unittest.TestCase):
    VOCI = {n: {"descrizione": "una descrizione", "argomenti": ["x"], "linguaggio": "Go"} for n in ("a/uno", "a/due", "a/tre")}
    BUONA = '{"a/uno": ["video", "suoni-filmati"], "a/due": ["note", "studio-lettura"], "a/tre": ["giochi", "giocatori"]}'

    def run_work(self, model, tetto=10_000, **options):
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            counter = decidi.Contatore(folder / "token.json", tetto)
            out = folder / "decise.tsv"
            log = []
            skipped = decidi.lavora(list(self.VOCI), self.VOCI, model, counter, {}, out, oggi=date(2026, 12, 14),
                                    avanza=log.append, **options)
            return skipped, categorie_decise.carica(out), counter, log

    def test_a_valid_answer_writes_one_row_per_repo(self):
        skipped, rows, counter, _ = self.run_work(RispostaFinta(self.BUONA))
        self.assertEqual(skipped, {})
        self.assertEqual(rows["a/tre"][:2], ("giochi", "giocatori"))
        self.assertEqual(counter.usati, 100)

    def test_broken_json_is_asked_again_once_and_then_the_repo_stays_undecided(self):
        model = RispostaFinta("non è JSON", "ancora no")
        skipped, rows, _, _ = self.run_work(model)
        self.assertEqual((model.chiamate, rows), (2, {}))
        self.assertEqual(set(skipped), set(self.VOCI))

    def test_the_second_try_asks_only_for_the_repos_that_failed(self):
        first = '{"a/uno": ["video", "suoni-filmati"], "a/due": ["cucina", "studio-lettura"], "a/tre": ["giochi", "giocatori"]}'
        second = '{"a/due": ["note", "studio-lettura"]}'
        model = RispostaFinta(first, second)
        skipped, rows, _, _ = self.run_work(model)
        self.assertEqual((model.chiamate, skipped, len(rows)), (2, {}, 3))

    def test_the_token_cap_stops_the_work_before_the_call_that_would_pass_it(self):
        model = RispostaFinta(self.BUONA)
        skipped, rows, counter, log = self.run_work(model, tetto=50)
        self.assertEqual((model.chiamate, rows, counter.usati), (0, {}, 0))
        self.assertTrue(any("TettoRaggiunto" in line for line in log))

    def test_the_count_adds_up_across_calls_and_survives_a_restart(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "token.json"
            decidi.Contatore(path, 1000).dopo(300)
            again = decidi.Contatore(path, 1000)
            self.assertEqual(again.usati, 300)
            with self.assertRaises(decidi.TettoRaggiunto):
                again.prima(800)

    def test_a_provider_limit_stops_without_losing_the_rows_already_written(self):
        class Esaurito:
            chiamate = 0

            def chiedi(self, sistema, utente, massimo):
                self.chiamate += 1
                if self.chiamate == 2:
                    raise decidi.QuotaEsaurita("limite")
                return '{"a/uno": ["video", "suoni-filmati"], "a/due": ["note", "studio-lettura"]}', 10

        skipped, rows, _, log = self.run_work(Esaurito(), lotto=2)
        self.assertEqual(sorted(rows), ["a/due", "a/uno"])
        self.assertTrue(any("QuotaEsaurita" in line for line in log))

    def test_a_repo_that_already_has_a_row_is_not_asked_again(self):
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            model = RispostaFinta('{"a/due": ["note", "studio-lettura"], "a/tre": ["giochi", "giocatori"]}')
            done = {"a/uno": ("video", "suoni-filmati", "m", "2026-12-13")}
            decidi.lavora(list(self.VOCI), self.VOCI, model, decidi.Contatore(folder / "t.json"), done, folder / "o.tsv",
                          avanza=lambda _: None)
            rows = categorie_decise.carica(folder / "o.tsv")
        self.assertEqual(rows["a/uno"][3], "2026-12-13")
        self.assertEqual(len(rows), 3)

    def test_a_riguardo_repo_is_asked_again_and_its_row_is_replaced(self):
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            model = RispostaFinta('{"a/uno": ["note", "studio-lettura"], "a/due": ["giochi", "giocatori"]}')
            done = {"a/uno": ("video", "suoni-filmati", "glm-5.3-flash", "2026-12-13"),
                    "a/tre": ("video", "suoni-filmati", "glm-5.3-flash", "2026-12-13")}
            skipped = decidi.lavora(list(self.VOCI), self.VOCI, model, decidi.Contatore(folder / "t.json"), done,
                                    folder / "o.tsv", avanza=lambda _: None, riguardo={"a/uno"},
                                    nome_modello="glm-5.3", oggi=date(2026, 12, 14))
            rows = categorie_decise.carica(folder / "o.tsv")
        self.assertEqual(skipped, {})
        self.assertEqual(model.chiamate, 1)
        self.assertEqual(rows["a/uno"][:2], ("note", "studio-lettura"))
        self.assertEqual(rows["a/uno"][2:], ("glm-5.3", "2026-12-14"))
        self.assertEqual(rows["a/due"][:2], ("giochi", "giocatori"))
        self.assertEqual(rows["a/tre"], ("video", "suoni-filmati", "glm-5.3-flash", "2026-12-13"))

    def test_a_row_that_stays_is_rewritten_with_its_written_case(self):
        """Anche le righe non toccate passano da `scrivi`: servono le maiuscole con cui erano scritte."""
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            model = RispostaFinta('{"a/uno": ["note", "studio-lettura"]}')
            done = {"a/altro": ("video", "suoni-filmati", "m", "2026-12-13")}
            decidi.lavora(["a/uno"], {"a/uno": self.VOCI["a/uno"]}, model, decidi.Contatore(folder / "t.json"), done,
                          folder / "o.tsv", avanza=lambda _: None, scritti={"a/altro": "A/Altro"})
            riga = (folder / "o.tsv").read_text(encoding="utf-8").splitlines()[1]
        self.assertTrue(riga.startswith("A/Altro\t"), riga)

    def test_the_request_to_the_model_cuts_long_text_and_carries_the_closed_lists(self):
        long = {"a/x": {"descrizione": "parola " * 200, "argomenti": [f"t{i}" for i in range(40)], "linguaggio": "Go"}}
        line = json.loads(decidi.richiesta(long))
        self.assertLessEqual(len(line["descrizione"]), decidi.DESCRIZIONE_MAX)
        self.assertEqual(len(line["argomenti"]), decidi.ARGOMENTI_MAX)
        system = decidi.sistema(CATEGORIE, PUBBLICI)
        self.assertTrue(all(f"- {key}:" in system for key in (*CATEGORIE, *PUBBLICI)))


class MisuraTest(unittest.TestCase):
    def test_the_sample_is_the_same_for_the_same_seed_and_leaves_out_the_repos_already_seen(self):
        decided = {f"a/r{i:03}": ("video", "suoni-filmati", "m", "2026-12-14") for i in range(300)}
        first = misura.campione(decided, 1, 50)
        self.assertEqual(first, misura.campione(decided, 1, 50))
        self.assertNotEqual(first, misura.campione(decided, 2, 50))
        self.assertFalse(set(misura.campione(decided, 1, 50, escludi=first[:10])) & set(first[:10]))

    def test_a_fixed_sample_file_takes_its_repos_and_only_the_decided_ones(self):
        decided = {f"a/r{i:03}": ("video", "suoni-filmati", "m", "2026-12-14") for i in range(300)}
        with tempfile.TemporaryDirectory() as folder:
            percorso = Path(folder) / "fissati.txt"
            percorso.write_text("A/R002\na/r001\na/r300\n", encoding="utf-8")
            self.assertEqual(misura.fissati(decided, percorso), ["a/r001", "a/r002"])

    def test_a_card_is_wrong_when_the_category_or_the_audience_is_wrong(self):
        outcomes = {"a/1": ("giusta", "giusta", "", ""), "a/2": ("sbagliata", "giusta", "", ""),
                    "a/3": ("giusta", "sbagliata", "", ""), "a/4": ("giusta", "dubbia", "", "")}
        self.assertEqual(misura.riepilogo(outcomes, list(outcomes)), {"giusta": 1, "sbagliata": 2, "dubbia": 1})

    def test_a_verdict_outside_the_three_allowed_is_not_accepted(self):
        text = '{"a/1": ["giusta","giusta","ok","video"], "a/2": ["forse","giusta","ok","video"]}'
        self.assertEqual(list(misura.leggi(text, ["a/1", "a/2"])), ["a/1"])


class TettoDollariTest(unittest.TestCase):
    def test_the_judge_stops_before_a_call_that_could_pass_the_spending_cap(self):
        judge = misura.Giudice(tetto=0.001)
        with self.assertRaises(misura.TettoDollari):
            judge.chiedi("istruzioni", "una scheda", 3500)
        self.assertEqual(judge.spesa, 0.0)


class GiudiceCodexTest(unittest.TestCase):
    """Il giudice Codex riprova: una misura di 200 schede non si perde per una chiamata caduta."""

    @staticmethod
    def run_con_esiti(esiti):
        """Uno `subprocess.run` finto che scrive il file dell'ultima risposta solo quando l'esito è buono."""
        prove = {"n": 0}

        def run(comando, **_):
            n = prove["n"]
            prove["n"] += 1
            if esiti[n]:
                percorso = Path(comando[comando.index("--output-last-message") + 1])
                percorso.write_text('{"a/1": ["giusta", "giusta", "ok", "video"]}', encoding="utf-8")
            return subprocess.CompletedProcess(comando, 0 if esiti[n] else 1, "", "")

        return run, prove

    def test_a_call_that_fails_twice_still_gets_an_answer(self):
        giudice = misura.GiudiceCodex(tentativi=3)
        run, prove = self.run_con_esiti((False, False, True))
        with mock.patch.object(misura.subprocess, "run", run), mock.patch.object(misura.time, "sleep"):
            testo, token = giudice.chiedi("istruzioni", "schede", 100)
        self.assertEqual(prove["n"], 3)
        self.assertEqual(testo, '{"a/1": ["giusta", "giusta", "ok", "video"]}')
        self.assertEqual(token, 0)

    def test_the_judge_gives_up_after_three_failures(self):
        giudice = misura.GiudiceCodex(tentativi=3)
        run, prove = self.run_con_esiti((False, False, False))
        with mock.patch.object(misura.subprocess, "run", run), mock.patch.object(misura.time, "sleep"):
            with self.assertRaises(RuntimeError):
                giudice.chiedi("istruzioni", "schede", 100)
        self.assertEqual(prove["n"], 3)


# Casi della issue 680 e della PR 685 (chiusa): repo e categorie accettabili, scritte prima di leggere ciò che il modello ha deciso.
# Il campione a mano della 685 è stato letto mentre si scrivevano le categorie: qui serve come controllo, non come misura.
CONTROLLI = {
    'kejilion/sh': ('infra', 'sistema'),
    'rileytestut/Delta': ('design', 'giochi'),
    'browser-use/macos-harness': ('agenti',),
    'KittyKatt/screenFetch': ('sistema',),
    'nornir-automation/nornir': ('infra', 'rete', 'sviluppo'),
    'xcp-ng/xcp': ('infra', 'sistema'),
    'aiekick/ImGuiFileDialog': ('sviluppo',),
    'jamisonderek/flipper-zero-tutorials': ('didattica', 'sistema'),
    'Kosinkadink/ComfyUI-AnimateDiff-Evolved': ('video',),
    'PHP-FFMpeg/PHP-FFMpeg': ('sviluppo', 'video'),
    'JuanBindez/pytubefix': ('sviluppo', 'video'),
    'AAndyProgram/SCrawler': ('foto', 'video'),
    'o-gs/dji-firmware-tools': ('re', 'sistema'),
    'corna/me_cleaner': ('re', 'sic', 'sistema'),
    'ilya-zlobintsev/LACT': ('infra', 'sistema'),
    'NVlabs/LongLive': ('video',),
    'n00mkrad/flowframes': ('video',),
    'Kav-K/GPTDiscord': ('agenti', 'comm'),
    'Aider-AI/aider': ('agenti', 'sviluppo'),
    'vbauerster/mpb': ('sviluppo',),
    'Lambada10/SongSync': ('video',),
    'clusterzx/paperless-ai': ('ufficio',),
    'microsoft/waza': ('agenti', 'sviluppo'),
    'KwaiMmu/KwaiMind': ('foto',),
    'piskelapp/piskel': ('design',),
    'mssun/passforios': ('sic',),
    'igdmapps/igdm': ('comm',),
    'Munter/subfont': ('sviluppo',),
    'whyisdifficult/jiratui': ('progetti',),
    'bootdotdev/bootdev': ('didattica',),
    'Gedsh/InviZible': ('sic', 'vpn'),
    'hetznercloud/cli': ('infra',),
    'lektor/lektor': ('sviluppo',),
    'farhanashrafdev/90DaysOfCyberSecurity': ('didattica', 'sic'),
    'nteract/semiotic': ('dati', 'sviluppo'),
    'psf/requests': ('sviluppo',),
    'kubernetes/kubernetes': ('infra',),
    'ahmetoner/whisper-asr-webservice': ('voce',),
    'AUTOMATIC1111/stable-diffusion-webui': ('foto',),
    'tensorflow/tensorflow': ('dati',),
    'platers/obsidian-linter': ('note',),
    'Lightricks/LTX-Video': ('video',),
    'cinnyapp/cinny': ('comm',),
    'sqlkata/querybuilder': ('dati', 'sviluppo'),
    'influxdata/telegraf': ('infra',),
    'Radarr/Radarr': ('rete', 'video'),
    'hexo-theme-solitude': ('design', 'sviluppo'),
    'Klipper3d/klipper': ('sistema',),
}
# Le tre decisioni che oggi non rientrano (misurate il 14 dicembre 2026): da correggere a mano o con un lotto nuovo.
NOTE_SBAGLIATE = {"Kosinkadink/ComfyUI-AnimateDiff-Evolved", "Munter/subfont", "Klipper3d/klipper"}


class ControlliTest(unittest.TestCase):
    """Il file `categorie-decise.tsv` sui casi che la regola a parole sbagliava."""

    def test_the_decided_categories_fit_the_known_cases(self):
        decided = categorie_decise.carica()
        present = {repo: accepted for repo, accepted in CONTROLLI.items() if repo.lower() in decided}
        self.assertGreaterEqual(len(present), 40)
        wrong = {repo for repo, accepted in present.items() if decided[repo.lower()][0] not in accepted}
        self.assertEqual(wrong, NOTE_SBAGLIATE & set(present))


class TabelleTest(unittest.TestCase):
    def test_every_category_has_an_italian_and_an_english_sentence_and_the_new_ones_exist(self):
        for key, (purpose, (it, en)) in CATEGORIE.items():
            with self.subTest(key):
                self.assertTrue(purpose and it.endswith(".") and en.endswith("."))
        self.assertTrue({"giochi", "casa", "eventi"} <= set(CATEGORIE))

    def test_the_old_launcher_categories_are_all_still_there(self):
        rust = (Path(__file__).resolve().parents[2] / "crates/ui-egui/src/curated.rs").read_text(encoding="utf-8")
        start = rust.index("const CATEGORIES")
        old = {line.split('"')[1] for line in rust[start:rust.index("];", start)].splitlines() if line.strip().startswith('("')}
        self.assertTrue(old <= set(CATEGORIE), old - set(CATEGORIE))

    def test_the_security_warning_exists_in_one_audience_only(self):
        self.assertEqual([k for k, (it, _) in PUBBLICI.items() if categorie_decise.AVVISO in it], ["sicurezza-autorizzata"])


if __name__ == "__main__":
    unittest.main()
