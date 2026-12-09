# Prova dal vivo dell'installazione generica per utente (Windows)

Prova **della funzione** `windows_generic::install` / `remove` (`crates/native/src/windows_generic.rs`), non verifica delle app: la funzione prende i dati di un pacchetto (tag, file, SHA-256, dimensione, tipo) e il file scaricato, e lo installa solo per l'utente. Nella VM A (Windows 11 x64) come **utente standard** `W5Std` (fuori dal gruppo Administrators; password a caso in memoria, mai scritta; `reg add HKLM` gli dà «Accesso negato»), con il verificatore `verify_windows_generic` costruito dal commit della PR e la riga `BUILT-FROM` in ogni passo di ogni log (verificata da [`controlla-ciclo.py`](strumenti/controlla-ciclo.py): una riga per passo, uguali, come il record [built-from-6.txt](built-from-6.txt), nessun errore). Il pacchetto è scaricato nel guest dal suo indirizzo web, confrontato con lo SHA-256 misurato sull'host, e poi dato alla funzione.

Per ogni app tre passi: **a** scarica, riconosce il tipo dal contenuto (`identify`, che per un MSI stampa anche il `PRODUCT_CODE` letto dal pacchetto) e installa; **b** rimuove; **c** cerca ciò che resta. Le istantanee di HKLM, Program Files e ProgramData sono quelle di primo livello degli strumenti di W3: **non sono la garanzia** (la garanzia è il token non elevato, vedi `docs/windows-installa-generico.md`).

**Il verificatore dei log buoni** è della build 6, commit `27221d9c`, costruito dal commit pulito della PR.

| Pacchetto (candidata non verificata) | Tipo riconosciuto dal file | Esito | Log |
|---|---|---|---|
| Goxel 0.15.1 `goxel-0.15.1-windows.zip` | zip portabile | **installato** in `%LOCALAPPDATA%\ShiftAnything\apps\goxel`, rimosso, nessun resto | [goxel](goxel/cycle.log) |
| Angry IP Scanner 3.12.2 `ipscan-3.12.2-setup.exe` | NSIS | **installato** per utente (voce `HKCU\...\Uninstall`, cartella `apps\angryip`), rimosso col disinstallatore, nessun resto | [angryip](angryip/cycle.log) |
| Nuclear 1.58.0 `Nuclear_1.58.0_x64_en-US.msi` | Windows Installer, `{26CA5B2D-…}` | **rifiutato**: il pacchetto si installa senza elevazione ma si registra per macchina; la funzione toglie **solo il prodotto del pacchetto** (`msiexec /x` col codice letto dal pacchetto, come utente), lo dice, e dopo non resta nulla | [nuclear](nuclear/cycle.log) |
| Deskflow 1.27.0 `deskflow-1.27.0-win-x64.msi` | Windows Installer, `{9E3B2247-…}` | **rifiutato**: Windows Installer esce con 1603 senza diritti di amministratore, nessun resto | [deskflow](deskflow/cycle.log) |
| GanttProject 3.4.3400 `ganttproject-3.4.3400.msi` | Windows Installer, `{327ECE02-…}` | **rifiutato**: 1603, come sopra, nessun resto | [ganttproject](ganttproject/cycle.log) |

I tre `PRODUCT_CODE` letti dal codice Rust coincidono con quelli di un lettore Python indipendente, e quello di Nuclear con la chiave che Windows ha registrato.

**Politica `AlwaysInstallElevated`:** un giro di Nuclear con la politica accesa nel guest (`HKLM\SOFTWARE\Policies\Microsoft\Windows\Installer`, valore 1; la chiave non c'era, la ho creata e poi tolta: «POLICY_OFF key_exists=False») mostra che l'MSI è rifiutato **prima di avviare `msiexec`**, con la frase della politica e nessun resto (log [nuclear-policy](nuclear-policy/cycle.log)).

**Cosa non ha provato:** un MSI che si installi davvero per utente. Dei tre MSI delle candidate provati, nessuno lo è. Quel percorso (argomenti `ALLUSERS=2 MSIINSTALLPERUSER=1`, registrazione per utente, rimozione col codice prodotto) è provato solo dai test con un sistema finto, non dal vivo.

## Cosa ha insegnato

- **Un utente standard può far registrare un MSI per macchina senza elevazione**, se il pacchetto permette l'installazione senza diritti elevati (Nuclear): il servizio di Windows Installer scrive in HKLM. `ALLUSERS=2 MSIINSTALLPERUSER=1` non basta. Il confronto prima/dopo lo vede; la prima versione si limitava a rifiutare e lasciava la registrazione, poi toglieva tutti i codici nuovi (troppo: la revisione l'ha rilevato), ora toglie solo il prodotto che il pacchetto stesso nomina. Il `msiexec /x` come amministratore del guest rispondeva 1605; come utente funziona.
- **Il lettore del ProductCode, provato su MSI veri, ha trovato un difetto**: Deskflow e GanttProject finiscono con un ultimo settore più corto di 512 byte e la prima versione del lettore li rifiutava («The package is cut short»). Corretto, con un test (`a_package_that_ends_with_a_short_last_sector_is_still_read`).
- La copia del pacchetto tenuta aperta in sola lettura (senza condivisione in scrittura né in cancellazione) non impedisce a un setup NSIS di partire né a `msiexec` di leggerla: Goxel, Angry IP Scanner e i tre MSI sono passati così.

## Cosa c'è in questa cartella

- `strumenti/`: come W3 (`w5common.ps1`, `build.sh` + `build-job.ps1` con la riga BUILT-FROM, `cycle.sh` a tre passi, `make-jobs.py`, `controlla-ciclo.py`), adattati a `verify_windows_generic`.
- `apps-config/`: i dati dei cinque pacchetti (indirizzo, SHA-256 e byte misurati sull'host).
- `built-from-1.txt` … `built-from-6.txt`: i record delle build; i log buoni sono della **build 6**.
- Giri precedenti, tenuti perché dicono cosa è cambiato; **non contano come prova**:
  - `primo-giro-job-sbagliato/` (build 1): un errore **del job** (perdeva l'output del verificatore); è lì che si è visto l'MSI di Nuclear scrivere in HKLM.
  - `giro-build-2-prima-della-revisione/` (build 2): prima delle correzioni della revisione di sicurezza.
  - `giro-build-5-prima-del-secondo-controllo/` (build 5): prima della seconda revisione (rollback controllato, politica `AlwaysInstallElevated`).
  - `giro-build-4-lettore-troppo-severo/` (build 4): dopo le correzioni, con il lettore del ProductCode che rifiutava i due MSI dall'ultimo settore corto.
