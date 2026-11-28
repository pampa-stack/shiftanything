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
| 14 | `official` mai usato nella UI | Accolto: tutte le voci nel testo al passaggio del mouse; un MCP della community è segnato «Community server». |
| 15 | `serde(default)` su `agent` | Non accolto: un `agent` mancante deve essere un errore. |
| 16-19 | `verify_mcp.py`, pagine HTML, data nel futuro, lettori Python | Accolti. |
| 20 | Licenza GPL/AGPL | Accolto: elenco a parte dallo script. |

## Revisione del codice (fase 7)

Revisore: MiniMax M3, sola lettura, sul ramo `f/schema-api-cli-mcp` (commit 4cfb874c). 10 punti, 0 gravi, 1 medio-alto. Tutti corretti:

| # | Punto | Correzione |
|---|---|---|
| 1 | `license` accettava una frase di 26 caratteri con spazi | Niente spazi: `MIT`, `Apache-2.0`, `MIT/Apache-2.0`; test con la frase |
| 2 | Rust accettava `"migrated": false`, lo schema no | `migrated` in Rust accetta solo `true` |
| 3 | Una voce migrata con repo/stars/license: lo schema sì, Rust no | Schema allineato: le voci migrate non li hanno |
| 4 | `official` falso per `vibe-kanban` e altri 5 | La regola guarda anche se l'host contiene il nome del progetto: 6 delle 7 voci passano a `true`, resta `false` solo la wikibook di OpenSCAD |
| 5 | `official()` e `migrated()` mai usati | `migrated()` tolto; `official()` usato dall'etichetta «Community server» |
| 6 | La riscrittura portava `curated.json` da 0644 a 0600 e senza `fsync` | Permessi copiati, `fsync` del file e della cartella |
| 7 | `--next-lot` con un lotto senza `apps` dava KeyError | Rifiuta con il motivo |
| 8 | Il merge riscriveva un file non canonico | Rifiuta se il file non è nel formato canonico |
| 9 | Asserzione vuota su `meetily` in `verify_mcp.py` | Tolta; il ciclo sui filtri controlla ogni voce |
| 10 | `agent_state` mai chiamato | Tolto |

## Seconda revisione delle correzioni (fase 7, di nuovo)

MiniMax M3 aveva finito la quota. Vale l'eccezione di Pampa del 23 novembre: Claude Opus in una sessione nuova, senza il contesto di chi ha scritto il codice, in sola lettura, sui due commit di correzione (`c2ab127a`, `da87b501`). 6 punti, 0 gravi, tutti corretti:

| # | Punto | Correzione |
|---|---|---|
| 1 | Python accettava un a capo finale in URL, data e licenza, Rust no | Fine del valore forzata nei pattern, con test |
| 2 | `stars` 3.0 o 2^70 passavano in Python, Rust no | Solo interi fino a 2^53-1, con test |
| 3 | `"kind": ["api"]` faceva andare in errore lo script invece di rifiutare | `kind` deve essere testo, con test |
| 4 | `official` vero per `blender-mcp.example.dev` | La regola chiede un'etichetta dell'host uguale al nome del progetto; resta `false` solo OpenSCAD |
| 5 | Rust accettava anni prima del 2000 | Allineato allo schema; descrizione dello schema corretta |
| 6 | Il test dei permessi usava il valore di riserva | Usa 0640; test aggiunto per voce migrata con repo |
