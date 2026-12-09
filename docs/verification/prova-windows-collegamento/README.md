# Prova dal vivo del collegamento: installa e rimuovi dal backend con un esito dell'elenco firmato

Prova del **collegamento** della #453: con un esito dell'elenco firmato (`auto-checked-platforms.json`, Windows x64: tag, file, hash, formato) un'app senza ricetta propria si installa e si rimuove **dal backend** del launcher, come fanno i tasti «Installa» e «Rimuovi». Nella VM A (Windows 11 x64) come **utente standard** `W6Std` (fuori dal gruppo Administrators; password a caso in memoria, mai scritta; `reg add HKLM` gli dà «Accesso negato»), con il verificatore [`verify_windows_standard`](../../../crates/native/examples/verify_windows_standard.rs) costruito dal commit pulito del ramo e la riga `BUILT-FROM` in ogni passo di ogni log (verificata da [`controlla-ciclo.py`](strumenti/controlla-ciclo.py): una riga per passo, uguali, come [built-from-1.txt](built-from-1.txt), nessun errore).

Il verificatore fa ciò che fa il launcher all'avvio: sceglie l'esito dell'elenco come controllo automatico della corsa (`auto_check::install`) e ne fa la ricetta (`standard::activate`); poi manda al backend `Command::Install` (con la release dell'esito nella cache, come la leggerebbe l'app) e `Command::Uninstall`, e legge cosa il backend rileva prima e dopo. Il pacchetto lo scarica il backend dall'indirizzo di GitHub e lo controlla contro l'hash dell'esito; il verificatore ne misura byte e SHA-256 mentre è lì. Nessuna app è stata aperta: non è una verifica dell'app, solo del collegamento.

Per ogni app tre passi: **a** `detect` e installa; **b** `detect` e rimuovi; **c** cerca ciò che resta.

| App (non verificata prima) | Esito dell'elenco | Installa dal backend | Rimuovi dal backend | Resti |
|---|---|---|---|---|
| Doop 0.15.2 | `SetupExe`, `doop_0.15.2_x64-setup.exe`, 4.056.288 byte, `9204924222de…fa9000` | **installato** in 31,4 s: `BEFORE none` → `AFTER version=0.15.2 source=Launcher location=…\ShiftAnything\apps\doop\doop-desktop.exe`, `VERIFIED … bytes=4056288 sha256=9204…9000`, voce `HKCU\…\Uninstall\doop` per l'utente, `uninstall.exe` nella cartella, `SCOPE_MACHINE_NEW=0` | **rimosso** in 2,1 s dal disinstallatore registrato: `AFTER none` | nessuno: cartella, voce HKCU, record del generico, processi; `SCOPE_MACHINE_NEW=0` |
| Restic Browser 0.3.3 | `PortableZip`, `Restic-Browser-v0.3.3-windows.zip`, 4.137.452 byte, `1a5315992e58…89ef` | **installato** in 3,6 s in `…\apps\restic-browser\Restic-Browser.exe`, `VERIFIED … bytes=4137452 sha256=1a53…89ef`, `SCOPE_MACHINE_NEW=0` | **rimosso** in 1,8 s: `AFTER none` | nessuno |

Log: [doop](doop/cycle.log), [restic-browser](restic-browser/cycle.log).

**Cosa non ha provato:** un MSI (non si offrono più dallo standard); nessuna finestra, nessun aggiornamento a un tag più nuovo, nessun rifiuto dal backend (i rifiuti del generico sono provati nella cartella `prova-windows-generico`). Le app provate sono due; le altre 117 del dato non sono state provate una per una (è il senso dello standard).
