# Piano

## Pezzo → repo che lo fa già
Nessun pezzo nuovo da costruire: il parser dei cataloghi (`catalog.rs`) e i test di copertura
esistono già in questa repo. Nessuna dipendenza nuova.

## Passi
1. Test rosso in `i18n/tests.rs`: `complete_catalogs_translate_every_row`. Legge `LangInfo.source`
   di ogni lingua completa, salta commenti e righe `@id`, confronta fonte e traduzione grezze.
   `KEPT_IN_ENGLISH: &[(&str lingue, &str frase, &str motivo)]` con `*` = tutte le lingue.
   Fallisce anche per voci d'elenco senza riga uguale corrispondente.
2. Traduzioni: per ogni lingua si leggono prima le righe già tradotte (termini per "app",
   "install", "update", "version", "source", "catalog") e poi si sostituisce la terza colonna delle
   sole righe uguali, con uno script che riscrive riga per riga e non tocca le altre.
3. Eccezioni previste (motivo scritto): nomi di prodotto (Launcher, Craft App Suite, Discord,
   GitHub, ArtCraft, ArtCraft Launcher {version}), `{name} {version}` (nessuna parola), e parole
   che nella lingua sono davvero uguali (Status, Offline, Version in de/fr, OK in 8 lingue,
   Auto/Sources in fr, link in pl/pt-BR, Tarball in bs, ecc.).
4. Catture kittest di Kit e SHIFTER in fr, ru, ja (test nuovo in `tests/`, una lingua per processo
   non serve: la lingua viene da `Settings.language`), lette come PNG.
5. Verifica: fmt, clippy -D warnings, `cargo test -p artcraft-launcher-ui-egui`, `cargo xtask wasm`.

## Rischi
- Traduzione di 2195 righe senza revisore madrelingua: la revisione ufficiale (Claude, sessione
  nuova) legge tutte le lingue; il test garantisce solo "diverso", non "giusto".
- Testo più lungo dell'inglese (de, ru, fr) che esce dai riquadri: le catture lo controllano.
- Spazio disco: un solo `target`, cancellato a fine lavoro.
