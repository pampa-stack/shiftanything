#!/usr/bin/env python3
"""Il gancio di audit vede le connessioni fatte con uvloop? (No: per questo la guardia usa loop="asyncio".)

Uso: <python del motore> -I prova_uvloop.py       (serve uvloop, che c'è nell'ambiente del motore)

Il bersaglio è un indirizzo NON loopback di questa stessa macchina (`hostname -I`): la connessione
resta sulla macchina e non esce nessun pacchetto. Stampa, per ogni modo di connettersi, se la
guardia ha bloccato o no. Esito atteso con la guardia attuale: «asyncio: bloccato» e «uvloop: CONNESSO».
"""
import asyncio
import os
import socket
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guardia_motore as g  # noqa: E402

ip = subprocess.check_output(["hostname", "-I"], text=True).split()[0]
srv = socket.socket()
srv.bind((ip, 0))
srv.listen(5)
port = srv.getsockname()[1]
g.install_network_guard()


async def attempt(label: str) -> None:
    try:
        _, w = await asyncio.open_connection(ip, port)
        w.close()
        print(f"{label}: CONNESSO a un indirizzo non loopback (non bloccato)")
    except PermissionError:
        print(f"{label}: bloccato")
    except OSError as e:
        print(f"{label}: altro errore {type(e).__name__}")


asyncio.run(attempt("asyncio standard"))
try:
    import uvloop
except ImportError:
    print("uvloop non installato: niente prova")
else:
    uvloop.run(attempt("uvloop"))
