# Prova dal vivo dell'installazione generica per utente (Windows)

Prova **della funzione** `windows_generic::install` / `remove` (`crates/native/src/windows_generic.rs`), non verifica delle app: la funzione prende i dati di un pacchetto (tag, file, SHA-256, dimensione, tipo) e il file scaricato, e lo installa solo per l'utente. Nella VM A (Windows 11 x64) come **utente standard** `W5Std` (fuori dal gruppo Administrators; password a caso in memoria, mai scritta; `reg add HKLM` gli dà «Accesso negato»), con il verificatore `verify_windows_generic` costruito dal commit della PR e la riga `BUILT-FROM` in ogni passo di ogni log (verificata da [`controlla-ciclo.py`](strumenti/controlla-ciclo.py): una riga per passo, uguali, come il record [built-from-2.txt](built-from-2.txt), nessun errore). Il pacchetto è scaricato nel guest dal suo indirizzo web, confrontato con lo SHA-256 misurato sull'host, e poi dato alla funzione.

Per ogni app tre passi: **a** scarica, riconosce il tipo dal contenuto (`identify`) e installa; **b** rimuove; **c** cerca ciò che resta. Le istantanee di HKLM, Program Files e ProgramData sono quelle di primo livello degli strumenti di W3 (l'istantanea in profondità è il ticket #445, non fatta qui).

| Pacchetto (candidata non verificata) | Tipo riconosciuto dal file | Esito | Log |
|---|---|---|---|
| Goxel 0.15.1 `goxel-0.15.1-windows.zip` | zip portabile | **installato** in `%LOCALAPPDATA%\ShiftAnything\apps\goxel`, rimosso, nessun resto | [goxel](goxel/cycle.log) |
| Angry IP Scanner 3.12.2 `ipscan-3.12.2-setup.exe` | NSIS | **installato** per utente (voce `HKCU\...\Uninstall`, cartella `apps\angryip`, `uninstall.exe` dentro), rimosso col disinstallatore, nessun resto | [angryip](angryip/cycle.log) |
| Nuclear 1.58.0 `Nuclear_1.58.0_x64_en-US.msi` | Windows Installer | **rifiutato**: il pacchetto si installa senza elevazione ma si registra per macchina (`HKLM\...\Uninstall\{26CA5B2D-…}`); la funzione lo vede, lo toglie col suo codice prodotto (`msiexec /x`, come utente) e dice «wrote for the whole computer… Nothing was kept»; dopo, nessun resto | [nuclear](nuclear/cycle.log) |
| Deskflow 1.27.0 `deskflow-1.27.0-win-x64.msi` | Windows Installer | **rifiutato**: Windows Installer esce con 1603 senza diritti di amministratore, nessun resto | [deskflow](deskflow/cycle.log) |
| GanttProject 3.4.3400 `ganttproject-3.4.3400.msi` | Windows Installer | **rifiutato**: 1603, come sopra, nessun resto | [ganttproject](ganttproject/cycle.log) |

**Cosa non ha provato:** un MSI che si installi davvero per utente. Dei tre MSI delle candidate provati, nessuno lo è. Quel percorso (argomenti `ALLUSERS=2 MSIINSTALLPERUSER=1`, registrazione per utente, rimozione col codice prodotto) è provato solo dai test con un sistema finto, non dal vivo.

## Cosa ha insegnato

- **Un utente standard può far registrare un MSI per macchina senza elevazione**, se il pacchetto permette l'installazione senza diritti elevati (Nuclear, Tauri/WiX): il servizio di Windows Installer scrive in HKLM, non il processo dell'utente. `ALLUSERS=2 MSIINSTALLPERUSER=1` non basta a evitarlo. Il controllo prima/dopo delle aree di macchina lo ha visto; la prima versione del codice si limitava a rifiutare e lasciava la registrazione, la correzione la toglie col suo codice prodotto (test `an_msi_that_a_normal_user_can_install_for_the_whole_computer_is_refused_and_taken_back_by_its_product_code`). Il `msiexec /x` come amministratore del guest rispondeva 1605; come utente funziona.
- Sempre perché il controllo dell'elevazione sta nel manifest del programma (`requireAdministrator`) e non nel pacchetto MSI, un MSI «che chiede l'amministratore» si vede solo dall'uscita (1925 o 1603).

## Cosa c'è in questa cartella

- `strumenti/`: come W3 (`w5common.ps1`, `build.sh` + `build-job.ps1` con la riga BUILT-FROM, `cycle.sh` a tre passi, `make-jobs.py`, `controlla-ciclo.py`), adattati a `verify_windows_generic`.
- `apps-config/`: i dati dei cinque pacchetti (indirizzo, SHA-256 e byte misurati sull'host).
- `built-from-1.txt`, `built-from-2.txt`: i record delle due build; i log buoni sono della **build 2** (`20b6b29b`).
- `primo-giro-job-sbagliato/` (build 1): il primo giro, con un errore **del job** (la funzione che lancia il verificatore perdeva il suo output e segnava «REFUSED» ogni installazione). Resta perché è lì che si è visto l'MSI di Nuclear scrivere in HKLM; non conta come prova.
- `goxel-giro-interrotto/`: un giro di Goxel della build 2 fermato dal mio script prima del passo c (un file temporaneo mancante); rifatto per intero.
