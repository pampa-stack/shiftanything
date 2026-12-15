"""`tools/ai_install_dati.py`: il generatore scarta i percorsi che `valid_skill_path`
rifiuta prima di scrivere, così un percorso cattivo non rompe `install_catalog()` (#696)."""
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import ai_install_dati as dati

ROOT = Path(__file__).resolve().parent.parent.parent


class PercorsoValido(unittest.TestCase):
    def test_come_valid_skill_path_in_rust(self):
        for buono in ["", "skills/a", ".claude/skills/impeccable"]:
            self.assertTrue(dati.percorso_skill_valido(buono), buono)
        for cattivo in ["/assoluto", "a/../b", "../b", "a/./b", "a\\b", "a//b", "a/", ".", "..", "a/b ", "a b/c", "x" * 513, 42, None]:
            self.assertFalse(dati.percorso_skill_valido(cattivo), repr(cattivo))


class Costruisci(unittest.TestCase):
    def test_un_percorso_cattivo_viene_scartato_e_non_rompe_il_catalogo(self):
        corrente = json.loads((ROOT / "crates/core/ai-install.json").read_text())
        cache = {}
        for e in corrente["entries"]:
            if "source" not in e:
                continue
            voce = dict(e["source"])
            if "skills" in e:
                voce["skills"] = list(e["skills"])
            cache[e["id"]] = voce
        for u in corrente["unavailable"]:
            cache[u["id"]] = {"motivo": "tag_assente"}
        # Una voce con un percorso cattivo tra quelli buoni (con radice ""), e una con solo cattivi.
        con_radice = [e["id"] for e in corrente["entries"] if "" in e.get("skills", [])]
        altri = [e["id"] for e in corrente["entries"] if "skills" in e and "" not in e.get("skills", [])]
        ids_skill = [con_radice[0], altri[0]]
        cache[ids_skill[0]]["skills"] = ["cartella con spazio", *(s for s in cache[ids_skill[0]]["skills"] if s != "cartella con spazio")]
        cache[ids_skill[1]]["skills"] = ["../fuori", "assoluto/"]
        tmp = Path(self._tmp()) / "sorgenti.json"
        tmp.write_text(json.dumps(cache))
        registro = Path(self._tmp()) / "registro.json"
        registro.write_text("{}")
        out = Path(self._tmp()) / "ai-install.json"
        vecchio = dati.OUT
        dati.OUT = out
        try:
            dati.costruisci(str(tmp), str(registro))
        finally:
            dati.OUT = vecchio
        prodotto = json.loads(out.read_text())
        for e in prodotto["entries"]:
            for s in e.get("skills", []):
                self.assertTrue(dati.percorso_skill_valido(s), "%s: %r" % (e["id"], s))
                self.assertNotIn("cartella con spazio", s)
        prima = next(e for e in prodotto["entries"] if e["id"] == ids_skill[0])
        self.assertIn("", prima["skills"])
        seconda = next((u for u in prodotto["unavailable"] if u["id"] == ids_skill[1]), None)
        self.assertIsNotNone(seconda, "la voce con soli percorsi cattivi esce da Installa")
        self.assertEqual(seconda["reason"], "skill_non_valide")
        # Il file prodotto passa il controllo che rompeva prima del filtro.
        dati.OUT = out
        try:
            dati.check()
        finally:
            dati.OUT = vecchio

    def _tmp(self):
        import tempfile

        if not hasattr(self, "_dir"):
            self._dir = tempfile.mkdtemp(prefix="ai-dati-")
        return self._dir


if __name__ == "__main__":
    unittest.main()
