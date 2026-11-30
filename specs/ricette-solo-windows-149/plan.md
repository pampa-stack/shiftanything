# Piano #149
1. Ramo `f/ricette-solo-windows-149` dal base 47a6e8f7 (già unito).
2. Test rossi prima: `no_card_offers_a_system_without_a_recipe_and_a_proof` (con le 17 eccezioni scritte) e `offered_on` per Ksnip. Verificare che falliscono col codice di oggi (elenco delle 21).
3. `platform.rs`: tabella `verified_systems(stems)` per le 21 schede + JASP, uguale alla lista verificata; sostituisce la riga di JASP; `offered_on`.
4. `ui-egui/src/curated.rs`: il tasto usa `offered_on`.
5. Aggiornare i test che affermavano il vecchio «sì» (`a_lot_appimage_app_with_a_mac_dmg...` di locally-uncensored, eventuali test del lotto Linux).
6. Provare il tasto con il banco di prova egui (kittest) se regge un'app Flathub non installata su Linux x64; altrimenti test su `offered_on`.
7. Controlli: fmt, clippy -D warnings, test dei crate toccati (`core`, `ui-egui`, `native`), `cargo xtask wasm`, `catalogo_remoto.py check`, `funzioni_catalogo.py verifica`; i fallimenti del base provati sul base.
8. Revisione GLM (`glm -p`), commento nella PR con la tabella rilievo → cosa fatto.
Rischio: gli apparecchi con app già installata non cambiano; una app dell'elenco il cui «sì» sparisce su un sistema era una scheda che non poteva installare (nessun pacchetto riconosciuto): si scrive nella PR quali 21 × quali sistemi.
Ritorno indietro: tag di rollback sul base prima del merge; la modifica è una tabella e un `||`, si toglie con un revert.
