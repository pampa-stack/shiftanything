# SHIFTER, Trova app e Kit nascono dal catalogo (#15)

Ordine di Pampa, 28 nov 2026: il catalogo (`crates/core/curated.json`, 591 schede) è l'unica fonte.
`shifter.json`, `trova-app.json` e `kit-di-lavoro.json` diventano file generati.

## Misure di partenza (commit 93556617)

| File | Contenuto scritto a mano | App citate |
|---|---|---|
| `shifter.json` | 103 profili, 214 coppie profilo+app, 456 evidenze, 49 nomi suggeriti | 159 su 591 |
| `kit-di-lavoro.json` | 19 kit, 121 fasi, 168 opzioni, 3 classifiche | 114 su 591 |
| `trova-app.json` | 76 domande, 133 coppie domanda+app | 125 su 591 |

513 schede hanno `alternatives` (470 nomi diversi). Per 96 delle 214 coppie di SHIFTER la scheda
non nomina il prodotto del profilo nelle sue `alternatives` (es. Drawpile sotto Photoshop).

## Dove sta cosa

1. **Una scheda dice a quali funzioni appartiene.** Nuovo campo `functions` su tutte le 591 schede,
   scritto da `tools/funzioni_catalogo.py migra` (idempotente, mai a mano), mai su `agent` né `release`:
   - `functions.compare`: `[{profile, evidence: {<feature>: {state, source, note{it,en}}}}]` (SHIFTER)
   - `functions.kit`: `[{kit, step, rank, use{it,en}, source}]` (Kit)
   - `functions.find`: `[{intent, rank, reason{it,en}, source}]` (Trova app)
2. **Le definizioni che non descrivono un'app** (prodotti a pagamento con le loro funzioni e fonti,
   nomi di kit e fasi, domande con le parole che le riconoscono, classifiche) stanno in
   `crates/core/funzioni.json`. Una scheda non può contenerle: il prodotto a pagamento non è
   nel catalogo. Nessuna app è elencata qui dentro: l'elenco delle app di una funzione si ricava
   solo dalle schede.
3. **I tre file sono generati** da `tools/funzioni_catalogo.py genera`, stessa forma di oggi
   (Rust, Tauri, MCP non cambiano). `verifica` esce con 1 se un file generato non coincide.

## Regola scritta per ogni funzione

- **Trova app** — tutte le 591 raggiungibili. Una app compare in una domanda se la sua scheda ha
  `functions.find` per quella domanda (file generato). In ogni caso la ricerca guarda anche nome e
  `alternatives` di tutte le schede (ogni parola scritta deve iniziare una parola di nome o
  alternativa), dopo le app della domanda. Così «krita» o «photoshop» trovano una app anche senza
  domanda scritta, e una domanda che risponde non nasconde l'app trovata per nome. La regola vive in `frontend/find-match.js` (funzione pura) e un test con node
  la prova su tutte le 591 schede.
- **SHIFTER** — ogni app con `alternatives` verso un prodotto proprietario *che ha un profilo*.
  Candidata del profilo P se `alternatives` nomina P (nome o alias, senza maiuscole, accenti e ™®)
  oppure se la scheda ha `functions.compare` per P. Senza evidenze le funzioni restano «non
  verificato» (nessuna evidenza inventata). Le app che nominano solo prodotti senza profilo
  (358 su 513) entrano quando quel profilo esiste: serve scriverlo con funzioni e fonti (#21).
  `suggested_software` resta una lista di definizioni, non cresce (la lista scelta di egui la usa).
- **Kit** — ogni app con un'etichetta di kit: sta nella fase indicata da `functions.kit`, ordinata
  per `rank` poi per id. Le classifiche restano in `funzioni.json` (dati di sondaggi con fonte).
- **Le mie app** — ogni app installabile sulla piattaforma. Non è un file: è l'inventario letto
  dalla macchina. Nessuna modifica in questo lavoro.

## «Confermata» (commento su #21)

Un'alternativa è confermata per una fase del Kit solo se almeno una funzione `supported` è una
delle funzioni di quella fase. Le funzioni di una fase sono in `funzioni.json`
(`steps[].phase`: profilo → funzioni); un profilo con una sola funzione la usa da solo.
`confirmed_alternatives` (la classifica «Alternative confermate») resta «almeno una funzione»:
la sua frase in app lo dice.
Le opzioni di Kit non confermate sulla fase escono dal Kit e finiscono nel conto della PR.

## Criteri di finito

1. `cargo test -p artcraft-launcher-core`: il test «ogni app in ogni funzione dove la sua regola
   la mette» è verde e diventa rosso se un file generato non coincide col catalogo.
2. Rigenerando i file dal catalogo le voci di oggi non cambiano, tranne quelle elencate nella PR
   (quante, quali, perché).
3. Il testo scritto a mano che non si ricava dal catalogo è in `functions` o in `funzioni.json`,
   nessuna riga persa: confronto prima/dopo con i numeri in PR.
4. fmt, clippy `-D warnings`, test dei crate toccati, `cargo xtask wasm`, test della app Tauri, test di `tools/`.
5. Catture lette (PNG aperto) di SHIFTER, Trova app e Kit nell'app Tauri, IT e EN, prima e dopo, sulle stesse ricerche.
6. Revisione di Claude in sessione nuova, sola lettura, incollata come commento nella PR.

## Fuori scopo

`agent` e `release` delle schede; nuove fonti per le evidenze (le 77 schede di #21 restano un altro lavoro);
`tools/aggiorna_release.py` non cambia comportamento: legge e scrive lo `shifter.json` generato
come snapshot, e una evidenza approvata si porta nella scheda con `migra`/a mano (annotato in docs).
