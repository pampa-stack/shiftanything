# Prova #503: PhotoCraft 0.24.4 su Mac — 9 dicembre 2026

Il DMG ufficiale di PhotoCraft (0.24.3 e 0.24.4) porta l'attributo `com.apple.FinderInfo` su 12 file e cartelle del bundle (tra cui `Contents/MacOS`, `PhotoCraft` e `photocraft-cli`). La firma non lo sigilla ma `codesign --verify --deep --strict` lo rifiuta («resource fork, Finder information, or similar detritus not allowed»), quindi «Installa» e «Aggiorna» si fermavano prima di mettere l'app. Gli altri attributi del bundle: nessuno ([log](log/dmg-attributi.txt)).

## Cosa cambia

- `crates/native/src/install.rs`, `copy_bundle`: dopo `ditto` e prima della verifica, sulla sola copia privata si tolgono `com.apple.FinderInfo` e `com.apple.ResourceFork` (`xattr -d -r -s`: ricorsivo, un link non si segue), i file `._*` che cominciano con il numero magico AppleDouble e le cartelle `__MACOSX`. Mai altri attributi (le firme staccate dei file non Mach-O stanno in `com.apple.cs.*`). Poi la verifica Apple completa, come prima: `codesign --strict`, identità e Team, notarizzazione, `spctl`. Copia = ciò che si verifica = ciò che si installa. `copy_bundle` serve DMG, zip e app con consenso.
- `tools/lettura_statica_mac.py` (controllo automatico Mac): la firma si legge su una copia privata pulita allo stesso modo (`ditto` + stessa pulizia), non sul pacchetto aperto in sola lettura, che prima dava «firma non valida» per le stesse app. `docs/catalogo-remoto.md` lo dice.
- Test: `mac_copy_takes_off_finder_metadata_so_the_sealed_bundle_verifies` (un bundle firmato con FinderInfo e resource fork: `codesign --strict` fallisce sull'origine, passa sulla copia, l'origine non si scrive), `mac_copy_keeps_other_attributes_and_never_follows_links_out_of_the_bundle`, `finder_cleanup_removes_apple_double_files_and_macosx_folders_only` (Rust, macOS); due test Python in `tools/tests/test_controllo_automatico.py`. Il vecchio `mac_copy_preserves_resource_forks_without_accepting_their_invalid_signature` è tolto: asseriva che un resource fork restasse e facesse fallire la firma, cioè proprio il comportamento da cambiare; la prova che una firma non del Team non passa è ora nel test «still_fails_for_a_signature_that_is_not_the_teams».
- Dopo la revisione Grok: `mac_copy_with_finder_metadata_still_fails_for_a_signature_that_is_not_the_teams` (bundle firmato ad hoc con FinderInfo, `copy_app` con il Team vero del catalogo: la copia pulita passa l'integrità e si ferma al controllo «developer identity», niente nella cartella Applications), `mac_copy_with_finder_metadata_still_refuses_a_changed_sealed_file` (file sigillato cambiato: «signature integrity»), `finder_cleanup_never_follows_a_macosx_or_apple_double_link` (`__MACOSX` e `._*` che sono link verso file e cartelle veri fuori dalla copia: restano interi); il test Python ora fallisce se la pulizia tocca `_CodeSignature/CodeResources` o segue un link (provato con due mutanti). [Esito](log/test-dopo-revisione.txt): fmt, clippy, 17 test ok.
- Test ignorato `a_real_craft_disk_image_installs_through_the_production_checks`: con `CRAFT_DMG`, `CRAFT_VERSION` (e `CRAFT_OLD_DMG`, `CRAFT_OLD_VERSION` per l'aggiornamento) installa un DMG vero con le verifiche di produzione.

## Prova vera sull'Air (nessuna finestra, nessuna app avviata, /Applications non toccata)

I DMG sono scaricati in forma anonima e coincidono con il digest di GitHub ([log](log/scarichi.txt): `32b91f22…` per la 0.24.4, `d6da628a…` per la 0.24.3). Si monta con `hdiutil attach -nobrowse`.

| Prova | Esito |
|---|---|
| Codice di `main`, DMG 0.24.4, installazione di produzione ([log](log/install-reale-senza-correzione.txt)) | **fallita** con lo stesso messaggio della #503: «macOS verification did not succeed (signature integrity: …/PhotoCraft.app: resource fork, Finder information, or similar detritus not allowed — In subcomponent: …/Contents/MacOS/photocraft-cli), so the app wasn't installed». Ottenuta neutralizzando la sola pulizia nella copia di lavoro dell'Air. |
| Con la correzione, DMG 0.24.4 ([log](log/install-reale-con-correzione.txt)) | installata in 52 s, `codesign --strict` sull'app installata ok |
| Con la correzione, 0.24.3 installata e poi aggiornata alla 0.24.4 con la copia esistente ([log](log/aggiornamento-reale-0.24.3-a-0.24.4.txt)) | tutte e due le installazioni passano le verifiche di produzione; `Info.plist` dell'app installata dice 0.24.4; 79 s in tutto |
| Clone dei DMG ripulito ([log](log/dmg-attributi.txt)) | `codesign --strict` valido, attributi del Finder rimasti 0, `spctl`: Notarized Developer ID, per 0.24.3 e 0.24.4 |

Controlli sul codice (Air, sorgente dal commit di `main`): `cargo fmt --all --check`, `cargo clippy -p artcraft-launcher-native --all-targets -- -D warnings`, `cargo test -p artcraft-launcher-native --no-fail-fast` ([esito](log/test-completi.txt)): 799 passati, 1 fallito, `windows_generic::…an_nsis_setup_installs_for_the_user…` (un test Windows sul Mac: `/var` contro `/private/var`), fallimento che c'è già su `main` ([prova](log/test-nsis-su-main.txt)), segnalato in una issue a parte; Python: `test_controllo_automatico` e gli altri test dei tool toccati.

## Limiti

- La prova è sulla copia di installazione e di aggiornamento nel codice di produzione, senza la finestra del launcher (l'Air non si usa con finestre senza avviso alla regia): non è «Aggiorna» premuto dall'interfaccia. Il percorso dalla finestra arriva allo stesso `copy_bundle`.
- Le app Craft sono «provate da ricevuta» e non passano dal controllo automatico: per loro la verifica è quella del launcher, quindi coperta da `copy_bundle`; il lettore statico non le legge.
- `test_the_edition_must_be_committed_before_signing` (Python) non gira dove manca il modulo `cryptography`: errore dell'ambiente, già così prima di questo lavoro.
- Non provato: zip con `__MACOSX` reali e DMG con `._*` veri (`ditto` ripiega già i `._*` di un'immagine in attributi; il test Rust copre la rimozione).
