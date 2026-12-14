# Release 0.29.0 — pubblicata il 14 dicembre 2026 alle 00:30:54 UTC

Release: https://github.com/pampa-stack/shiftanything/releases/tag/v0.29.0 (Latest), dal commit `a6c8c14937e38707f827ebc1d05db8ca61625cd5`, 17 file. Prima della pubblicazione ho confrontato l'hash di ogni file online con `SHA256SUMS.txt` locale: tutti uguali. Dopo, i download anonimi `releases/latest/download/…` (DMG, deb, setup, `counts.json`, `latest.json`, `latest-9BEADA6A1F5971CC.json`) rispondono 200 con gli stessi byte, e `latest.json` dice 0.29.0.

## Cosa entra (decisione di Pampa del 13 dic: la 0.29 esce solo con il tasto Installa per bene)
- PR 651: la sezione App mostra solo le app con Installa per il sistema di chi guarda; le app senza pacchetto su nessun sistema passano nel feed Repo.
- PR 664, 665, 669, 670 e 667 (#661, #662): le release arrivano dal file firmato `shift-releases-v1.signed` (release `catalogo`, sequenza 2, 23.517.033 byte; `.gz` di 4.458.032 byte e indice, riscaricato solo quando cambia). Prima c'era una richiesta all'API di GitHub per app. Il file contiene anche le versioni citate dalle ricevute. `installabili.json` lo calcola un comando Rust con la stessa scelta del pacchetto del launcher: Mac 533, Linux 750, Windows 547.
- PR 673: edizione del catalogo 35 (v2 2026121302). Il catalogo firmato della stessa edizione è pubblicato nella release `catalogo` (`shift-catalog-v2.signed` sha256 `9bd3d12f…`).

## Pacchetti (SHA-256 completi in [SHA256SUMS.txt](SHA256SUMS.txt))
| File | SHA-256 | Come |
|---|---|---|
| `ShiftAnything-0.29.0-macos-arm64.dmg` | `3f278094ad4b50340f03eadcc5f12584941f8b4783eaedb9bbad99463229b326` | binario compilato sul Pro (l'Air era irraggiungibile), `packaging/macos/release-dmg.sh`: PASS, accepted, source=Notarized Developer ID |
| `ShiftAnything-0.29.0-linux-amd64.deb` | `884c90b8e7e339bff2b99f24608b70339f0a472cc0486de53e3f1abdf01f42df` | AX42, `remap-paths`, `check-embedded-catalog.py` PASS |
| `ShiftAnything-0.29.0-windows-x64-setup.exe` | `31325e37353b475cee50c14926ce362627fd0c2cf88a0833cba0745a972e59a4` | VM Windows su AX42, `release-nsis.ps1`, non firmato Authenticode; [ricevuta](windows-receipt.json) |

Aggiornamenti firmati con la chiave `9BEADA6A1F5971CC` (`package-tauri-updater.sh` con `op run --env-file`, solo riferimenti 1Password). Tutte le firme sono verificate con OpenSSL, i nomi fissi coincidono byte per byte, e il controllo dei percorsi personali e dei nomi è OK su 71 file ([signatures.txt](signatures.txt), uscita del pacchettizzatore). `latest.json` è il manifest 0.29.0 (il ponte #497 è chiuso dal 13 dic). `latest-ponte-0.26.0.json` è portato avanti uguale (sha256 `c5be9949…`). [Manifest](latest-9BEADA6A1F5971CC.json), [counts.json](counts.json), [note](release-notes.md).

## Prove dal vivo sul candidato (stesso codice dell'app)
Le ricevute sono nella PR 667:
- **Mac:** 529 schede, 0 Installa spenti, 5 app installate e rimosse, Handy aggiornata.
- **Windows:** 546 schede, 0 spenti, 5 app installate ed eliminate, KeyEcho aggiornata.
- **Linux:** 4 app installate e rimosse, 2 aggiornate.
- **Richieste all'API di GitHub all'avvio:** 6-7.

## Aggiornamento automatico 0.28.0 → 0.29.0
- **Linux** (container Ubuntu 24.04, utente non privilegiato, pkexec): un clic, riavvio da solo, `dpkg` 0.29.0. Il binario installato `1de835e5…` è uguale a quello del deb pubblicato.
- **Windows** (VM, utente standard, nessun UAC): un clic sul banner, riavvio da solo. L'exe installato `24558a1c…` è uguale a quello del setup pubblicato, e la voce di disinstallazione dell'utente dice 0.29.0.
- **Mac** (Pro arm64, macOS 26.4, profilo pulito con HOME isolata): DMG 0.28.0 pubblicato in `~/Applications`, banner «0.29.0», un clic su «Installa» e riavvio da solo dalla stessa cartella (PID 50725 → 52560). Entro 43 s la versione è 0.29.0, nessuna password né Touch ID. L'eseguibile dopo il riavvio è uguale byte per byte a quello del DMG 0.29.0 pubblicato (`9eda0a82…`).

## Da sapere
- Le note dicono «Si installano con un clic: 540 / 753 / 558» (ricette), mentre App mostra 533 / 750 / 547: il primo punto delle novità lo spiega. Allinearli è la #674.
- Il feed delle release è vicino al tetto di 24 MiB (#671). Il test `a_copy_with_the_behind_file_version_gets_no_phantom_update` è instabile (#666). Mac: installazione in `/Applications` se manca `~/Applications` (#659).
