# Nessuna cartella vuota dopo la rimozione (#354)

Prova con l'app vera: Material Maker 1.7 → 1.8 → rimozione, con i due ZIP ufficiali (SHA-256 controllati
contro la tabella del launcher), in un profilo temporaneo su Linux. Gira il codice vero del launcher
(`portable::install`, `portable::remove`); un file sintetico accanto all'app deve restare uguale.

```sh
SHIFT_MM_OLD=<material_maker_1_7_windows.zip> SHIFT_MM_NEW=<material_maker_1_8_windows.zip> \
  cargo test -p artcraft-launcher-native --lib material_maker_cycle -- --ignored --nocapture
```

- `material-maker-senza-correzione.txt`: com'era. Dopo la rimozione restano 3 cartelle (`material-maker`, `doc`, `doc/_sources`), come nel ticket.
- `material-maker-con-correzione.txt`: con la correzione. Restano 0 cartelle, 0 file; il referto nomina l'app, la versione, 1466 file e 17 cartelle (radice compresa).
- `test-rossi-portable.txt`, `test-rosso-linux.txt`: i test del primo giro. `test-rossi-revisione.txt`: 7 test del giro di revisione (cancella solo cartelle registrate, radice solo se creata dal launcher, nessun link seguito, cartelle già esistenti mai registrate) che falliscono con le correzioni tolte.

Il codice dei pacchetti portatili gira solo su Windows nel launcher: qui è compilato anche nei test su Linux
(`cfg(any(windows, test))`), così i test del ciclo corrono su ogni piattaforma.
