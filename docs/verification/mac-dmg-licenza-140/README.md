# DMG con licenza sul MacBook Pro

Prova del 13 dicembre 2026 su Apple Silicon, macOS 26.4 (25E246). I test usano un profilo temporaneo, una cartella Applications e un Cestino di prova.

## Riproduzione con i pacchetti degli autori

Su tutti e tre i file, `hdiutil imageinfo -plist` ha riportato `Software License Agreement = true`. Il testo della licenza era leggibile dalla risorsa `TEXT` di ciascun DMG. Il comando di montaggio del percorso ordinario, eseguito con stdin chiuso, ha restituito `hdiutil: attach canceled` con codice 1 in tutti e tre i casi.

| Pacchetto provato | SHA-256 del DMG |
|---|---|
| [Money Manager Ex 1.9.4](https://github.com/moneymanagerex/moneymanagerex/releases/tag/v1.9.4) | `f5eb148c931025e1e49ee3e5f82c24d9157930b2bab0c237e0e37ac5fcd5c965` |
| [PDFsam Basic 6.0.11](https://github.com/torakiki/pdfsam/releases/tag/v6.0.11) | `2c8516290cf0d3fcbaa3f55db9e40667811178c7f5f83c2869e6d594ceb036f0` |
| [UltiMaker Cura 5.14.1](https://github.com/Ultimaker/Cura/releases/tag/5.14.1) | `9c0e722f2ee3d77ceca984b39f341cc62c7284ea3ffd8836776ffdd6f034f3c5` |

Per questi tre pacchetti il ciclo di installazione, apertura e rimozione resta alla persona dopo la lettura e l'accettazione della rispettiva licenza nel launcher, come previsto dalla [PR #457](https://github.com/pampa-stack/shiftanything/pull/457).

## Prova ripetibile con il nostro DMG

La fixture compila un programma C che termina con codice 0, lo firma ad hoc e crea un DMG compresso con `hdiutil create`. Con `hdiutil udifrez` aggiunge il testo di prova e i pulsanti dell'accordo. Programma, testo e risorse della licenza sono generati dal test in `crates/native/src/install/macos_consent.rs`.

```sh
cargo test --locked -p artcraft-launcher-native --lib ordinary_dmg_requests_its_licence_and_still_checks_the_publisher
cargo test --locked -p artcraft-launcher-native --lib a_licence_is_shown_before_the_disk_image_opens_and_a_no_opens_nothing
```

- Nel percorso ordinario l'installazione restituisce la domanda con il testo atteso. Al rifiuto la cartella Applications rimane vuota. Dopo l'accettazione il montaggio riesce e la verifica dell'identità dell'autore respinge la firma ad hoc.
- Nel percorso che ammette la firma ad hoc con un secondo consenso, il test verifica il testo su due righe e il rifiuto a disco smontato. Dopo i due consensi il launcher installa il bundle e smonta il disco. Il programma parte ed esce con codice 0. La rimozione sposta il bundle nel Cestino di prova.

## Confronto sulla stessa macchina

Su `856e197df810` con il solo test di regressione aggiunto e una directory di compilazione separata, `ordinary_dmg_requests_its_licence_and_still_checks_the_publisher` è fallito con codice 101 e messaggio `couldn't open the disk image: hdiutil: attach canceled`.

Sul ramo corretto entrambi i test sopra sono passati. Sono passati anche `a_consented_app_is_not_placed_when_its_disk_image_stays_open` e `custom_bundles_are_detected_and_updates_stay_in_their_actual_location` (DMG senza licenza). Tutti e quattro sono stati eseguiti singolarmente il 13 dicembre 2026 con `HOME` e `CFFIXED_USER_HOME` temporanei.
