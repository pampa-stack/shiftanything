# Sezione AI, passo 1: catalogo e schede (#115, madre #114) · versione 2 dopo la critica (vedi `critica.md`)

Mandato di Pampa del 29 nov 2026. Questo passo fa **solo** catalogo e schede: niente installazione
(passi 2-4 della #114). Pipeline a 9 fasi, lavoro grande.

## Due PR (decisione di Pampa, 29 nov, dopo la prima versione di questa spec)

Prima il design (`specs/sezioni-nuove/DESIGN.md`, ticket #119): la parte a schermo aspetta.

- **PR 1 («Refs #115»): i dati.** Punti 2-7 qui sotto (catalogo, programmi, testi, script con i filtri, sentinella) e il punto 9 per
  le parole che non sono a schermo. Criteri di finito: 1, 2, 3, 4, 9 e 11, più «ogni voce genera la sua scheda» provato sui dati e
  sul generatore di Regia (`tools/tests/test_ai_scheda.py`), senza cambiare nessuna pagina e senza toccare i file di design.
- **PR 2: le schermate**, seguendo DESIGN.md (barra App · AI · EE · Creator | Prompticraft, schede, cinque filtri, Preferiti,
  tasto Installa disattivato «in arrivo»). Punti 1 e 8 e criteri 5, 6, 7, 8 e 10 (prova dal vivo su Xvfb in IT ed EN). Una bozza
  funzionante è sul ramo `f/sezione-ai-schermate-115` (selettore nell'intestazione, filtri per sezione, test nel browser): si
  rifà sul ramo base aggiornato e su DESIGN.md.

I punti 1 e 8 e i criteri 5-8 e 10 sono quindi scritti qui per la PR 2.

## Vincolo di Pampa (29 nov, commento sulla #115)

La sezione AI ha lo **stesso design e la stessa logica** della sezione App: stesse schede, vista a
tabella e a card, ricerca, ordinamento, Preferiti, Classifica e tasti. Non si disegna niente di nuovo:
si riusano gli stessi componenti con altri dati. Un controllo che l'App non ha (filtro per programma,
filtro per stelle) è lo stesso `<label><select>` della barra dei filtri, non un componente nuovo.

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Scelta |
|---|---|---|---|
| Scoprire i repo MCP | [punkpeye/awesome-mcp-servers](https://github.com/punkpeye/awesome-mcp-servers) | 98.637 · 29 nov 2026 · MIT | Solo i link `github.com/o/r` dall'elenco (un dato). Il README è 1,8 MB: l'API «raw» lo taglia a 512.000 byte, si legge dal blob git. |
| Scoprire skill e strumenti per Claude Code | [hesreallyhim/awesome-claude-code](https://github.com/hesreallyhim/awesome-claude-code) | 59.038 · 29 nov 2026 · licenza non dichiarata (NOASSERTION) | Come sopra. Non si copia nessuna frase: solo i link. |
| Scoprire agenti e repo | [e2b-dev/awesome-ai-agents](https://github.com/e2b-dev/awesome-ai-agents) | 31.114 · 21 ago 2026 · NOASSERTION | Come sopra. Ultimo commit di 3 mesi fa: si segnala, resta fonte. |
| Stelle, ultimo commit, licenza | API GraphQL di GitHub, via [cli/cli](https://github.com/cli/cli) (`gh`) | 47.329 · 27 nov 2026 · MIT | Già usata da `aggiorna_release.py`. 60 repo per richiesta. Nessun client nuovo. |
| Disegno di schede, tabella, card, filtri, Preferiti | Il generatore Doop di Regia (`doop_catalogo.py`, `doop_build.py`) e `catalog.js` | file di Regia | Si riusa. Le voci AI entrano come dati nella stessa pagina. |
| Registro ufficiale MCP | [modelcontextprotocol/registry](https://github.com/modelcontextprotocol/registry) | 7.510 · 28 nov 2026 · NOASSERTION | Non adottato: non ha stelle né date di commit, e Pampa ha indicato le tre liste. Resta una fonte da valutare nel passo 2 (installazione). |
| Validazione dei dati | `tools/agente_schema.py` e i test Python della repo | questa repo | Stesso stile: controlli in Python, test con `unittest`. |

Nessuna dipendenza nuova (Python: solo libreria standard; Rust: `serde`, già presente). Nessun
sorgente GPL/LGPL/AGPL viene letto: lo script legge solo i tre elenchi (dati) e i metadati dell'API.
Per le voci con licenza copyleft il testo si scrive dalla sola descrizione dell'API, mai dal README.

## Cosa fa

1. **Tre sezioni in alto, nell'intestazione dopo il nome** (non nella barra delle schede: più script contano i `.seg` della barra): `App` · `AI` · `Creator`. `Creator` è nell'elenco delle sezioni ma con
   `visible = false`: non c'è nella pagina (nessun testo «Creator» nei due HTML, controllato da un
   test). `App` resta com'è, pixel per pixel: la sezione è un filtro, non un'altra pagina.
2. **Voci AI nello stesso catalogo** (crates/core, file separato) (`crates/core`): nuovo file `ai.json`, letto da un modulo
   `ai_catalog` tipizzato. Non finisce in `curated.json`: quel file ha 591 schede su cui ogni
   generatore (funzioni, SH*FTER, Trova app, release, ricette) conta una per una; mescolarle li
   rompe tutti. Gli id AI sono `ai-` + proprietario e repo normalizzati in `[a-z0-9-]`, lunghi al massimo 64 caratteri, unici anche rispetto alle app (regola in `critica.md` 8). Un repo già presente in `curated.json` (confronto per URL) non entra nella sezione AI.
3. **Campi di una voce**: tipo (`repo`, `mcp`, `skill`); fonte (le liste da cui viene); stelle con
   data; data dell'ultimo commit del ramo principale; licenza (identificativo SPDX) e `copyleft`
   (vero per GPL, LGPL, AGPL); autore; categoria per funzione o abilità; livello (`base` o
   `avanz`); programmi supportati; testi `principiante` (al massimo 90 caratteri: la card ne mostra due righe) e `esperto`,
   ciascuno in italiano e inglese.
4. **Compatibile con** (programmi; `ai-programmi.json`, etichetta «Compatibile con» / «Works with»): un programma compare solo se la sua
   documentazione ufficiale dice che supporta quella cosa, con l'indirizzo della pagina e la data
   di verifica. Verificati il 29 nov 2026: Claude Code (MCP e skill), Codex (MCP e skill), Cursor
   (MCP e skill), VS Code (MCP e skill), Zed (MCP e skill), JetBrains (MCP in AI Assistant; skill
   in Junie), OpenCode (solo MCP, pagina già nella repo). **Windsurf escluso**: la sua documentazione è passata a Devin Desktop e le pagine MCP
   e skill raggiunte parlano di Devin, non di Cascade; si riprova alla prossima revisione.
   Il tipo di ogni voce lo decide la revisione editoriale. Il filtro per programma equivale al filtro
   per tipo finché il passo 2 non porta il trasporto: la scheda lo dice. «Compatibile» vuol dire: la documentazione ufficiale del programma dice che supporta quel
   tipo di voce (MCP o skill nel formato `SKILL.md`). Non vuol dire «provato con questa voce»: la
   scheda lo scrive. Una voce `mcp` ha i programmi con MCP documentato; una voce `skill` (cartelle
   con `SKILL.md`, verificato dal nome del file nella repo) ha i programmi con skill documentate; una
   voce `repo` non ha programmi (campo vuoto, mostrato «n/d»). Il trasporto (`stdio`, `http`) non si
   dichiara in questo passo: serve a quello dell'installazione.
5. **Testi scritti da noi**: nel file `ai-testi.json`, uno per voce, mai copiati. Uno per il
   principiante (cosa fa e perché serve, senza gergo) e uno per l'esperto (come si collega, che cosa
   espone, limiti). Una voce senza testi completi (4 stringhe) non entra nel catalogo, anche se
   passa il filtro: lo script la mette in `da_scrivere`.
6. **Script** `tools/ai_catalogo.py` (stile `aggiorna_release.py`, solo libreria standard + `gh`):
   - `scopri`: legge le tre liste, estrae i repo, interroga GitHub, tiene solo oltre 1.000 stelle
     (1.000 escluso) e ultimo commit del ramo principale negli ultimi 6 mesi, scarta archiviati e
     fork, e scrive un rapporto (`candidati`, `da_scrivere`, `copyleft`, `usciti`).
   - `costruisci`: unisce fatti e testi in `ai.json`; non scrive se un testo manca o un campo non
     passa i controlli; con dati invariati produce lo stesso file.
   - `aggiorna`: ricarica stelle, ultimo commit e licenza delle sole voci già nel catalogo.
   - `check`: fallisce se `ai.json` non rispetta le regole di questa spec.
7. **La sentinella** (`aggiorna_release.py` + `apri_issue_aggiornamenti.py`, stesso timer e stessa
   issue `aggiornamenti-app`) aggiunge una sezione AI: voci che escono dal filtro, licenza cambiata,
   repo archiviato, nuovi candidati sopra le 1.000 stelle senza testo. Le stelle che cambiano da sole
   non fanno rumore. Ogni campo passa dalle liste di caratteri ammessi; il testo di liste e README
   non entra mai nella issue. Come per le app, la sentinella segnala: l'aggiornamento di `ai.json`
   lo fa il lavoro lanciato dal Manager.
8. **Interfaccia** (app Tauri, IT e EN):
   - Le schede AI sono prodotte da `tools/export_tauri_proof.py` con il generatore Doop, passando le
     voci AI nella forma che Doop già conosce; nessun HTML a mano.
   - Barra: filtri **categoria** (stessa barra laterale), **autore** (stesso filtro «provider»),
     **livello** (stessi tasti Tutti / Base / Avanzato), **stelle** (soglie 5k, 10k, 50k, 100k) e
     **programma supportato**; ordinamento, ricerca, vista a card e a tabella, Preferiti, scheda
     di dettaglio: i componenti che ci sono.
   - **Classifica**: non in questo passo (vedi «Decisioni»).
   - **Installa**: presente e disattivato, con scritto «in arrivo» / «coming soon» (regola 15 di
     AGENTS.md). Il tasto non porta `data-native-app`: `native.js` riscrive ogni secondo i tasti che lo
     portano, e per un id sconosciuto scriverebbe «Download non disponibile». Nessun comando nativo
     di installazione per gli id AI.
   - **Per sezione**: le opzioni del filtro autore e delle categorie, la barra laterale e i
     conteggi mostrano solo le voci della sezione attiva; la sezione App ha le stesse opzioni di prima.
   - I Preferiti accettano gli id AI; i link delle schede AI si aprono solo se sono quelli della
     voce (stessa regola `catalog_links`).
9. **Stringhe e accessibilità** (regola 21): ogni testo nuovo in IT ed EN nelle pagine Tauri e, dove
   si tocca l'interfaccia egui, in tutti i `*.tsv` con `complete_menus`. Tab, tasti e select hanno
   nome accessibile che inizia dall'etichetta visibile; il cambio di sezione si annuncia.

## Cosa non fa

- Non installa, aggiorna o elimina niente (passo 2). Non rileva ciò che è già installato (passo 3).
  Nessuno Starter kit (passo 4).
- Non copia frasi di terzi: né dalle liste né dai README.
- Non cambia `curated.json`, né i file delle funzioni, di SH*FTER o dei kit.
- Non offre Creator.
- Non mette le voci AI nel tool MCP `search_apps` (`tools/mcp_catalogo.py`) né nel catalogo firmato
  remoto: due ticket da aprire. Fino ad allora le stelle arrivano agli utenti con la release.
- Non ha la Classifica AI.
- Nessuna immagine fatta sui Mac nel repo.

## Criteri di finito (ognuno ha una prova che fallisce senza il controllo)

1. Test Python: 1.000 stelle esatte escluso, 1.001 incluso; ultimo commit a 6 mesi meno un giorno
   incluso, a 6 mesi più un giorno escluso; archiviato e fork esclusi; repo senza ramo principale
   escluso.
2. Test Python: dagli elenchi di prova escono solo repo, mai testo; un README con frasi che
   sembrano istruzioni non cambia l'esito.
3. Test sul file vero: ogni voce di `ai.json` ha oltre 1.000 stelle e un ultimo commit non più
   vecchio di 6 mesi rispetto a `checked_on` del file; ogni voce ha 4 testi non vuoti, nessun id
   doppio, nessun id uguale a una app; ogni voce `copyleft` ha licenza GPL, LGPL o AGPL e il
   rapporto la elenca; ogni programma dichiarato ha l'indirizzo della sua pagina ufficiale.
4. Test Rust (`core`) e Python leggono la stessa cartella `tools/tests/fixtures/ai-cattivi/` (un file
   sbagliato per ogni regola: stelle, data, licenza, testo mancante, id doppio, id uguale a una app,
   repo già nelle app, programma senza pagina, copyleft non segnalato): ciascuno è rifiutato da
   tutti e due, con la stessa regola nel messaggio. Un `ai.json` rotto dà un test rosso (core) e, nell'app, un errore scritto nella sezione AI (la scheda AI si disattiva con il motivo); `build.rs` ferma la compilazione se pagine e `ai.json` non hanno gli stessi id.
5. Test (`build.rs` e nodo): l'insieme degli id nelle pagine è uguale ad app ∪ voci AI (card, riga
   di tabella, modello di dettaglio: due, due, uno), niente di più; `native.js` e `catalog_snapshot` +
   `ai_snapshot` concordano.
6. Test nodo: il ciclo che riscrive i tasti (`native.js`) non tocca nessun tasto AI; in IT ed EN ogni
   tasto Installa AI è `disabled`, dice «in arrivo» / «coming soon» e non ha `data-native-app`. Prova
   dal vivo: la cattura Xvfb dopo 3 secondi mostra ancora «in arrivo».
7. Test di relazione: nelle pagine, le card della sezione App sono le stesse di `curated.json` e
   nello stesso ordine «in evidenza»; le opzioni di autore e categoria della sezione App sono quelle
   ricavate da `curated.json`; nessun «Creator» nelle pagine; le voci di navigazione sono al più 8.
8. Test (nodo): ricerca, ordinamento, filtro per programma, per stelle, per livello e per autore
   danno lo stesso risultato di un calcolo diretto sui dati, in ciascuna sezione; il cambio di
   sezione è annunciato in una regione viva; il tetto di 150 voci vale; un Preferito con id AI
   resta dopo il riavvio (test esistente esteso).
9. Sentinella: un caso di prova con una voce che scende sotto le 1.000 stelle e un'altra con licenza
   passata a AGPL produce una sezione nella issue; testo ostile in una descrizione non compare; id e
   campi passano le liste di caratteri; nessun cambio → nessuna issue nuova e nessuna scrittura. La
   scoperta completa gira una volta a settimana, il rinfresco delle voci ogni notte.
10. Prova dal vivo: app Tauri su Xvfb (Linux, VPS2) in IT e EN, sezione AI, tabella e card, scheda
    di dettaglio, filtri; catture lette e allegate alla PR. Nessuna cattura dei Mac.
11. Tutto verde: `cargo fmt --all --check`, `cargo clippy -D warnings`, `cargo test --no-fail-fast`
    (`core`, `native`, `ui-egui`, app Tauri), `cargo xtask wasm`, test Python e nodo,
    `tools/verify_mcp.py`, e rigenerati `export_tauri_proof`, `funzioni_catalogo`, `classifica`,
    `catalogo_remoto check`. I fallimenti che c'erano già sono elencati a parte, con il link a `main`.

## Decisioni prese e da confermare

- **«Classifica» per le voci AI**: la Classifica attuale conta le alternative libere confermate per
  ogni software a pagamento (tabella a 3 colonne, dati SH*FTER); «Più seguite» sarebbe uguale
  all'ordinamento per stelle. **Fuori dal passo 1**, in attesa di Pampa: la misura candidata è «alternative libere ai software AI a pagamento»
  (richiede profili SH*FTER per l'AI). Domanda alla regia.
- **Livello**: `base` / `avanz` indica a chi serve la voce (stesso significato che ha per le app), i
  due testi sono sempre presenti. La scheda mostra il testo da principiante; il dettaglio mostra
  entrambi.
- **Numero di voci**: misurato il 29 nov, il filtro dà **242** voci (vedi `misura.md`): si tengono le
  150 con più stelle (soglia 3.009 stelle) e il rapporto elenca le altre in `oltre_il_tetto`. Se un
  giorno il filtro desse meno di 100 voci, si dice, non si abbassa la soglia in silenzio.
- **Licenza non dichiarata** (29 voci su 242): la scheda scrive «nessuna licenza dichiarata», mai
  «libera». **Copyleft** (21 su 242): badge e riga nel rapporto per Pampa.
- **Launcher egui**: in questo passo non si tocca (la prova dal vivo è l'app Tauri). Se serve anche
  lì, è un lavoro a parte con le sue stringhe in tutti i `*.tsv`.
