# Critica del piano

Revisore: MiniMax M3 (`opencode run --model minimax/MiniMax-M3`), sola lettura, su una copia del repo in `/mnt/dati/lavori/critica-schema-agenti-13`. Famiglia diversa dall'autore (Claude Sonnet 5.5). Codex non usato (non prima del 3 dicembre). 20 punti: 5 gravi, 10 medi, 5 bassi.

| # | Punto | Esito |
|---|---|---|
| 1 | `official` migrato sbagliato per 62/170 | Misurato: la regola sugli URL non corrisponde per 7 voci su 170, non 62. Voci migrate esenti da `repo`, `stars`, `license`; i 7 casi sono elencati nella PR. |
| 2 | `unwrap_or_default` nasconde un JSON rotto | Già coperto da un test esistente che fa `expect` sul file (`curated.rs:198`); aggiungo un test sul numero di app. |
| 3 | Unione sulle voci migrate non definita | Accolto: un lotto tocca solo app con `[]`. |
| 4 | `license` e `source` senza limiti | Accolto: caratteri e lunghezze chiusi. |
| 5 | `none` con altre voci, voci doppie | Accolto: regole nello schema, nello script e in Rust. |
| 6 | Enum non taggato non legge `none` | Accolto: enum serde con tag `kind`. |
| 7 | Elenco rifiuti incompleto | Accolto: elenco unico nella specifica. |
| 8 | Link nel webview | Nessun cambio: l'elenco consentito è già «solo gli URL scritti nella scheda», https obbligatorio; aggiunti tutti i `source` e il `repo` di ogni voce. |
| 9 | Filtro `control` e forma dell'`agent` nel payload MCP | Accolto: «qualsiasi voce di quel tipo»; cambio di forma scritto in `docs/mcp.md`. |
| 10 | Test di `ui-egui` non nei controlli | Accolto. |
| 11 | Riscrittura del file | Accolto: solo `agent` cambia, verificato. |
| 12 | Vista vecchia nel generatore | Accolto. |
| 13 | Scrittura atomica, conteggi, rivalidazione | Accolto. |
| 14 | `official` mai usato nella UI | Accolto: tutte le voci nel testo al passaggio del mouse, con «community». |
| 15 | `serde(default)` su `agent` | Non accolto: un `agent` mancante deve essere un errore. |
| 16-19 | `verify_mcp.py`, pagine HTML, data nel futuro, lettori Python | Accolti. |
| 20 | Licenza GPL/AGPL | Accolto: elenco a parte dallo script. |
