# Critica del piano (fase 4)

**Modello vero usato: Claude Sonnet 5.5 (l'autore), non una casa diversa.** Il `codex-consultant` è stato
lanciato il 29 nov 2026 e si è fermato: «piano Codex esaurito, riapre il 2026-12-03». Nessun giro
aggirato. La critica di una casa diversa resta da fare: la revisione ufficiale di fase 7 è di Claude in
sessione nuova (eccezione di Pampa del 23 nov), quindi nessun modello di un'altra famiglia vede questo lavoro.
Segnalato alla regia.

## Cosa ho rotto nel piano e cosa cambia

| # | Problema trovato | Gravità | Cosa cambia |
|---|---|---|---|
| 1 | Togliere dal Kit le opzioni non confermate sulla fase cancella il loro testo (`use`, `source`): contro «niente perso». | Alta | L'etichetta resta nella scheda (`functions.kit`); il generatore la mette nel Kit solo se confermata sulla fase. Il test dice quante restano fuori. |
| 2 | Un test che ricalcola le regole con lo stesso codice del generatore non prova niente. | Alta | Due implementazioni: Python genera, Rust (test) ricalcola dal catalogo e confronta coi file. |
| 3 | `figma_alternatives_agree…` pretende che le opzioni di Figma nel Kit siano uguali ai candidati con la funzione `migration`. Con «funzione della fase» la fase «prototipi» non è la migrazione. | Media | Il test passa a «opzioni = candidati confermati sulla fase»; le classifiche restano come sono. |
| 4 | `suggested_software` alimenta la lista scelta di egui (`crates/ui-egui/src/shifter.rs:130`): aggiungere 394 nomi senza profilo la gonfia da 152 a ~546 voci. | Media | Non cresce. Le 358 app che nominano solo prodotti senza profilo entrano quando il profilo esiste (#21). Detto in PR. |
| 5 | «Tutte le 591 raggiungibili» in Trova app non è un dato nel file. | Media | Regola in `find-match.js` (funzione pura) + test node su tutte le 591 schede; le 76 domande danno le stesse app di oggi. |
| 6 | L'ordine delle opzioni non è derivabile dal catalogo. | Media | `rank` nella scheda, spareggio per id. |
| 7 | L'app Tauri non si compila su VPS2 senza WebKitGTK `-dev`. | Media | Si riusa il sysroot utente già preparato su VPS2 (`/mnt/dati/lavori/shift-tauri-linux-gui.m0Wn3750`), un solo target, cancellato a fine lavoro; se non basta, lo dico. |
| 8 | `aggiorna_release.py` scrive evidenze nello `shifter.json` di una snapshot: il prossimo `genera` le cancellerebbe. | Media | `migra --shifter <snapshot>` porta le evidenze nelle schede; documentato in `docs/aggiornare-catalogo-shifter.md`. |
| 9 | Riscrivere `curated.json` con Python può cambiare byte che non c'entrano (ordine, spazi, escape). | Media | Prima prova: riscrivere senza modifiche deve dare lo stesso file, byte per byte; test sugli altri campi, `agent` e `release` identici. |
| 10 | `curated.json` e i tre file stanno tutti nel binario (anche wasm): i testi si duplicano (~+0,3 MB). | Bassa | Misurato in PR con `cargo xtask wasm`. |
| 11 | Le pagine HTML Tauri nascono dal Doop di Regia, non disponibile qui. | Bassa | Il tag `<script src="find-match.js">` si aggiunge a `export_tauri_proof.py` e alle 3 pagine con la stessa sostituzione; test che le pagine lo contengono. |
