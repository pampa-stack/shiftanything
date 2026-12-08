# Setup .exe su Windows e cicli (lotto W2, 0.26)

Cicli sulla VM Windows A (Windows 11 x64, relay locale) delle app con un setup `.exe` Inno Setup o NSIS, mai verificate su Windows x64. La ricetta è in `crates/core/src/windows_setups.rs` e `crates/native/src/setup_exe.rs`; la regola in `docs/install-sources.md`.

**Esito: 7 verificate** (Windows x64 da 108 a 115). Ogni ciclo passa dal motore del launcher (`NativeBackend`, esempio `verify_windows_msi`): installa la versione precedente, apre, aggiorna, riapre, rimuove.

## Con quale utente e con quale codice

- **Utente: `W2Std`, un utente standard** (fuori dal gruppo Administrators), creato per questo lotto nella VM A. Il launcher rifiuta di far girare un setup quando il suo processo è elevato (`launcher_is_elevated`: un setup lanciato con `RunAsInvoker` eredita i diritti di chi lo lancia), quindi i cicli non possono girare da Administrator. Non ho usato `ShiftQa50`: non ho la sua password, e la sessione console è dell'Administrator, condivisa con altri lavori. La password di `W2Std` è fatta a caso in memoria alla creazione e vive solo nella memoria del processo che esegue i job (mai in un file, in un log o in una riga di comando). Il verificatore parte con l'accesso secondario (`Start-Process -Credential`), così le finestre compaiono sul desktop della console e si catturano. Ogni log riporta `STD_USER=W2Std IN_ADMINISTRATORS=False` e `STD_HKLM_WRITE … Access is denied`.
- **Codice:** build 11 del verificatore, compilata nel guest dal commit **612a512e** (ramo `f/windows-setup-w2`, con `origin/main` unito fino a e8a76c4e). I commit dopo il 612a512e toccano solo test e cataloghi (#416: campo `dirs` mancante in due test; testi tradotti) e unioni con `main`: il codice dell'installazione non cambia. Il giro completo dei controlli è stato rifatto sulla punta.
- **Cosa prova il ciclo** (stessi passi per ogni app): installa la versione precedente col motore, `launch` e cattura della finestra, aggiornamento, riapertura e cattura, rimozione. Il passo scrive `PASS <fase>`: se manca, il ciclo si ferma (un controllo aggiunto dopo che un aggiornamento di AiderDesk risultava fatto senza averlo eseguito).

| App | Versioni | Famiglia |
|---|---|---|
| [Vibe](vibe-transcribe/cycle.log) | 3.3.8 → 3.4.0 | NSIS |
| [Orca](orca/cycle.log) | 1.4.296 → 1.4.297 | NSIS |
| [Mister Download Manager](mister-download-manager/cycle.log) | 0.5.0 → 0.5.2 | Inno |
| [Super Productivity](super-productivity/cycle.log) | 20.2.0 → 20.3.2 | NSIS |
| [Joplin](joplin/cycle.log) | 3.7.22 → 3.7.24 | NSIS |
| [OpenMausBot](openmausbot/cycle.log) | 0.1.197 → 0.1.198 | NSIS |
| [Sigil](sigil/cycle.log) | 2.8.1 → 2.8.6 | Inno |

**Il digest.** Ogni pacchetto ha il digest che la pagina della release pubblica (`sha256:` nell'elenco degli asset); il verificatore lo confronta col file scaricato (`VERIFIED … bytes=… sha256=…` nei log) e le ricevute della tabella portano nome, byte e SHA-256. Le app per cui una delle due versioni non pubblica il digest non si contano (Geany 2.0.0).

**Per utente, mai per macchina.** Ogni ciclo fa uno snapshot di HKLM, Program Files, ProgramData, Menu Start di tutti e servizi prima e dopo (`SCOPE_NEW`, `SCOPE_MACHINE_NEW=0`); l'utente standard non può scrivere in HKLM. Dopo la rimozione tutto torna come prima (`UNINSTALL_ENTRIES_LEFT=0`, `INSTALL_FOLDER_LEFT=False`, `PROCESSES_LEFT=0`). La riga `SCOPE_USER_NEW=0` dopo l'installazione di Vibe e Mister Download Manager dice solo che la voce di disinstallazione dell'utente c'era già dalla prova precedente (il registro dell'utente non viene svuotato tra i cicli).

**Dati dell'app.** L'app stessa crea i suoi file aprendosi; il log elenca nome, byte e SHA-256 dopo la prima apertura, dopo l'aggiornamento e dopo la rimozione. Dove `DATA_AFTER_UPDATE_SAME=False`, la differenza è solo di ciò che mette la setup (il collegamento nel Menu Start rifatto, la copia dell'installer in `<app>-updater`): le righe esatte sono in [differenze-dati.txt](differenze-dati.txt), prese dai cicli fatti da Administrator con la stessa verifica; la prova con l'utente standard non le ha rifatte. Tra un ciclo e l'altro l'AppData dell'utente `W2Std` si svuota (`strumenti/clean-std.ps1`): Vibe scarica un modello da 1,6 GB al primo avvio e il disco della VM si era riempito. Le funzioni oltre l'apertura non sono provate.

**Catture.** Della sola finestra dell'app, fatte dal guest (`CopyFromScreen`), lette una a una prima del commit. Vibe: le due catture sono uguali (la finestra non mostra la versione: la prova è il log). Sigil e Mister Download Manager: la prima mostra un avviso dell'app stessa (versione nuova disponibile; scarico di yt-dlp). Un avviso di Windows Security (il firewall per il server di un'app) non è dell'app: il passo `Win` lo chiude senza rispondere (`SYSTEM_PROMPT_CLOSED`). Una prima prova di Mister Download Manager mostrò il rapporto di crash dell'app (OpenGL, il suo issue #404 upstream): il ciclo rifatto apre normalmente.

## Un incidente della VM (non dell'app)

Il ciclo di Orca come utente standard bloccò la VM A per oltre 85 minuti. La cattura QMP della VM ([relay-agente-crash.png](incidenti/relay-agente-crash.png)) mostra una finestra di sistema, «powershell.exe – Application Error: unknown software exception (0xe0434352)»: era il PowerShell dell'agente del relay (non il setup di Orca) a essere andato in crash, per un'eccezione .NET non gestita nel mio passo che leggeva il registro dell'utente con il provider di PowerShell su un hive scaricato. Ho chiuso la finestra con QMP, riavviato l'agente dal terminale della console con lo stesso ciclo di lettura dei job, e sostituito quella lettura con `reg.exe`. Nessun processo di Orca o del setup era rimasto vivo (elenco dei processi del guest). Orca, rifatto con il limite di 15 minuti per passo, passa.

## Provate e non contate

| App | Perché |
|---|---|
| AiderDesk | come utente standard l'aggiornamento 0.94.0 → 0.95.0 esce con codice 2 ([log](non-verificate/aiderdesk/cycle.log)); l'installazione e l'apertura passano |
| Clash Verge Rev | la setup scrive HKLM, un servizio in ProgramData e il Menu Start di tutti: per macchina |
| Xournal++ | Program Files e HKLM: per macchina |
| BleachBit | senza elevazione la setup esce con 666660 |
| ActivityWatch (tauri) | app da vassoio: nessuna finestra da catturare |
| Openscreen | finestra trasparente: la cattura mostra ciò che sta dietro ([log](non-verificate/openscreen/cycle.log)) |
| OpenHands Agent Canvas | il ciclo passa, ma la 1.49.0 si apre con un errore di avvio dei servizi ([log](non-verificate/openhands-canvas/cycle.log)) |
| Paseo, Jan | l'aggiornamento: la setup NSIS esce con codice 2 e lascia una copia a metà ([Paseo](non-verificate/paseo/cycle.log), [Jan](non-verificate/jan/cycle.log)); provati da Administrator, non rifatti |
| OpenWhispr | la finestra non si trova in questa VM ([log](non-verificate/openwhispr/cycle.log)) |
| Geany, Filee, CopyQ, Notepad Next | Geany: 2.0.0 senza digest; Filee: né Inno né NSIS; CopyQ: nessuna scheda-ricetta nel codice; Notepad Next: già provata e non verificata |

## Da dove viene il verificatore (#430)

I log di questo lotto sono antecedenti alla riga `BUILT-FROM` (il commit sta solo qui sopra). Lo strumento ora la scrive: `strumenti/build.sh <N>` rifiuta un albero con modifiche nel codice, fa l'archivio da `HEAD`, fa costruire il verificatore nel guest e scrive in `built-from-<N>.txt` il commit e lo SHA-256 del binario; `make-jobs.py` non fa job senza quel file, ogni job (a, b, c) stampa `BUILT-FROM commit=… launcher-binary-sha256=…` e si ferma se il binario non è quello costruito, e `cycle.sh` rifiuta un log senza la riga nei tre passi. Test: `tools/tests/test_cicli_windows_built_from.py`.

## Strumenti

[strumenti](strumenti): `w2common.ps1` (passi comuni: utente standard, snapshot di ambito, catture), `make-probe.py` (sonda: installa e rimuove a mano con gli stessi interruttori), `make-jobs.py`, `make-config.py`, `add-setup-app.py`, `cycle.sh` (limite di 20 minuti per passo), `clean-std.ps1`, `build-job.ps1`, configurazioni in [apps-config](apps-config).

## Limiti

La VM non ha .NET: le app che lo richiedono non si provano. La VM è condivisa con altri lavori: i job hanno il prefisso `w2-`. Il launcher 0.26.0 era installato e in primo piano durante i cicli. Una setup che ha lasciato file propri nella cartella (non registrati) fa rifiutare una nuova installazione sopra: il launcher lo dice e non cancella niente che non abbia messo.
