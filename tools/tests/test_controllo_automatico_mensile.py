"""Il giro mensile del controllo automatico (#208): l'ordine dei passi e gli stop, senza rete né cargo."""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import controllo_automatico_mensile as mensile

CONTI_PRIMA = {"macos/arm64": {"prima": 10, "dopo": 195}, "linux/x64": {"prima": 10, "dopo": 361}, "windows/x64": {"prima": 10, "dopo": 243}}
CONTI_DOPO = {"macos/arm64": {"prima": 10, "dopo": 190}, "linux/x64": {"prima": 10, "dopo": 364}, "windows/x64": {"prima": 10, "dopo": 243}}


def radice_finta(cartella):
    radice = Path(cartella)
    (radice / mensile.STANDARD).mkdir(parents=True)
    (radice / mensile.STANDARD / "lettura-mac.json").write_text('{"a": 1}', encoding="utf-8")
    return radice


def esecutore(chiamate, rompi=None):
    conti = iter([CONTI_PRIMA, CONTI_DOPO])

    def run(comando, **_):
        parole = [Path(c).name if "/" in str(c) else str(c) for c in comando]
        chiamate.append(parole)
        if rompi and rompi in parole:
            return SimpleNamespace(returncode=1, stdout="", stderr=f"{rompi} è fallito")
        return SimpleNamespace(returncode=0, stdout=json.dumps(next(conti)) if "counts" in parole else "", stderr="")
    return run


def passi(chiamate):
    nomi = []
    for c in chiamate:
        if c[1] == "-m":
            nomi.append("test")
        else:
            nomi.append(c[2] if c[1] == "controllo_automatico.py" else c[1])
    return nomi


class TestMensile(unittest.TestCase):
    def test_l_ordine_dei_passi_su_un_mac_con_cargo(self):
        chiamate = []
        with tempfile.TemporaryDirectory() as r, tempfile.TemporaryDirectory() as c:
            prima, dopo, note = mensile.giro(Path(c), radice_finta(r), esecutore(chiamate), e_mac=True, ha_cargo=True)
        self.assertEqual(passi(chiamate), ["counts", "picks", "mac-list", "lettura_statica_mac.py", "build", "lettura_archivio_linux.py",
                                           "linux-merge", "windows-da-esiti", "check", "test", "counts"])
        self.assertEqual((prima, dopo, note), (CONTI_PRIMA, CONTI_DOPO, []))

    def test_senza_mac_le_letture_non_si_rinnovano_e_lo_dice(self):
        chiamate = []
        with tempfile.TemporaryDirectory() as r, tempfile.TemporaryDirectory() as c:
            _, _, note = mensile.giro(Path(c), radice_finta(r), esecutore(chiamate), e_mac=False, ha_cargo=True)
            self.assertEqual((Path(c) / "esiti-mac.json").read_text(encoding="utf-8"), '{"a": 1}')  # le letture di prima restano
        self.assertNotIn("mac-list", passi(chiamate))
        self.assertTrue(any("Letture Mac non rinnovate" in n for n in note))

    def test_senza_cargo_si_ferma_prima_di_toccare_il_dato_salvo_con_picks(self):
        chiamate = []
        with tempfile.TemporaryDirectory() as r, tempfile.TemporaryDirectory() as c:
            with self.assertRaises(mensile.Fermo) as errore:
                mensile.giro(Path(c), radice_finta(r), esecutore(chiamate), e_mac=False, ha_cargo=False)
            self.assertIn("manca cargo", str(errore.exception))
            self.assertNotIn("build", passi(chiamate))
            chiamate.clear()
            mensile.giro(Path(c), Path(r), esecutore(chiamate), picks=Path(c) / "picks.json", e_mac=False, ha_cargo=False)
            self.assertNotIn("picks", passi(chiamate))
            self.assertIn("build", passi(chiamate))

    def test_un_passo_che_fallisce_ferma_tutto_senza_il_resto(self):
        for rotto, ultimo_atteso in (("build", "build"), ("check", "check"), ("windows-da-esiti", "windows-da-esiti")):
            chiamate = []
            with tempfile.TemporaryDirectory() as r, tempfile.TemporaryDirectory() as c:
                with self.assertRaises(mensile.Fermo) as errore:
                    mensile.giro(Path(c), radice_finta(r), esecutore(chiamate, rompi=rotto), e_mac=False, ha_cargo=True)
            self.assertEqual(passi(chiamate)[-1], ultimo_atteso)
            self.assertIn("è fallito", str(errore.exception))

    def test_riprende_le_notifiche_dal_traguardo_non_consegnato(self):
        prima = {"traguardi": {"installa": [1000], "repo": []}}
        dopo = {"installa": 2020, "repo": 5050, "traguardi": {"installa": [1000, 2000], "repo": [5000]}}
        link = "https://example.test/giro"
        with tempfile.TemporaryDirectory() as folder:
            pending = Path(folder) / "pending.json"
            mensile.registra_traguardi(prima, dopo, pending)
            with patch.object(mensile, "esegui", side_effect=[None, mensile.Fermo("non disponibile")]), \
                    patch.object(mensile.subprocess, "run", return_value=SimpleNamespace(returncode=1)):
                with self.assertRaises(mensile.Fermo):
                    mensile.avvisa_traguardi(pending, link)
            with patch.object(mensile, "esegui") as send:
                mensile.avvisa_traguardi(pending, link)
                mensile.avvisa_traguardi(pending, link)
            send.assert_called_once()
            self.assertIn("Sh*ftAnything: traguardo 5000 repo", send.call_args.args[0])
            self.assertIn(link, send.call_args.args[0][-1])

    def test_il_testo_della_pr_ha_i_conteggi_prima_e_dopo(self):
        testo = mensile.testo_pr("2026-12-09", CONTI_PRIMA, CONTI_DOPO, ["Letture Mac non rinnovate (serve un Mac): x"])
        self.assertIn("| macos/arm64 | 195 | 190 |", testo)
        self.assertIn("| linux/x64 | 361 | 364 |", testo)
        self.assertIn("Letture Mac non rinnovate", testo)
        self.assertIn("Nessun merge automatico", testo)


if __name__ == "__main__":
    unittest.main()
