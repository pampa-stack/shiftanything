# Censimento Windows x64 (lotto W4)

Nessun ciclo in questo lotto (decisione di Pampa: stop alle prove app per app nelle VM Windows). Resta lo **script di censimento** delle schede mai verificate su Windows x64 che hanno un pacchetto Windows x64 ufficiale: [`tools/censimento_windows.py`](../../../tools/censimento_windows.py), con i suoi test (`tools/tests/test_censimento_windows.py`).

Come si usa e come decide (dettagli nella docstring dello script):

    python3 tools/censimento_windows.py --cache DIR --out DIR [--offline]

- Parte dalle schede (`crates/core/curated.json`), dalle piattaforme verificate (`verified-platforms.json`, windows x64) e da [gia-provate.tsv](gia-provate.tsv) (schede provate e non verificate, col motivo e il referto).
- Per ogni scheda non verificata con un repository GitHub legge la **pagina HTML delle release** e, per le ultime tre release stabili, la lista dei file (`/releases/expanded_assets/<tag>`): nessuna chiamata all'API GitHub, ogni pagina una volta sola, tenuta nella cache indicata; con `--offline` non scarica nulla. Si ferma su un 429.
- Non apre i pacchetti: il tipo (MSI, setup `.exe`, `.exe` da accertare, zip) si ricava dal nome del file; un `.exe` senza indicazioni va accertato scaricandolo.
- A ogni scheda dà **un solo motivo**, il primo che vale nell'ordine: già verificata; già provata; senza finestra (self-hosted); repository non su GitHub; release illeggibili; solo pre-release; nessun pacchetto Windows x64; solo MSIX/APPX/7z; un solo pacchetto dello stesso tipo (manca la versione precedente per l'aggiornamento); **candidata** (stesso tipo di pacchetto in due release stabili).

## Risultato su `origin/main` 674c3801 (8 dic 2026)

[censimento.tsv](censimento.tsv) (una riga per scheda) e [riepilogo.md](riepilogo.md):

| Motivo | Schede |
|---|---|
| già verificate su Windows x64 | 124 |
| già provate e non verificate | 18 |
| server o strumenti senza finestra | 168 |
| repository non su GitHub | 75 |
| release illeggibili o assenti | 13 |
| solo pre-release | 10 |
| nessun pacchetto Windows x64 nelle ultime release stabili | 102 |
| solo MSIX, APPX o 7z | 1 |
| un solo pacchetto dello stesso tipo | 7 |
| **candidate** | **100** |

Le 100 candidate per tipo di pacchetto: setup `.exe` 38, `.exe` da accertare 42, zip portatile 16, MSI 4.

Limiti: guardo solo le ultime tre release stabili (un pacchetto Windows presente solo in release più vecchie risulta «nessun pacchetto»); il nome del file non dice se un `.exe` è Inno, NSIS o altro; non so se una candidata si installa per utente o per macchina, né se funziona: lo dice solo un ciclo.
