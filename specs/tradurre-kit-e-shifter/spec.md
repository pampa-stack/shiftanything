# Tradurre le frasi di Kit e SHIFTER (#67)

## Problema
Nei 14 cataloghi `crates/ui-egui/src/i18n/*.tsv` con `complete_menus: true` ci sono 2195 righe
(185 frasi diverse) con la traduzione uguale all'inglese: le frasi di Kit e SHIFTER, ma anche
quelle delle build di sviluppo, del collegamento agente, delle schede app e del ritorno a una
versione precedente. Il test `every_ui_literal_is_in_complete_catalogs` controlla che la riga
esista, non che sia tradotta.

## Criteri di finito
1. Ogni riga `""`, `column`, `@plural`, `@msg` o con contesto di un catalogo completo è diversa
   dall'inglese, oppure è in `KEPT_IN_ENGLISH` con lingua, frase e motivo.
2. Un test elenca come avviso (lingua e chiave) ogni riga ancora uguale all'inglese; con `SHIFT_REQUIRE_TRANSLATIONS=1` fallisce con l'elenco completo (decisione della regia: la regola 16 di AGENTS.md vale, una traduzione mancante non blocca una PR). Fallisce anche per una voce dell'elenco che non corrisponde più a una riga uguale, ma solo in quella modalità. Il comando da lanciare prima di una release è in `crates/ui-egui/src/i18n/README.md`.
3. Segnaposto `{x}` e `…` finale restano come nell'inglese (già controllati dal parser/test).
4. Tono e termini di ogni lingua restano quelli già usati nello stesso file.
5. Catture lette di Kit e SHIFTER in francese (latina), russo (cirillica) e cinese semplificato (CJK; il giapponese non si disegna su vps-builder, manca il font).
6. fmt, clippy `-D warnings`, tutti i test di ui-egui e `cargo xtask wasm` verdi.

## Fuori scope
- `it.tsv` (`complete_menus: false`, catalogo parziale).
- L'app Tauri `apps/shiftanything-tauri-proof`: mostra frasi proprie in `frontend/*.js|html`
  (doppia versione it/en dentro i file), non legge questi cataloghi. Non si tocca qui.
- Righe `@id` (chiavi di comando, non testo inglese).
