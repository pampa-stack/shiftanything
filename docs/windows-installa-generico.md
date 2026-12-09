# Windows: installazione generica per utente dei setup e degli zip

Un pacchetto Windows x64 che arriva **come dato** (tag, file, SHA-256, tipo dichiarato; l'elenco firmato v2) si installa solo per l'utente, senza elevazione, riconoscendone il tipo **dal contenuto** del file e non dal nome. Questo documento dice, pezzo per pezzo, chi lo fa già nel codice (e quindi si riusa) e cosa è nuovo.

## Pezzo → chi lo fa già

| Pezzo | Chi lo fa già | Qui |
|---|---|---|
| Scaricare e confrontare lo SHA-256 con quello dichiarato | `crates/native/src/downloads.rs` (scarico con digest) | riuso: la funzione generica prende il file già scaricato e **rifà l'hash** copiandolo in una cartella di lavoro (i byte controllati sono quelli eseguiti) |
| Riconoscere NSIS e Inno Setup dal file | `windows_setups::Installer::sniff` (`crates/core`) | riuso; se il file porta i segni di entrambi → rifiutato |
| Riconoscere MSI e zip dal file | niente (MSI e zip si sceglievano dall'estensione e dalla tabella) | **nuovo**: MSI = contenitore OLE con il CLSID di Windows Installer; zip = archivio che il crate `zip` legge |
| Interruttori silenziosi per utente di NSIS e Inno | `Installer::install_args` / `uninstall_args` (provati nei lotti W2 e W3 su 20 app) | riuso, con in più `/currentuser` per NSIS (ignorato dai setup che non lo conoscono) in una funzione a parte: le ricette già provate non cambiano |
| MSI per utente: `ALLUSERS=2 MSIINSTALLPERUSER=1` | `install.rs::msi_scope_arguments` | riuso; `/qn` al posto di `/passive` (nessuna finestra) |
| Non elevare: `__COMPAT_LAYER=RunAsInvoker`, rifiuto se il launcher ha un token elevato, errore 740 | `setup_exe.rs`: `launcher_is_elevated`, `run_program` | riuso (`run_program` passa da un `run_with_args` che prende gli argomenti già pronti, stessa attesa e stesso tetto di 30 minuti) |
| Rifiutare un installatore che chiede l'elevazione | solo dopo, per l'errore 740 / il codice di uscita | **nuovo**: prima di eseguire, si legge il manifest del programma (`requestedExecutionLevel`): `requireAdministrator` → rifiutato con una frase |
| Rifiutare un installatore che scrive per macchina | niente | **nuovo**: istantanea prima/dopo di HKLM Uninstall e delle cartelle di Program Files / ProgramData; ciò che compare → annullato col disinstallatore e detto |
| Cosa ha installato (cartella, versione, disinstallatore per utente) | `detect.rs::windows` legge le voci di disinstallazione per un'app nota | **nuovo**: le voci `HKCU\...\Uninstall` comparse tra prima e dopo, prese senza il nome dell'app |
| Rimozione con il disinstallatore registrato | `setup_exe::take_out` (disinstallatore noto per ricetta, attesa che i file spariscano) | riuso della logica di attesa; il disinstallatore lo dà la voce registrata, accettato solo se è un file dentro la cartella dell'app (o `msiexec /x {codice}`) |
| Estrarre uno zip con i tetti (file, byte, percorsi, link, maiuscole) | `portable.rs::extract` e `validate_directory` | riuso: stesso estrattore, in `<apps>/<id>` |
| Registro di cosa è installato | `manifest::Record` + `PackageKind` (`SetupExe`, `Msi`, `PortableZip`) | riuso per `kind`/`path`/`dirs`; disinstallatore e codice prodotto in un file a parte (`windows-generic.json`), perché `Record` non cambia |
| Versione installata | `detect::windows::executable_version_for` / `registered_version` | riuso, controllo solo se il dato porta una versione |
| `msi_session.rs` (una richiesta di permesso per un gruppo di MSI per macchina) | per macchina e con elevazione | **non si usa**: qui non si eleva mai |
| `root_record.rs` (elenco dei file di un'installazione in `/usr/local`, FreeBSD) | solo FreeBSD/Unix | **non si usa**: non c'è su Windows |
| `windows_zips.rs` (ricevute degli zip rivisti) | tabella vuota | non si usa: qui il dato viene dall'elenco firmato, non da una ricevuta del codice |

## La garanzia, e cosa è solo un rilevatore

**La garanzia che nulla si installi per tutta la macchina è il token non elevato**: il launcher rifiuta di partire con un token elevato e avvia ogni programma con `__COMPAT_LAYER=RunAsInvoker`, quindi un setup ha i diritti di chi usa il launcher e non può chiederne altri. Il confronto prima/dopo delle aree di macchina (chiavi di `HKLM\...\Uninstall`, cartelle in cima a Program Files e ProgramData) vede **solo i nomi di primo livello**: è un rilevatore dei casi comuni, per dirlo a chi usa il launcher e togliere ciò che si può, non una prova. Visto dal vivo (Nuclear): un MSI con privilegi limitati si registra per macchina anche da un utente normale, perché a scrivere è il servizio di Windows Installer. Per questo di un MSI si toglie **solo il prodotto del pacchetto**, il cui codice si legge dal pacchetto stesso (tabella `Property`), mai i codici nuovi che il sistema mostra.

**Una politica cambia cosa vuol dire «non elevato» per un MSI**: con `AlwaysInstallElevated` acceso (`HKLM` o `HKCU`, `Software\Policies\Microsoft\Windows\Installer`) Windows Installer installa ogni pacchetto con i diritti di sistema anche per un utente normale. Con la politica accesa un MSI è **rifiutato prima di avviare `msiexec`**, con una frase (conta anche se è accesa da una sola parte: Windows ne vuole due per elevare, il launcher non aspetta). Gli altri tipi non sono toccati. Il resto — cosa un servizio di Windows può fare per conto dell'utente — resta il limite dell'istantanea di primo livello (#445), non una garanzia del launcher.

**Rollback**: dopo un errore la risposta dice «Nothing was kept» solo se è stato controllato — di un MSI, con `msiexec /x` del suo ProductCode (1605, «non installato», o una rimozione riuscita); di un setup NSIS/Inno, con il suo disinstallatore (che se fallisce lo dice), nessun file rimasto in cartella e nessuna voce ancora nell'elenco dei programmi dell'utente. Altrimenti dice cosa resta e dove.

Altre garanzie, ciascuna con il suo test: il file che parte è quello controllato (copia tenuta aperta in sola lettura, senza condivisione in scrittura né in cancellazione, e SHA-256 ricontrollato dalla copia tenuta); il disinstallatore è eseguito solo se il suo percorso **reale** è dentro la cartella dell'app e nessuna cartella intermedia è un collegamento o una giunzione; una rimozione riuscita vuol dire che il programma e il disinstallatore Inno sono spariti.

## Cosa fa la funzione

`windows_generic::install(app, package, file, paths, system, accept)` (nel crate `native`; `package` = i dati dell'elenco: tag, nome del file, SHA-256, dimensione, tipo dichiarato):

1. rifiuta se il launcher ha un token elevato;
2. copia il file in una cartella di lavoro calcolando lo SHA-256, e rifiuta se non è quello dichiarato o se la dimensione non torna;
3. riconosce il tipo dal contenuto; rifiuta se è diverso da quello dichiarato, se è ambiguo o se non è NSIS, Inno, MSI o zip (WiX bundle, InstallShield, MSIX, SFX 7-Zip…, con la frase del perché);
4. rifiuta se il manifest del programma chiede l'elevazione;
5. esegue per l'utente (NSIS `/S /currentuser /D=<cartella>`, Inno `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER /DIR="<cartella>"`, MSI `msiexec /i … /qn /norestart ALLUSERS=2 MSIINSTALLPERUSER=1`, zip in `<apps>/<id>`);
6. controlla che non sia comparso nulla per macchina e che sia comparsa una voce di disinstallazione per utente; altrimenti annulla e lo dice;
7. restituisce il `Record` e salva il disinstallatore registrato; `remove` lo usa.

Ogni rifiuto è una frase per chi usa il launcher (AGENTS 15), non un codice.
