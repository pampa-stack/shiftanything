# Dati d'installazione delle voci AI (0.30, PR 4, ref #578)

Misurato il 13 dic 2026 su `crates/core/ai.json` (458 voci). Stesso numero su Mac, Linux e Windows: i dati
non dipendono dal sistema, il tasto Installa è attivo per le stesse voci ovunque.

| Tipo | Voci | Con Installa (prima) | Con Installa (dopo) | Con motivo scritto |
|---|---|---|---|---|
| Repo | 266 | 52 | 134 | 132 |
| Skill | 73 | 30 | 35 | 38 |
| MCP | 119 | 29 | 66 | 53 |
| Totale | 458 | 111 | 235 | 223 |

Ogni voce è in una sola delle due liste (`entries` o `unavailable`): 235 + 223 = 458, 0 voci senza stato.

Dopo la PR 3 (un solo formato, `source`), 60 voci con tag e hash (44 repo, 16 skill) sono passate da `entries` a `unavailable`:
il loro archivio contiene link simbolici (59) o troppi file (1: oltre 20.000), che il codice di installazione rifiuta per sicurezza.
Prima erano 178 repo e 51 skill con Installa: 178 − 44 = 134, 51 − 16 = 35. Lo strumento è `tools/ai_install_archivi.py`.

## Motivi (223 voci)

| Motivo | Voci |
|---|---|
| Archivio del tag oltre 64 MiB | 60 |
| Archivio con link o file speciali (rifiutato dal codice) | 59 |
| Archivio con oltre 20.000 file (rifiutato dal codice) | 1 |
| Nessun tag di versione | 48 |
| MCP: né registro né README dichiarano un comando | 32 |
| MCP: comando con segnaposto | 11 |
| MCP: versione non fissabile | 10 |
| Oltre 200 skill nella versione | 2 |

## Regole dei dati

- Repo e skill: ultimo tag stabile (release non bozza e non prerelease, altrimenti il tag-versione più alto),
  commit intero, SHA-256 dell'archivio `.tar.gz` di `codeload.github.com`, mai un ramo.
- MCP: comando dal registro MCP ufficiale o dal README del repo (mai dal README dei copyleft), versione esatta
  (quella del registro, o l'ultima di npm / PyPI letta al momento): mai `@latest`.
- `verified_by_us` è `false` per tutte: nessun codice è stato letto da noi. La finestra «Dove installare» deve
  mostrare «codice non verificato da noi» per ogni voce con `verified_by_us = false` (lavoro di PR 3 / PR 5).
- L'hash dice che i byte sono quelli del tag, non che il codice sia sicuro.

## Prove

- Ricontrollo a campione: 12 archivi riscaricati a caso, 12 hash uguali (GitHub non ha cambiato i byte).
- 50 su 50 versioni MCP `npx` / `uvx` esistono su npm / PyPI.
- Pagine: 235 tasti Installa attivi e 223 spenti per pagina (it, en, index), contati dall'HTML; `test_sezioni_ai.mjs` (IT, EN) rosso con le pagine vecchie, verde con le nuove; `test_ai_install.mjs` 6 su 6.
- Non provato qui: l'installazione vera di repo e skill con l'hash (è la PR 3) e le voci MCP Docker o remote.

## Le 38 voci che perdono il tasto

Delle 111 voci con Installa prima, 38 oggi non hanno un tag con hash (archivio oltre 64 MiB, nessun tag, MCP senza versione fissabile):
prima si installavano con `git clone` del ramo, ora portano il motivo scritto. Dato di fatto, non un errore: una voce con Installa
senza tag fisso e hash è proprio ciò che la regola di sicurezza vieta. Le 222 voci nuove, meno le 60 con archivio rifiutato dal codice, compensano: 111 − 38 + 222 − 60 = 235.

## Rigenerare

```
python3 tools/ai_install_sorgenti.py --cache sorgenti.json   # tag, commit, hash (GitHub, ~35 minuti)
python3 tools/ai_install_dati.py costruisci --sorgenti sorgenti.json --registro registro.json
python3 tools/ai_install_dati.py check
python3 tools/ai_install_archivi.py scansiona --cache archivi.json   # legge ogni archivio in streaming (~4 GB, ~20 minuti)
python3 tools/ai_install_archivi.py applica --cache archivi.json     # sposta in `unavailable` quelli che il codice rifiuta
python3 tools/ai_pagine_tasti.py scrivi   # rifà i tasti Installa di it.html, en.html, index.html (senza i file di design)
```
