# Critica della spec e del piano (PR 2, #115)

Fatta da un revisore Claude in una sessione nuova, in sola lettura, sulla bozza di `spec.md` e `plan.md`. Qui ogni punto con la decisione.
`spec.md` e `plan.md` sono la versione 2, dopo questa critica. Dove la spec dei dati (`specs/sezione-ai-115/spec.md`) dice altro sulle
schermate (soglie 5k-100k, segmento Tutti/Base/Avanzato, Creator assente, navigazione al più 8 voci), **prevale questa**, che segue DESIGN.md.

| # | Difetto trovato | Decisione |
|---|---|---|
| 1 | `patch_catalog_js` esce subito se il marcatore c'è già: le modifiche nuove non verrebbero applicate e `--check` resterebbe verde. | Giusto, e peggio: il `catalog.js` committato aveva la patch della bozza. Il marcatore ora porta un'impronta di tutte le modifiche (`marca_js()`): un file con un'altra versione della patch ferma il generatore e fa rosso `--check` e il test. `catalog.js` si rifà dal file di Doop (base) e poi si applica la patch (procedura in `docs/sezione-ai.md`). |
| 2 | Le schede spente e il riquadro rompono le metriche native (`navigation` oltre 8 voci rifiutata da `record_visual_metrics`; `rect(null)` sul `.preview-shot`; il verificatore chiede 134 px e card uguali). | Corretto in `native.js`: la lista `navigation` prende solo le voci visibili. Il riquadro tiene la classe `preview-shot` (non è più `null`). La metrica si prende nella sezione App; il test nodo controlla in AI che il riquadro non cambi altezza fra Principiante ed Esperto (criterio 4). Il codice Rust che le conta (`main.rs`) resta com'è. |
| 3 | «Spiegazioni» non dice cosa cambia. | Scritto: cambia il testo del riquadro di ogni scheda (non la riga sotto il nome, che ora è «tipo · funzione», non la tabella, non la ricerca: la ricerca cerca nel testo da principiante, nel nome, nell'autore e nei programmi). Il dettaglio mostra sempre tutti e due i testi. Valore iniziale Principiante; non si ricorda dopo il riavvio. Il test controlla riquadro, riga sotto il nome e schede visibili. |
| 4 | Bug del vuoto nei Preferiti: con un preferito in App, i Preferiti AI vuoti dicevano «Nessuna voce corrisponde ai filtri». | Corretto nella patch (conta solo le voci della sezione attiva); test sul testo del vuoto nei due sensi. |
| 5 | Voci spente non raggiungibili da tastiera; il tasto Installa usa `disabled`. | Le voci spente della barra e le schede spente sono `aria-disabled` e focalizzabili, con il motivo in `aria-describedby`, comprese nelle frecce. Il tasto Installa resta `disabled`: il suo nome («Installa · in arrivo») dice già perché, e un tasto che non può fare niente non deve prendere il fuoco. |
| 6 | Regola 21 senza prova; DESIGN chiede `tablist`/`aria-selected`; sotto 820 px il nome del tasto MCP. | Test nodo su ruoli, stato, nome, anello di fuoco da 2 px (colore `#e9ff74`), contrasto (4,5:1 per il testo nuovo, 3:1 per i bordi dei campi AI) e finestra stretta. Resta `aria-pressed` per i segmenti, come il resto della pagina (differenza da DESIGN scritta nella PR). Sotto 820 px il testo visibile è «MCP» e il nome accessibile è «MCP»: comincia dall'etichetta visibile. |
| 7 | Il bordo da 3:1 è il token `--color-control-line` che «non si cambia»; la pagina non ha un attributo di sezione per limitare il CSS. | Il valore `#5f6672` è scritto nella regola (i token di DESIGN restano per una PR a parte); la pagina ora ha `data-section` sul contenitore `.app`, aggiornato a ogni cambio di sezione. |
| 8 | Criteri che non fallirebbero: `set_favorite` finto; test nodo saltati senza Chrome; la prova dal vivo è a occhio; nessun test a 900 e 819 px. | Il criterio sui Preferiti cita il test Rust vero (`favorites.rs`). Il «fatto» richiede i test nodo eseguiti con `CHROME_BIN`, senza saltati. Test a 900, 830 e 819 px (nessuno scorrimento, voci dentro, barra da 46 px). La prova dal vivo ha catture lette. |
| 9 | Test e spec già contrari alla nuova spec. | Riscritti: `test_sezioni_ai.mjs`, `test_sezioni_tauri.py`, `SOGLIE`. Vedi sopra per quale spec prevale. |
| 10 | Il passo 1 dice «cambia solo Funziona con», ma `it.html` cambia anche altro. | Il generatore dà le stesse pagine solo con `PYTHONHASHSEED=3` (l'ordine dei filtri dipende dal seed); scritto in `docs/sezione-ai.md`. |
| 11 | Regola 11 (JS a mano), regola 15 (`search_apps` ignora le voci AI), regola 14. | Nella PR: la pagina Tauri è già HTML e JS generati e committati, non si aggiungono file JS nuovi; la patch di `catalog.js` è generata. `search_apps` non ha le voci AI: già nella spec dei dati («due ticket da aprire»), da dire alla regia. Sezione, filtri e Spiegazioni sono stato di pagina, non stato del motore: nessun comando. |

## Rischi aggiunti

- Pulsanti dei conteggi in `.header-actions` (`startProjectStats`): non sono in DESIGN; a 900 px la barra deve restare da 46 px con tutte le voci. Test nodo a 900, 830, 819 px.
- `pulisci()` rotto da elementi annidati: ora i pezzi inseriti stanno fra `<!--s:nome-->` e `<!--/s:nome-->`; un test controlla che due passate diano la stessa pagina.
- Stato del segmento per tipo: azzerato in cambio di sezione, nei Preferiti e in Azzera filtri.
- Gli script delle schede di App cambiano `aria-pressed` e `on` di ogni `.bar .seg > *`: le tre schede AI spente restano sprovviste di `aria-pressed` (osservatore) e il selettore delle spiegazioni sta fuori dalla barra.
- Filtro Programma: i 54 repo non hanno programmi e spariscono a ogni scelta, per costruzione dei dati («n/d»).
- **Nomi (regola 22).** Controllo della regia (29 nov): il nome lungo da cui deriva «EE» è un marchio registrato all'EUIPO da un terzo (software, classi 9 e 42) e non va scritto in nessun testo
  visibile né nei documenti pubblici; la sezione si chiama solo «EE», spenta e «In arrivo», finché Pampa non sceglie il nome nuovo; nei commenti e nelle spec si scrive «sezione EE».
  «Prompticraft» è libero (0 risultati); «ExplainCraft» ha ancora il controllo aperto (`docs/feature-names.md`). La barra mostra «EE» e «Prompticraft» spente, come DESIGN.
- Tre copie da 5,7 MB delle pagine ad ogni commit: si rigenera una volta per pezzo, non a ogni modifica.

## Decisioni per Pampa (nella PR)

Mostrare EE, Creator e Prompticraft spente invece di nasconderle; livello a due valori; soglie di DESIGN; categorie dei dati (12) invece delle 11 di DESIGN; bordi da 3:1 solo nella sezione AI;
spiegazioni: valore iniziale e persistenza; la ricerca non cerca nel testo da esperto; `search_apps` senza voci AI.
