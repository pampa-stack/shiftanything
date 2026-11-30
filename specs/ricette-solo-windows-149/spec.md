# Altre app con ricetta solo Windows si offrono anche su Mac e Linux (#149)

Base: `f/pro-371-next-verification` (47a6e8f7, 29 nov 2026). Stesso disegno della PR #152 (JASP, già unita).

## Pezzo → repo/strumento che lo fa già
| Pezzo | Chi lo fa già | Nota |
|---|---|---|
| Cosa è stato provato per sistema | `apps/shiftanything-tauri-proof/verified-platforms.json` (nostro, firmato nell'edizione del catalogo) | fonte unica della prova; nessuna repo nuova |
| Rotta Flathub su Linux x64 | `flathub::supported` (`crates/core/src/flathub.rs`) | già esiste |
| Gate per sistema | `recipe_platform_verified` (`crates/core/src/platform.rs`), schema #126/#152 | si estende, niente rifacimento |
| Scorrere il catalogo | `crates/core/examples/recipe_matrix.rs` + test Rust sul catalogo | il controllo nuovo è un test, nessuno script a parte |

Nessuna dipendenza nuova.

## Misura di partenza (script che scorre `NATIVE_APPS` × 4 sistemi × 2 architetture)
Una scheda «offre» un sistema se `recipe_platform_verified` dà `true`. «Prova» = il sistema è nella lista verificata (`verified-platforms.json`) o la rotta Flathub lo copre. Sulla base 47a6e8f7 lo script trova 38 schede di `NATIVE_APPS` che offrono almeno un sistema senza prova (JASP, già corretta dalla #152, non c'è più).
- 21 schede con lo stesso difetto del ticket (ricetta in uno o due sistemi, offerta anche altrove): atomic-chat, pdfsam-basic, qownnotes, drawpile, flameshot, nomacs, qalculate, pdfarranger, screentogif, locally-uncensored (elenco del revisore, tutte confermate), più quelle che lo script ha trovato in più: solidcraft, codenomad, chainner, rescuezilla (ricetta solo Linux x64) e le 5 del lotto AppImage con ricetta Mac ma non Windows (karing, aiderdesk, openclaw, localai, openmausbot), ruffle e sigil (ricetta Mac).
- Altre 17, tenute come eccezioni scritte nel test: le 15 app ufficiali della suite Craft (photocraft … texturecraft), offerte su Mac Intel, Linux arm64 e FreeBSD senza prova (togliere sistemi a chi li usa oggi è una scelta di prodotto, non una correzione: va a Pampa), e materialcraft e mailcraft, le app di esempio che i test del motore e delle finestre usano per release mai provate (`linux_receipts::EXEMPT`, `tests/ui.rs`): da cambiare con un'app dedicata ai test, ticket da aprire.

## Cosa cambia
1. `recipe_platform_verified`: per le app dell'elenco sopra il «sì» coincide con la lista verificata (tabella per id: Windows x64, Mac arm64, Linux x64 secondo il caso). JASP entra nella stessa tabella al posto della sua riga.
2. Il sospetto collegato: `crates/ui-egui/src/curated.rs` (~369) mostra «Recipe to integrate» disabilitato per un'app non installata quando `recipe_platform_verified` è falso, senza guardare Flathub. 65 schede hanno la rotta Flathub su Linux x64 e `recipe_platform_verified` dice no (Ksnip, Frescobaldi, PDF4QT, Mumble, Logseq e altre). Una funzione nuova `offered_on(id, stems, platform)` = ricetta verificata **oppure** rotta Flathub, usata dal tasto.
3. Test nuovo `no_card_offers_a_system_without_a_recipe_and_a_proof`: scorre il catalogo, fallisce se una scheda offre un sistema senza prova, con eccezioni scritte (le 17 sopra) che il test stesso obbliga a restare vere (se una eccezione non serve più, il test fallisce: la lista può solo accorciarsi).
4. Test per le app corrette: «sì» uguale alla lista, come il test di JASP.

## Criteri di finito
- Lo script/test elenca 0 schede fuori dalle eccezioni scritte; senza il fix fallisce con l'elenco delle 21.
- Il test di `offered_on`: ogni scheda con rotta Flathub è offerta su Linux x64 e, per gli altri sistemi, vale come prima; senza `offered_on` fallisce.
- Non provato a schermo: il tasto egui con un'app Flathub non installata (il banco di prova non ha voci Flathub); è provato il gate che il tasto chiama.
- Limiti dichiarati: `offered_on` guarda `flathub::supported` per id, senza il canale Stable che guarda `routes_to_flathub`; Tauri (`session.rs`) continua a usare il gate senza Flathub.
- `fmt`, `clippy -D warnings`, `cargo test -p artcraft-launcher-core -p artcraft-launcher-ui-egui -p artcraft-launcher-native --no-fail-fast`, `cargo xtask wasm`: esiti scritti; fallimenti già presenti sul base elencati a parte e provati sul base.

## Non cambia
Le app già installate (il tasto guarda solo le non installate); le installazioni da Flathub (le decide `routes_to_flathub`); `verified-platforms.json`.
