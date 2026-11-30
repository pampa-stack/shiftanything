"""Programmi e pacchetti che certi test chiedono all'ambiente (#144).

Sono dipendenze dei test, non del prodotto: stanno in `tools/tests/requirements.txt` (Python) e nell'immagine dei controlli PR
(`deploy/controlli-pr/Dockerfile`: `jsonschema` da apt, `cryptography` e Node a versione fissa). Dove mancano, il test salta col motivo
e col comando per rimediare, invece di andare in errore. Dentro l'immagine dei controlli un test (`test_ambiente_prove.py`) fallisce se
mancano: lì uno skip nasconderebbe un'immagine rotta.
"""

import shutil
import unittest

COME_INSTALLARE = "python3 -m venv .venv-test && .venv-test/bin/pip install -r tools/tests/requirements.txt, poi python3 diventa .venv-test/bin/python"


def ha_pacchetto(nome: str) -> bool:
    try:
        __import__(nome)
    except Exception:  # un pacchetto rotto non deve far andare in errore i test: si salta e il motivo lo dice
        return False
    return True


def ha_node() -> bool:
    return shutil.which("node") is not None


richiede_jsonschema = unittest.skipIf(not ha_pacchetto("jsonschema"), f"serve il pacchetto jsonschema ({COME_INSTALLARE})")
richiede_cryptography = unittest.skipIf(not ha_pacchetto("cryptography"), f"serve il pacchetto cryptography ({COME_INSTALLARE})")
richiede_node = unittest.skipIf(not ha_node(), "serve il programma node (nodejs.org)")
