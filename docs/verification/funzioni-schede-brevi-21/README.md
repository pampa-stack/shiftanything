# Funzioni con fonte per le schede brevi di SH*FTER (#21)

Prova del 29 novembre 2026 su VPS2 (Ubuntu 24.04 x86_64). «Prima» = commit `6b726dad` (ramo `f/pro-371-next-verification`), «dopo» = ramo `f/shifter-funzioni-21`.

## File

- `fonti.json`: per ognuna delle 361 funzioni (profilo, funzione, pagina ufficiale, frase letta alla lettera, versione, data 2026-11-29, `read_by`). `FONTI.md` è lo stesso elenco leggibile, per scheda.
- `evidenze.json`: le 62 evidenze delle alternative a Cursor, ChatGPT e LM Studio (app, funzione, stato `supported` o `partial`, pagina ufficiale dell'app, frase, data). Dove la prova non c'è, nessuna riga: lo stato resta «non verificato».
- `catture/`: 32 PNG (`before|after-<it|en>-<prodotto>-<digitato|confronto>.png`) e i tre file che le producono.
- `report-controlla-fonti.json` e `report-controlla-evidenze.json`: esito dell'ultimo `controlla` (361 funzioni: 317 `letta`, 44 `non-leggibile`, 0 `frase-assente`; 62 evidenze: 62 `letta`). `revisione-claude.md`: revisione di Claude in sessione nuova, sola lettura (prima dei rilievi corretti).
- Si ricontrolla con `python3 tools/verifica_fonti_funzioni.py controlla` (rete: riscarica le pagine e cerca la frase) e `... coerenza` (senza rete).

## Come sono prese le catture

Le pagine vere `it.html` e `en.html` dell'app Tauri (cartella `frontend/` di ciascun commit) in Google Chrome 156 headless, 1440 × 1000 px, comandi Tauri simulati da `catture/server.py`:
`shifter_workspace` risponde con `crates/core/shifter.json` del commit, `compare_shifter` con `tools/shifter.py` (già provato uguale al Rust da `tools/verify_shifter.py`) e, come il comando Rust vero (`apps/shiftanything-tauri-proof/src/shifter.rs`, `scores.retain(has_positive_coverage)`), scarta le app senza copertura. `catture/cattura.mjs` pilota Chrome (protocollo DevTools): apre SH*FTER, scrive il nome del prodotto, preme Invio, seleziona tutte le funzioni. Stesse azioni prima e dopo, in italiano e in inglese, su Cursor, ChatGPT, LM Studio (prodotti che prima non avevano profilo) e AutoCAD (una funzione prima, quattro dopo). Non è la finestra WebKit vera.

## Cosa si vede

| Prodotto | Prima | Dopo |
| --- | --- | --- |
| Cursor | «Nessun profilo pronto», confronto manuale, 0 app | profilo con 4 funzioni; 8 app: Zed 100 %, AiderDesk, OpenCode e OpenHands Agent Canvas 75 %, AionUi 50 %, Nimbalyst, OpenChamber e Orca 25 % |
| ChatGPT | confronto manuale, 0 app | 4 funzioni; 4 app: LibreChat 75 %, Osaurus 50 %, AnythingLLM e Jan 25 % |
| LM Studio | confronto manuale, 0 app | 4 funzioni; 8 app: Jan, LocalAI Desktop e textgen 100 %, Atomic Chat, GPT4All e Osaurus 75 %, Ollama 50 %, Alpaca 25 % |
| AutoCAD | 1 funzione («Disegno 2D»); FreeCAD e LibreCAD 100 % | 4 funzioni; FreeCAD e LibreCAD 25 % (1 su 4) |

### Il calo di copertura e la correzione

Con tutte e 4 le funzioni di AutoCAD selezionate, la copertura di FreeCAD e LibreCAD scende da 100 % a 25 % (1 su 4): le 3 funzioni nuove sono «non verificate» per quelle app e la copertura divide per tutte le funzioni scelte. Nell'app desktop (egui) il confronto si apriva con tutte le funzioni spuntate, quindi chi apriva AutoCAD vedeva 25 % invece di 100 %. Correzione (commit successivi a `84320afe`): `Profile::default_selection()` in `crates/core/src/shifter.rs` apre il confronto con spuntate tutte le funzioni che c'erano già prima del #21 e, tra le 281 funzioni nuove (campo `added` in `funzioni.json`), solo quelle per cui almeno un'app ha una prova (`supported`, `partial` o `unsupported`). Le altre sono nell'elenco, non spuntate, e si possono spuntare (allora la copertura scende in modo onesto). Le coperture già mostrate restano quelle di prima: AutoCAD, e anche Loom (openscreen 83 %) e Granola, che hanno funzioni vecchie senza prove e restano spuntate. Solo l'app desktop applica la regola: nell'app Tauri il confronto si apre già senza funzioni spuntate, e il server MCP non la conosce (un agente che passa tutte le funzioni di AutoCAD vede ancora il 25 %).

Catture dell'app desktop vera (egui, test `work_kits_surveys_details_and_comparison_work_in_both_languages` con `ARTCRAFT_LAUNCHER_SNAPSHOTS`), in `catture-egui/`:

| | Senza la correzione (`84320afe`) | Con la correzione |
| --- | --- | --- |
| AutoCAD, IT e EN | 4 funzioni spuntate, FreeCAD e LibreCAD 25 % (1/4) | solo «Disegno 2D» spuntata, FreeCAD e LibreCAD 100 % (1/1), come prima del lavoro; le altre 3 funzioni elencate, non spuntate |

I test di core (profilo di prova con funzioni vecchie, nuove con prova di ogni tipo e nuove senza prova; profili non toccati con tutte le funzioni spuntate; Loom con openscreen a 83 %) e le asserzioni nuove nel test egui (almeno due righe «1/1», nessuna «1/4») la tengono ferma. Le prove delle altre 73 coppie nuove e delle funzioni nuove sono nel ticket #85.

## Cosa non è provato dal vivo

- La finestra Tauri vera (WebKitGTK) e le catture su macOS e Windows.
- Letti 16 PNG `confronto` e 2 PNG `digitato` del Tauri simulato (after-it-cursor, before-en-cursor) e i 4 PNG `shifter-autocad` dell'app egui; gli altri 14 `digitato` sono prodotti dallo stesso script e non aperti.
- Trova app e Kit non cambiano (confronto dei file generati: 133 coppie e 167 opzioni, identici), quindi non sono ricatturati.
