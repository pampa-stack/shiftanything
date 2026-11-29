# Critica del piano (fase 4) e cosa ne è stato fatto

Revisore: Claude Opus 5.5 in sessione nuova, sola lettura, 29 nov 2026 (Codex e GLM senza quota fino
al 3 dic). Ha letto spec, piano e misura più il codice che il piano cita. Ho controllato di persona le
tre prove principali: `native.js` righe 386-395 (riscrive ogni `[data-native-app]` ogni secondo con
`primaryAction`), le 540 opzioni statiche del filtro autore in `en.html`, e `McpClient` in
`main.rs` righe 74-101. Tutte e tre sono vere.

Versione 2 della spec e del piano: questo file elenca ogni problema, la decisione e dove sta scritta.

| # | Gravità | Problema (prova) | Decisione |
|---|---|---|---|
| 1 | Alta | Il tasto «in arrivo» con `data-native-app` viene riscritto da `native.js` (r. 386-395, `primaryAction` r. 266-298): l'utente vedrebbe «Download non disponibile». Il test sull'HTML statico passerebbe lo stesso. | Il tasto AI **non** porta `data-native-app`: porta `data-ai-install`, che nessun codice nativo cerca. Prova doppia: test nodo su `native.js` (nessun nodo AI è toccato dal ciclo) e catture Xvfb dopo 3 secondi. Spec punto 8, criterio 6. |
| 2 | Alta | «App com'è» è falso: il filtro autore ha 540 opzioni statiche, le categorie vengono da `category.options` (`catalog.js` r. 181); autori e categorie AI finirebbero nella sezione App. `updateCatalogReleases` (`native.js` r. 250) scrive «Dimensione non rilevata» sulle card AI. | Le opzioni di autore e categoria e le voci della barra laterale portano `data-section` e la patch di `catalog.js` le filtra per sezione attiva. `updateCatalogReleases` salta i nodi con `data-section="ai"`. Criterio 7 riscritto come test di relazione. Piano 10-11. |
| 3 | Media | La Classifica non si riusa: `rankingRow` (`discoveries.js` r. 418-433) ha 3 colonne «software a pagamento / misura / alternative libere» e risolve `entry.apps` solo su `curated.json`; «Più seguite» è uguale all'ordinamento per stelle già presente. | **Tolta dal passo 1.** È una decisione di Pampa: serve una misura sensata per l'AI (candidata: alternative libere ai software AI a pagamento, che richiede dati SH*FTER, lavoro a parte). Domanda alla regia; ticket per il seguito. Spec «Decisioni». |
| 4 | Media | La GraphQL non è «già usata» da `aggiorna_release.py` (solo REST). | Corretto nella tabella: `gh api graphql` è nuovo in questa repo, stesso `gh`. Misurato: 5.408 repo = circa 170 punti su 5.000/ora. La scoperta completa gira una volta a settimana, il rinfresco delle 150 voci ogni notte (3 richieste). |
| 5 | Media | Esiste già l'elenco dei client MCP in `main.rs` (Codex, Claude Code, Cursor, VS Code, OpenCode con pagina di documentazione). | Una sola fonte di verità per le pagine: `ai-programmi.json` riusa quegli indirizzi dove coincidono e aggiunge OpenCode (solo MCP, già documentato nella repo). Zed e JetBrains restano, con le pagine verificate il 29 nov. Un test confronta i cinque di `McpClient` con il file. |
| 6 | Bassa | Le correzioni di `native_catalog_script` sono 4 (non 3) e `--catalog-only` non le applica. | Corretto. La patch nuova va in `native_catalog_script` **e** nel ramo `--catalog-only`, con test. |
| 7 | Bassa | `record_visual_metrics` accetta al massimo 8 voci di navigazione (`main.rs` r. 209). | Creator non è nel DOM. Con App e AI le voci sono 8 o meno; test. |
| 8 | Media | Id `ai-<proprietario>-<repo>` ambiguo; `APP_ID` della sentinella accetta solo `[a-z0-9-]` fino a 64 caratteri: righe AI scartate senza avviso. | Id = `ai-` + proprietario e repo in minuscolo con ogni carattere fuori da `[a-z0-9]` trasformato in `-`, doppio trattino tra i due, troncato a 56 + 8 caratteri di hash del nome completo. La chiave vera è il campo `repo`. Test: nessuna collisione tra le 150, tutti gli id passano `APP_ID`. |
| 9 | Media | Repo già presenti nell'App catalog (31 app «agenti» di `curated.json`) potrebbero essere anche nelle liste. | `costruisci` esclude per URL del repo (confronto in minuscolo) e li elenca come `gia_nelle_app`. Test sul file vero. |
| 10 | Media | Testo «esperto» delle voci copyleft e delle 29 senza licenza: onestà e clean-room. Il controllo delle 8 parole confronta solo con la descrizione API; il modello potrebbe aver visto il README. | Le voci copyleft **e** quelle con licenza non dichiarata (NOASSERTION o assente) ricevono testi scritti dalla sola descrizione e dagli argomenti dell'API, senza aprire README né sorgenti, e il testo esperto di queste voci è una frase sola sul tipo di voce. Il controllo automatico confronta con descrizione, nome e argomenti dell'API (della riga dell'elenco non si conserva nulla: ne esce solo il nome del repo). Il limite resta scritto: non si può provare ciò che il modello ricorda. |
| 11 | Bassa | `ai.json` rotto sparirebbe in silenzio (come `unwrap_or_default` in `curated.rs`). | `ai_catalog::catalog()` restituisce `Result` con tutte le regole; il comando `ai_snapshot` dà l'errore e `native.js` lo scrive nella barra di stato e disattiva la scheda AI con il motivo (mai una sezione vuota); `build.rs` ferma la compilazione se pagine e `ai.json` non hanno gli stessi id; un file rotto dà un test rosso. |
| 12 | Media | Le voci AI non arrivano a `tools/mcp_catalogo.py` (`search_apps`) né al catalogo firmato remoto: mancano senza GUI (regola 14) e invecchiano fino alla prossima release. | Fuori dal passo 1, scritto nella spec («Cosa non fa») con due ticket da aprire. |
| 13 | Media | Il criterio 4 (Python = Rust) confronta due esiti sul file vero: passano entrambi, non provano che le regole coincidano. | Cartella `tools/tests/fixtures/ai-cattivi/` con file sbagliati (uno per regola) letta da **tutti e due** i test: ogni file deve essere rifiutato dallo script e dal modulo Rust, con la stessa regola nel messaggio. |
| 14 | Media | Criterio 6 non falliva davvero (vedi 1); criterio 7 con elenco di id congelato si rompe a ogni nuova app; «e nient'altro» non è verificabile. | 6: nodo + Xvfb. 7: relazione (card App visibili = `curated.json` nell'ordine «in evidenza»; opzioni dei filtri App = quelle ricavate da `curated.json`). 5: l'insieme degli id nelle pagine = app ∪ AI, niente di più. Aggiunti: annuncio del cambio di sezione (regione viva), tetto di 150, Preferito con id AI nel test del riavvio. |
| 15 | Media | «Programma supportato» dice più di quanto sappiamo: stesso elenco per ogni `mcp`, trasporto non dichiarato, client tra i server. | L'etichetta diventa **«Compatibile con»** / «Works with» e la scheda spiega «secondo la documentazione del programma, non provato con questa voce». Il tipo di ogni voce lo decide la revisione editoriale (`ai-testi.json`), non la lista di origine. Il filtro per programma resta (Pampa l'ha chiesto) ma è dichiarato equivalente al filtro per tipo finché il passo 2 non porta il trasporto. |
| 16 | Bassa | Soglie di stelle 1k e 5k inutili con minimo 3.009. | Soglie: 5k, 10k, 50k, 100k. |
| 17 | Alta | Il pezzo D dipende dai file Doop che mancano: senza pagine non c'è la funzione. | **Cancello** prima del pezzo D: i tre file con gli hash di `media-provenance.json`. Se mancano o hanno hash diverso, si ferma e si chiede alla regia; A, B, C ed E avanzano comunque. |
| 18 | Media | Sottostimati: 600 stringhe e revisione a campione, filtri per sezione, adattamenti `native.js`, due validatori. | Stime nel piano (vedi lì). Revisione a campione: 20 voci lette contro la repo vera, esclusi i copyleft e senza licenza. |
| 19 | Bassa | JavaScript scritto a mano in una repo «Rust only» (regole 11 e 16). | È già così per l'app Tauri (frontend di 700-1.600 righe per file). Lo scostamento va nella PR con il perché: le pagine sono prodotte dal generatore di Regia e il JS cambia solo con patch asserite. |

## Cose che ho trovato io

- Il README di punkpeye (1.839.594 byte) è troncato a 512.000 dall'API «raw»: si legge dal blob git.
- 242 voci passano il filtro, non 150: serve il tetto, e va scelto con regola scritta.
- Titoli e descrizioni di terzi contengono frasi che sembrano istruzioni («Use Garry Tan's exact Claude
  Code setup…»): sono dati e nell'HTML si inseriscono già con `html.escape` (stessa regola di
  `export_tauri_proof.py`); nessun testo di terzi entra nelle schede, solo i nostri testi e i fatti
  (nome, autore, numeri, licenza).
- Alcune voci sono prodotti che hanno solo un server MCP in più (cal.com, Baserow, opengist, una mappa
  storica): la revisione editoriale le esclude con motivo in `esclusi` dentro `ai-testi.json`, e si
  passa alla successiva per stelle.
- Un repo rinominato (opendevin → OpenHands) torna con il nome nuovo: l'id si calcola dal nome
  canonico dell'API, e i doppioni dopo la rinomina si fondono.

## Dopo la critica: la decisione di Pampa del 29 nov (due PR)

Mentre si costruiva è arrivata la decisione di fare prima il design (DESIGN.md, #119) e di tenere questa PR ai soli dati. Il
lavoro già fatto sulle schermate (selettore di sezione, filtri per sezione, `native.js`, test nel browser) è sul ramo
`f/sezione-ai-schermate-115` e si rifà sul ramo base aggiornato quando DESIGN.md c'è (è unito, PR #121). Nella PR 1 non cambia
nessuna pagina e nessun file di design: per la prova «ogni voce genera la sua scheda» si usa la cartella di Regia in sola
lettura, senza copiarla.
