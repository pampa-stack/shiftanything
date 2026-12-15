# Prova dal vivo della #484 con la punta `2dd4cbec` (VM A)

Punta provata: `2dd4cbec` (ramo `f/windows-profondita-445`, PR #484), **senza** modifiche mie al codice: il binario è costruito dal commit pulito (ramo `f/prova-484-build2` = `2dd4cbec`, [built-from-3.txt](built-from-3.txt), `-generic`). Build su AX42, `cargo build --release --target x86_64-pc-windows-gnu -j2` dentro `systemd-run --user --scope` e `nice -n 10`, `CARGO_TARGET_DIR` nel worktree; consegna con [strumenti/ship-build.sh](strumenti/ship-build.sh), SHA-256 controllato nel guest. Stessi casi della prova su `53592a57` ([../punta-53592a57](../punta-53592a57/README.md)).

## Limite da sapere
La console della VM è l'Administrator integrato elevato (immagine in modalità audit, vedi #493); i job girano elevati. Il launcher è girato come utente **standard `W7Std`** (creato dalla prova, tolto alla fine, `reg add HKLM` → «Accesso negato»). Dove serviva scrivere in una cartella di sistema, il job elevato ha dato a `W7Std` il permesso di scrittura sulla sola cartella del caso e poi lo ha tolto. Ogni script si ferma con `NOT_VM_A` se non è nella VM A (marcatore `C:\sq\vm-a.txt` + nome macchina) e controlla l'SHA-256 di `w7common.ps1`; la build è confrontata con `BUILT-FROM`. Nessun dialogo cliccato, nessuna password in file o argomenti.

## Esito
| Caso | Esito | Prova |
|---|---|---|
| 1a Doop (NSIS, file vero) | **accettato 4 volte su 4**, installato e tolto, nessun resto (prima: rifiutato 2 su 2 per `windows-gather.db-wal`) | [doop](doop/cycle.log), [giro2](doop-giro2/cycle.log), [3](doop-giro3/cycle.log), [4](doop-giro4/cycle.log) |
| 1b Restic Browser (zip) | accettato, installato e tolto | [restic-browser](restic-browser/cycle.log) (uno zip non passa dal confronto per macchina) |
| 1c Rumore di Windows | installatore onesto (3 s) installato e tolto **30 volte su 30** (prima: 28 su 30, i due rifiuti per `db-wal`) | [log/rumore-30-giri.log](log/rumore-30-giri.log) |
| 2 scrittura in ProgramData | rifiutato in 1 s, frase col percorso «…(c:\programdata\w7probe\dropped.txt added)… The launcher does not remove them: delete them yourself in File Explorer…»; **cartella dell'account tolta** (`ACCOUNT_FOLDER_EXISTS=False`) | [log/casi-2-3-4-5.log](log/casi-2-3-4-5.log) |
| 3 figlio staccato (stesso programma), scrive dopo 5 s | rifiutato in 6 s, frase con `child-dropped.txt added`; cartella tolta | stesso log |
| 3b il figlio è un powershell che dice dov'è | rifiutato in 8,3 s. Il figlio riferisce: `CHILD_IN_A_JOB=True`, processi del job `powershell` (il figlio) e `conhost`, **limiti del job `0x0`: nessun kill-on-close, nessun breakaway**. Il padre (setup) era già uscito: il job ha tenuto aperta l'attesa per il figlio | stesso log |
| 3c il setup prova a uscire dal job (`CREATE_BREAKAWAY_FROM_JOB`) | il sistema risponde **`Access is denied. (os error 5)`**; il figlio resta nel job, rifiutato in 8,1 s | stesso log |
| 4 l'installer lascia un'app aperta per 200 s | rifiutato dopo 124,5 s (120 s di attesa): «The installer ended but left the programs it started still running after 120 seconds… They were not stopped, and the install was taken back…». **App non uccisa**: dopo il rifiuto il processo `setup.exe` (PID 1648, `--stay 200`, proprietario `W7Std`, il padre già morto) era ancora vivo; poi l'ho fermato io, dal PID. Cartella dell'account tolta | [log/caso-4-app-lasciata-aperta.log](log/caso-4-app-lasciata-aperta.log) |
| 5 un `.exe` in una cartella «quiet» | rifiutato in 8 cartelle su 11 (WER, `Whesvc\pool_tags_summary`, `EdgeUpdate\Log`, `User Account Pictures`, `Network\Downloader`, `Search\Data`, `Diagnosis`, `USOShared`). Non provate, come prima: `AppRepository`, `Windows Defender`, `USOPrivate` e le 4 sottocartelle Defender (nemmeno l'Administrator può cambiarne i permessi: `Access is denied`) | stesso log |

Nel primo giro dei casi ([corsa1](log/casi-2-3-4-5-corsa1-powershell-senza-console.log)) il caso 3b risultò «installato» in 1,7 s: era un difetto del mio installatore di prova (il figlio powershell era avviato senza console e terminava subito), non del launcher; corretto (console nascosta) e rifatto.

## Difetti trovati (vanno anche come commento sulla PR #484)
**D3 — le copie scaricate in `staging` non si tolgono mai.** Dopo l'intera prova la cartella `…\ShiftAnything\staging` dell'account contiene **64 cartelle** `generic-<app>-<pid>-<ora>`, ognuna con il `setup.exe` o il `package.zip` scaricato (Doop 4 × 4 MB, Restic Browser 1, installatore di prova 59), dopo installazioni riuscite, rifiuti e rimozioni ([log/staging-dopo-caso-4.log](log/staging-dopo-caso-4.log)). Sono nella cartella dell'account, non nelle aree della macchina, ma crescono a ogni installazione e dopo un rifiuto «Nothing was kept» non è vero per il file scaricato.

**D4 — il rifiuto per «app lasciata aperta» non dice quale programma.** La frase («the programs it started still running… end it in Task Manager») non nomina il programma né il suo PID, e rimanda a Gestione attività senza un nome da cercare; nel caso 4 il programma era `setup.exe` dentro `staging\generic-w7hostile-…`, cioè proprio la copia di D3. Se la richiesta di MAIN era «rifiutato con il nome», il nome non c'è.

Verificato e a posto: il figlio staccato sta nel job (3b), non può uscirne (3c), l'app lasciata aperta non è uccisa (4), nessun falso rifiuto sul Search (1a, 1c), cartella dell'account tolta dopo ogni rifiuto (2, 3, 4, 5).

## Non provato
Cartelle di TrustedInstaller (caso 5); MSI; scritture di registro HKLM e file dentro cartelle già esistenti di Program Files (servono diritti che l'utente standard non ha); un'installazione con l'Administrator elevato (il launcher la rifiuta); catture di finestra (tutto è testo). Che il job del figlio sia **lo stesso** del launcher è dedotto da: il figlio è in un job che non ha né kill-on-close né breakaway (i limiti che il codice dice di impostare) e l'attesa del launcher è durata fino alla sua fine; non ho letto l'handle del job dal launcher.

## Come rifarla
`strumenti/`: `ship-build.sh`, `prep.sh` (+ `prep-job.ps1`, `hostile_setup.rs`, `child-job.ps1`), `cycle.sh` (+ `make-jobs.py`, `controlla-ciclo.py`, `apps-config/`), `cases-job.ps1` (casi 2, 3, 3b, 3c, 5), `case4-job.ps1`, `loop-job.ps1`, `run-job.sh`, `7-pulizia.ps1` (tolta la VM da utente, profili e cartelle).
