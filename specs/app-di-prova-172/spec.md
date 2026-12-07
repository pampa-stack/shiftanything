# Un'app d'esempio solo per i test al posto di MaterialCraft e MailCraft (#172)

Base: `f/pro-371-next-verification` (3433fe50, 30 nov 2026). Ticket: #172, trovato dalla PR #170 (#149) e dalla PR #163.

## Il problema, misurato
I test usano app vere come esempio: una release inventata, un file con il nome dell'app, una copia installata finta. Quando l'app vera riceve ricevute (Mac in #163, Linux in #123) o una prova nella lista verificata (#149), la regola generica non vale più per lei e i test cadono. Nella #163 il solo `tests/ui.rs` e le lingue hanno cambiato 12 file e 402 righe; `platform.rs` ha due test che rimpiazzano `photocraft` con `materialcraft` dentro una fixture (`include_str!(…photocraft-release.json).replace("photocraft", "materialcraft")`). Il codice lo dice già: `linux_receipts::EXEMPT` e `mac_receipts::EXEMPT` tengono MaterialCraft fuori dalle ricevute «perché è l'app d'esempio dei test», e `platform.rs:1260` dice che MaterialCraft e MailCraft «hanno bisogno di un'app loro».

Inventario (script sul albero della base, contando i corpi dei `#[test]` senza i commenti): 482 test nominano un'id di app vera; 61 di questi nominano MaterialCraft o MailCraft, e sono l'oggetto di questo lavoro. Gli altri usano l'app per ciò che è (ricevute, ricetta, nomi former, MSI verificati) e restano dov'erano.

## Pezzo → chi lo fa già
| Pezzo | Chi lo fa già | Nota |
|---|---|---|
| Un `CraftApp` fuori da `SUITE` e dai cataloghi | `catalog::LAUNCHER`: una `pub const` fatta con `app(…)` (`crates/core/src/catalog.rs`) | stesso modello, nessun tipo nuovo |
| Uno stelo inventato nei test | `examplecraft` in `platform.rs:2409` e in `hosted_catalog.rs:456` («ExampleCraft», `storytold/examplecraft`) | già il nome che i test si inventano; diventa la const, niente da cercare |
| Le regole che cambiano per app (ricevute, lotto, ricette) | `mac_receipts::APPS/EXEMPT`, `linux_receipts::APPS/EXEMPT`, `release.rs` (MSI, DMG qualificati, AppImage), `linux_lot`, `VERIFIED_SYSTEMS`, `verified-platforms.json`, `flathub::RECIPES` | non si toccano: l'app d'esempio non ci entra e un test lo impone |
| Guardia «un'app che prende un pacchetto mai provato deve dire perché» | `mac_receipts::no_app_verified_on_macos_takes_a_never_cycled_disk_image_without_a_reason` | modello del test di guardia nuovo |
| Le fonti di MCP, `search_apps` e pagine | `crates/core/curated.json`, letto da `tools/mcp_catalogo.py` (`CATALOG_PATH`) e da `tools/export_tauri_proof.py` (`design.APPS`) | basta un test che legge quelle fonti |
| Fixture di release vere | `crates/core/tests/fixtures/{photocraft,soundcraft,texturecraft,artcraft}-release.json` | restano per i test sulle app vere |
| Un punto d'ingresso pub per i test d'integrazione | `ui_egui::i18n::set_test_lang` (pub, chiamato da `tests/*.rs`) | modello per `LauncherUi::add_entry` |

Nessuna dipendenza nuova, nessuna repo esterna: è colla sul catalogo che esiste.

## Cosa nasce
1. `artcraft_launcher_core::catalog::EXAMPLE_APP`: `CraftApp` uguale a MaterialCraft in tutto (id `examplecraft`, nome `ExampleCraft`, ufficiale, `storytold/examplecraft`, publisher ArtCraft, `mac_team` ArtCraft, nessun nome former) tranne che non sta in `SUITE`, in `NATIVE_APPS`, in `curated.json`, in `catalog.toml` né in nessun elenco di ricevute, ricette o prove. Per lei vale la regola generica su ogni sistema, oggi e domani: nessuno le farà mai un ciclo.
2. `LauncherUi::add_entry_for_test(&mut self, app: &'static CraftApp)` (`#[doc(hidden)]`, come `visible_ids_for_test`, `begin_pin_drag_for_test`, `set_search_for_test`) (`crates/ui-egui/src/app.rs`): aggiunge una scheda che il catalogo non elenca, come `set_test_lang` serve ai test d'integrazione compilati senza `cfg(test)`. Non contiene l'app d'esempio: prende un `&'static CraftApp` qualunque.
3. `EXAMPLE_APP` esiste solo in una build di test: `#[cfg(any(test, feature = "test-support"))]`, e `CraftApp::by_id` la trova solo lì. La feature `test-support` di `core` la accendono solo i `[dev-dependencies]` di `native` e `ui-egui`. Così nessun binario la contiene, e `versions.rs`, `app.rs` (ordine delle schede) e il codice di `native` non cambiano: le finestre e i lavori che cercano l'app per id la trovano.

## Cosa cambia
4. Test di guardia in `catalog.rs` (nuovi):
   - `the_example_app_is_in_no_catalog_or_list`: non è in `SUITE`, `NATIVE_APPS`, `curated::bundled()`, `AppDetails::by_id`, `hosted_catalog::apps()`, in nessuna tabella di ricevute (`mac_receipts`, `linux_receipts`, MSI di `release.rs`, `linux_lot`), in `VERIFIED_SYSTEMS`, `flathub::RECIPES`, nel roster Nightly e nel registro `nightly-apps.json`; il suo id non compare in `catalog.toml`, `curated.json`, `verified-platforms.json`, `hosted-catalog.toml` né nei dati delle pagine (`apps/shiftanything-tauri-proof/frontend/*.js`).
   - `the_example_app_takes_a_made_up_package_through_the_generic_rule_on_every_system`: `recipe_platform_verified` vero e `reviewed_recipe_on` falso sui 9 sistemi (Mac arm64 e Intel, Windows x64 e arm64, Linux x64, arm64 e riscv64, FreeBSD x64 e arm64); un DMG universale inventato si prende su Mac, una MSI inventata su Windows, una AppImage inventata su Linux x64 e arm64, un tar.gz su Linux riscv64 e FreeBSD; `has_separate_nightly_channel` falso; `catalog.toml`, `curated.json`, `verified-platforms.json`, `hosted-catalog.toml`, `catalog-edition.json`, il registro Nightly e ogni `crates/core/*.json` non nomino l'id. Senza la regola generica (cioè il giorno in cui qualcuno la mette in un elenco) il test cade.
5. Test di guardia in `tools/tests/test_app_di_prova.py` (nuovo): importa il modulo vero `tools/mcp_catalogo.py` con un finto `mcp` in `sys.modules` (il passo `test-python` non ha il pacchetto), chiama la vera `search_apps` («ExampleCraft» → 0 risultati, scorrendo tutte le pagine) e la vera `get_app("examplecraft")` (rifiuta), e controlla che `CATALOG_PATH` sia `crates/core/curated.json`, l'unico file che il server e le pagine (`export_tauri_proof.py`) leggono.
6. Test spostati su `EXAMPLE_APP` (elenco completo con il motivo nella PR): i test del motore e delle finestre che usavano MaterialCraft o MailCraft come app qualunque, con release e copie inventate.
7. `linux_receipts::EXEMPT` e `mac_receipts::EXEMPT`: la riga di MaterialCraft non dice più «è l'app d'esempio dei test» (non è più vero), dice il fatto: il suo ciclo è passato / non è sull'elenco verificato e non ha ciclo; i test che ne dipendevano non ci sono più. `platform.rs:1260`: tolti MaterialCraft e MailCraft dal commento «hanno bisogno di un'app loro» perché l'app c'è; restano nell'elenco `SUITE_OFFERED_WITHOUT_LIST` perché il motivo è un altro (le 15 ufficiali offerte senza prova, scelta di prodotto).

## Criteri di finito
- I due test di guardia nuovi sono rossi senza `EXAMPLE_APP` (non compilano) e verdi con; il secondo è rosso se `examplecraft` entra in una qualsiasi tabella (provato mettendolo in `mac_receipts::EXEMPT` localmente).
- `grep -c materialcraft` nei test di `install.rs`, `backend.rs`, `platform.rs`, `tests/ui.rs`, `german.rs` e delle altre lingue: scende ai soli test che parlano di MaterialCraft (le sue proprietà); lo zero non è richiesto dove MaterialCraft è l'oggetto.
- Nessun test tolto: `cargo test --no-fail-fast` dei tre crate dà lo stesso numero di test della base, più i nuovi; i rossi del base restano gli stessi (`german_switches_persists_and_keeps_install_actions`, «the menu left the window»), elencati a parte.
- `cargo fmt --all --check`, `cargo clippy -p <crate> --all-targets -- -D warnings` sui crate toccati, `cargo xtask wasm` (si tocca `core` e `ui-egui`), `python3 -m unittest discover -s tools/tests`, `catalogo_remoto.py check`, `funzioni_catalogo.py verifica`, `export_tauri_proof.py` (le pagine non cambiano: nessuna scheda nuova): esiti scritti nella PR.
- Non provato a schermo: l'app d'esempio non ha scheda nel launcher vero (è il punto); provata nel banco di prova egui con `add_entry`.

## Non cambia
`catalog.toml`, `curated.json`, `verified-platforms.json`, l'elenco firmato, le pagine, `tools/mcp_catalogo.py`, `export_tauri_proof.py`: nessun file di dati si muove. Il comportamento del launcher per le app vere: identico. I test che hanno per oggetto un'app vera (ricevute di PhotoCraft in `mac_receipts`, il nome former di MailCraft in `feed.rs` e `nightly_lookup`, le MSI verificate di VectorCraft e GridCraft in `tests/ui.rs`, i cicli Nightly) restano su quell'app.

## Limiti dichiarati
- I test delle finestre che passano dalla scoperta (ricerca nel catalogo → scheda curated → «Gestisci app») restano su un'app vera: la scoperta elenca solo le schede di `curated.json` e la finestra di dettagli si apre solo per chi ha una pagina. Spostarli chiederebbe una scheda curated per l'app d'esempio, cioè di metterla nell'elenco firmato: vietato dal mandato. Sono `a_version_row_sizes_the_package_this_install_would_use` (MailCraft su Windows) e `the_install_folder_default_follows_the_package_the_backend_falls_back_to`: scritti nella PR.
- I test che usano PhotoCraft con una release con ricevuta (`reviewed_release`) restano su PhotoCraft: provano proprio la via con ricevuta.
