#!/usr/bin/env python3
"""Il motore ha bisogno di rete per contare i token? Sì, al primo conteggio, se il vocabolario non c'è.

Uso: <python del motore> -I tiktoken_offline.py <file del vocabolario già scaricato> [cartella]

Upstream conta i token con `tiktoken.get_encoding("cl100k_base")` (api/rag/pipeline.py:52-70), che al primo uso
scarica il vocabolario da openaipublic.blob.core.windows.net e lo tiene in una cartella temporanea. Se il
download fallisce il motore ripiega su un conteggio approssimato (len/4). Qui, con la guardia di rete accesa:
1. a cache vuota il download è vietato (nessun pacchetto esce);
2. con il file messo in `TIKTOKEN_CACHE_DIR` il vocabolario si carica senza rete.
Il nome del file è lo sha1 dell'indirizzo da cui si scarica: va preso dalla cartella dove `tiktoken` lo ha messo.
"""
import os
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guardia_motore as g  # noqa: E402

source = sys.argv[1]
cache = sys.argv[2] if len(sys.argv) > 2 else tempfile.mkdtemp(prefix="tiktoken-")
os.makedirs(cache, exist_ok=True)
os.environ["TIKTOKEN_CACHE_DIR"] = cache
g.install_network_guard()
import tiktoken  # noqa: E402

try:
    tiktoken.get_encoding("cl100k_base")
    print("1. a cache vuota: caricato (non doveva: o la cache non era vuota o la guardia non ha visto il download)")
except Exception as e:  # noqa: BLE001
    text = str(e)
    print(f"1. a cache vuota: download vietato ({type(e).__name__}: {'vietata dalla guardia' if 'vietata' in text else text[:80]})")
shutil.copy(source, os.path.join(cache, os.path.basename(source)))
enc = tiktoken.get_encoding("cl100k_base")
print(f"2. con il vocabolario in TIKTOKEN_CACHE_DIR: caricato senza rete, 'hello world' = {len(enc.encode('hello world'))} token")
