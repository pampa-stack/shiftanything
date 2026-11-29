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

Il dato che cambia per chi già usava SH*FTER: dove un prodotto passa da 1 a 4 funzioni e si selezionano tutte, la copertura delle alternative già note scende (AutoCAD: da 100 % a 25 %), perché le 3 funzioni nuove sono «non verificate» per quelle app e la copertura divide per tutte le funzioni scelte. Non è un'alternativa che ha perso qualcosa: manca la prova. Le evidenze per le altre 73 coppie nuove e per le funzioni nuove delle schede arricchite restano da scrivere (ticket a parte).

## Cosa non è provato dal vivo

- La finestra Tauri vera (WebKitGTK) e le catture su macOS e Windows.
- Letti i 16 PNG `confronto` e 2 PNG `digitato` (after-it-cursor, before-en-cursor); gli altri 14 `digitato` sono prodotti dallo stesso script e non aperti.
- Trova app e Kit non cambiano (confronto dei file generati: 133 coppie e 167 opzioni, identici), quindi non sono ricatturati.
