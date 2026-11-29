# Prove del motore di EE (#120)

Script usati per la spec di `specs/explaincraft/`. Niente di questo entra nel launcher: sono prove, che si possono rifare. Il codice di terzi (deepwiki-open, Ollama, i pacchetti Python) è dato: si legge e si esegue solo dentro la cartella della prova, mai nel repo.

| File | A cosa serve |
|---|---|
| `lock_to_requirements.py` | Da `api/poetry.lock` di deepwiki-open a un `requirements.txt` con versioni esatte e tutti gli hash (si installa con `--require-hashes`). Non usa la rete. |
| `ruote_per_piattaforma.py` | Dal lock: ogni pacchetto con codice nativo ha una ruota per Windows x64, macOS arm64, Linux x64, Linux arm64? Non usa la rete. |
| `licenze_pacchetti.py` | Licenza, peso e librerie native (`*.libs`) di ogni pacchetto installato, confrontate con `standards/licences.md`. |
| `avvia_motore.sh` | Avvia (o ferma) Ollama e il motore in una cartella sola, con `HOME` dentro la cartella, `127.0.0.1`, incorporamenti Ollama e `strace` sulle `connect()`. |
| `genera_e_misura.py` | Manda un repo al motore e misura tempi per fase, memoria residente (RSS) e CPU dell'albero dei processi, e la risposta di `/health` durante la generazione. |
| `guardia_motore.py` | Prototipo della guardia: Host, Origin, chiave per avvio, percorsi ammessi, `type=local` dentro una cartella, provider ammessi, rete solo loopback. |
| `test_guardia.py` | 14 test della guardia. `python3 -I test_guardia.py -v` |
| `risultati/` | Esiti veri delle prove di questa macchina (JSON, elenco licenze, riepilogo delle connessioni). |

## Come si rifà

Serve una cartella vuota `P` (ad esempio `mktemp -d /var/tmp/explaincraft-proto.XXXXXXXX`).

1. `git clone https://github.com/AsyncFuncAI/deepwiki-open.git $P/src/deepwiki-open && git -C $P/src/deepwiki-open checkout 327da9735eac38b2a035c5e319872a14ce96e1a7`
2. `python3 -I lock_to_requirements.py $P/src/deepwiki-open/api/poetry.lock > $P/requirements.txt`
3. `uv venv --python 3.12 $P/venv && uv pip install --python $P/venv/bin/python --require-hashes -r $P/requirements.txt` (uv 0.13.10, scaricato da `github.com/astral-sh/uv/releases` con il suo sha256).
4. Ollama v0.40.19 da `github.com/ollama/ollama/releases` (`ollama-linux-amd64.tar.zst`, sha256 `8eb99f9dd91c82f4c51a2c891415bfbdf07bd43f627d82514c47dfd613d2070f`) estratto in `$P/ollama`; con `HOME=$P/home OLLAMA_HOST=127.0.0.1:11555 OLLAMA_MODELS=$P/models`: `ollama pull nomic-embed-text` e `ollama pull qwen3:1.7b`.
   **Imposta `HOME` prima di avviare Ollama**: scrive una chiave in `~/.ollama`.
5. `./avvia_motore.sh $P on`, poi `genera_e_misura.py` (le righe esatte sono in `risultati/comandi.txt`), poi `./avvia_motore.sh $P off`.

Alla fine si toglie tutta `$P`. `ps` e `ss -ltn` non devono mostrare processi o porte rimaste (18001, 11555).

## Cosa non provano

- Windows e macOS: tutto è stato misurato su Linux x64 (AX42). Per gli altri sistemi ci sono solo le ruote dal lock e le versioni minime dalle etichette delle ruote.
- La guardia di rete è un gancio di audit di Python: non è un sandbox.
- Le misure sono di una macchina condivisa (VM QEMU e altre sessioni in corso): il carico medio vale accanto a ogni numero.
