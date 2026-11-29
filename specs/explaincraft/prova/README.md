# Prove del motore di EE (#120)

Script usati per la spec di `specs/explaincraft/`. Niente di questo entra nel launcher: sono prove, che si possono rifare. Il codice di terzi (deepwiki-open, Ollama, i pacchetti Python) è dato: si legge e si esegue solo dentro la cartella della prova, mai nel repo.

| File | A cosa serve |
|---|---|
| `lock_to_requirements.py` | Da `api/poetry.lock` di deepwiki-open a un `requirements.txt` con versioni esatte e tutti gli hash (si installa con `--require-hashes`). Non usa la rete. |
| `ruote_per_piattaforma.py` | Dal lock: ogni pacchetto con codice nativo ha una ruota per Windows x64, macOS arm64, Linux x64, Linux arm64? Non usa la rete. |
| `licenze_pacchetti.py` | Licenza, peso e librerie native (`*.libs`) di ogni pacchetto installato, confrontate con `standards/licences.md`. |
| `avvia_motore.sh` | Avvia (o ferma) Ollama e il motore in una cartella sola, con `HOME` dentro la cartella, `127.0.0.1`, incorporamenti Ollama e `strace` sulle `connect()`. Tre modi: `on` (upstream com'è), `guardia` (dentro `guardia_motore.py`, `PATH` vuoto), `leggera` (`top_k` 6, contesto 8.192, italiano). |
| `genera_e_misura.py` | Manda un repo a `/wiki/tasks` e misura tempi per fase, memoria residente (RSS) e CPU dell'albero dei processi, e la risposta di `/health` durante la generazione. |
| `chiedi_al_motore.py` | Una domanda a `/chat/completions/stream` su un sorgente già estratto (la strada «domanda» di EE). `domande/` ha le due domande della prova 4. |
| `guardia_motore.py` | Prototipo della guardia: Host, Origin, chiave per avvio, percorsi ammessi, `type=local` dentro una cartella, provider e modelli ammessi, sorgente senza link, ambiente ripulito, rete solo loopback (con `loop="asyncio"`). |
| `test_guardia.py` | 21 test della guardia (uno parte dentro uvicorn: serve l'ambiente del motore). `<python del motore> -I test_guardia.py -v` |
| `mutazioni.py` | Toglie un controllo alla volta dalla guardia e verifica che i test falliscano (15 mutazioni). |
| `prova_uvloop.py` | Mostra che il gancio di audit non vede le connessioni fatte con uvloop (da qui `loop="asyncio"`). |
| `upstream_esposto.sh` | Avvia il motore di upstream com'è e mostra cosa vede un sito web o un altro computer: indirizzo, CORS, `Host`, file letti senza chiave. |
| `risultati/` | Esiti veri delle prove di questa macchina: condizioni, comandi, JSON, elenco licenze, connessioni registrate. |

## Come si rifà

Serve una cartella vuota `P` (ad esempio `mktemp -d /var/tmp/explaincraft-proto.XXXXXXXX`).

1. `git clone https://github.com/AsyncFuncAI/deepwiki-open.git $P/src/deepwiki-open && git -C $P/src/deepwiki-open checkout 327da9735eac38b2a035c5e319872a14ce96e1a7`
2. `python3 -I lock_to_requirements.py $P/src/deepwiki-open/api/poetry.lock > $P/requirements.txt`
3. `uv venv --python 3.12 $P/venv && uv pip install --python $P/venv/bin/python --require-hashes -r $P/requirements.txt` (uv 0.13.10, scaricato da `github.com/astral-sh/uv/releases` con il suo sha256).
4. Ollama v0.40.19 da `github.com/ollama/ollama/releases` (`ollama-linux-amd64.tar.zst`, sha256 `8eb99f9dd91c82f4c51a2c891415bfbdf07bd43f627d82514c47dfd613d2070f`) estratto in `$P/ollama`; con `HOME=$P/home OLLAMA_HOST=127.0.0.1:11555 OLLAMA_MODELS=$P/models`: `ollama pull nomic-embed-text` e `ollama pull qwen3:1.7b`.
   **Imposta `HOME` prima di avviare Ollama**: scrive una chiave in `~/.ollama`.
5. `./avvia_motore.sh $P guardia leggera`, poi `genera_e_misura.py` o `chiedi_al_motore.py` (le righe esatte sono in `risultati/comandi.txt`), poi `./avvia_motore.sh $P off`. Il modello `qwen3-2t` della prova si fa con un file `Modelfile.2t` di due righe (`FROM qwen3:1.7b`, `PARAMETER num_thread 2`) e `ollama create qwen3-2t -f Modelfile.2t`: stessi pesi, nessun peso in più.

Alla fine si toglie tutta `$P`. `ps` e `ss -ltn` non devono mostrare processi o porte rimaste (18001, 11555).

## Cosa non provano

- Windows e macOS: tutto è stato misurato su Linux x64 (AX42). Per gli altri sistemi ci sono solo le ruote dal lock e le versioni minime dalle etichette delle ruote.
- La guardia di rete è un gancio di audit di Python: non è un sandbox, e non vede le connessioni di uvloop (per questo uvicorn parte con `loop="asyncio"`).
- La chiave del motore sta in un file e passa a `curl` sulla riga di comando: solo per la prova. In uso vero arriva sullo standard input e non tocca il disco.
- `/proc/<pid>/environ` mostra l'ambiente iniziale del processo, non quello ripulito dalla guardia: la prova della pulizia è il log di avvio della guardia (i nomi tolti) e i test.
- Le misure sono di una macchina condivisa (VM QEMU e altre sessioni in corso): il carico medio vale accanto a ogni numero.
