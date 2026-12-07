# Controllo totale Mac — 7 dicembre 2026

Controllo funzionale eseguito dalle 17:35 alle 19:13 CET, prima sul Pro, poi sull’Air via SSH per disposizione del MAIN. Base main `dffcff8a`, successivamente unito `792705d4`; versione 0.24.0, verifica per 0.25.0. Build locale con i fix #262 e #274.

HOME, configurazioni e Cestino separati dentro il worktree. Pro: `orca computer`, sole catture temporanee della finestra lette fuori repo. Air: lettura e azioni AX/System Events, nessuna immagine. Info.plist ed entitlements controllati prima di ogni apertura. Mai risposto a finestre di permesso. Build con 4 job, target nel worktree; disco sempre sopra 8 GiB.

| Funzione | Esito e prova reale |
|---|---|
| Build di main | PASS — 2m53s; dopo merge 22s; fix incrementali 8s e 8,59s |
| Catalogo | PASS — 618 schede, macOS Arm64 |
| Ricerca | PASS — AniCraft e TextureCraft: un risultato; AI superpowers e MCP reference servers trovati |
| Filtri | PASS — Avanzate: 260; reset e ritorno al catalogo; ricerca AI senza corrispondenze: messaggio vuoto |
| Installabili qui | PASS — 124 con pacchetto disponibile, 618 disattivandolo; distinto dai cicli verificati |
| Vista schede/tabella | PASS — commutate dalla finestra |
| AniCraft DMG: installa | PASS — 0.3.0 via UI, apertura automatica disattivata |
| AniCraft DMG: aggiorna | PASS — precedente 0.2.1 preparata dal motore, Aggiorna tutte UI → 0.3.0 |
| AniCraft DMG: disinstalla | PASS — UI e motore completed |
| TextureCraft DMG: installa | PASS — 0.6.1 via UI Air, approvazione e completed |
| TextureCraft DMG: aggiorna | PASS — precedente 0.6.0 preparata dal motore, Aggiorna tutte UI → 0.6.1 |
| TextureCraft DMG: apri/chiudi | PASS — Apri UI Air, processo e finestra TextureCraft AX letti, poi processo chiuso |
| TextureCraft DMG: disinstalla | PASS — conferma UI con nome app, completed; anche rimozione Pro |
| Sloth ZIP: installa | PASS — 3.6.0 via UI Air, apertura automatica disattivata, completed |
| Sloth ZIP: aggiorna | PASS — precedente 3.5 preparata dal motore, Aggiorna tutte UI → 3.6.0 |
| Sloth ZIP: disinstalla | PASS — UI e completed, sia Pro sia Air; mai aperta: entitlement AppleEvents |
| Cerca aggiornamenti delle app | PASS — dopo installazioni correnti risponde zero aggiornamenti e due app senza aggiornamenti |
| AI: catalogo e spiegazioni | PASS — 460 voci; Principiante, Intermedio, Esperto cambiano testo; ricerca superpowers |
| AI: prima installazione | PASS dopo fix [#262](https://github.com/pampa-stack/shiftanything/issues/262): progetto vuoto normalizzato a null, dialogo aperto |
| AI: skill globale e gestione | Provato, ricevuta mancante delle transizioni di rimozione — superpowers: 60 record Pro e 45 Air in profili client sintetici; Air Rimuovi per tre client porta 45→30→15→0, pulsante torna Installa |
| AI: cartella/globale | PASS dopo fix [#274](https://github.com/pampa-stack/shiftanything/issues/274): scegliendo Globale la cartella sparisce dall’AX; nuova regola CSS rispetta hidden |
| AI: installazione MCP | PASS — MCP reference servers: tre configurazioni private create, riepilogo dei file e Gestisci letti; nessun server/client eseguito |
| AI: annulla scrittura MCP | Provato, ricevuta mancante — Claude Code passa da Installato a Non più presente; record poi rimosso |
| AI: rimozione MCP | Provato, ricevuta mancante — tre rimozioni UI, registro finale vuoto, pulsante torna Installa |
| Preferiti | PASS — AniCraft persiste dopo riavvio Pro; TextureCraft aggiunta e tolta Air, pagina 1→0 e favorites.json vuoto |
| Impostazioni: sistema e lingua | PASS — macOS Arm64, EN poi IT |
| Impostazioni: API locale | Provato, ricevuta mancante della richiesta HTTP 401 — accesa su 127.0.0.1:47615, richiesta senza chiave HTTP 401, spenta di nuovo; nessuna chiave creata o letta |
| Trova app | PASS — esempio gestore password: tre risultati, KeePassXC e due opzioni browser distinte; scheda KeePassXC aperta |
| Scheda dettagli e indietro | PASS — nome, versione, dimensioni, licenza e funzioni letti; ritorno con Indietro |
| Kit di lavoro | PASS — Designer, selezione GIMP e Rivedi installazione aprono conferma GIMP; Rifiuta impedisce l’installazione |
| SH*FTER | PASS — Photoshop, Seleziona tutte: quattro funzioni e quattro alternative, coperture 75/75/50/33% con dati mancanti distinti |
| Explain | PASS — ricerca Ackee: 1/225 pronte; scheda v3.7.1, Base e Avanzato cambiano contenuto; nessun sorgente terzo aperto |
| Prompticraft | PASS dello stato previsto — scheda ExplainCraft e attribuzione; download dichiarato non disponibile, nessuna release firmata |
| Creator e funzioni In arrivo | PASS dello stato previsto — indisponibilità dichiarata; nessun successo d’installazione attribuito |
| Aggiornamento automatico del launcher | PASS per il messaggio AX; provato, ricevuta mancante del contesto firma/HOME/modalità normale della 0.24.0 ufficiale: «AGGIORNAMENTI CONTROLLATI · NESSUNA NOVITÀ» su darwin-aarch64 |

Le prove AI verificano scritture, ripristino e rimozione nei soli profili sintetici, non l’esecuzione di Claude Code/Codex/Cursor. Creazione di chiavi API esclusa dal vincolo sui segreti; link esterni non seguiti perché avrebbero avviato il browser personale. Non sono prove visive dell’Air.

Restano aperte [#265](https://github.com/pampa-stack/shiftanything/issues/265), omissioni nell’albero AX WebKit (la risalita dal controllo focalizzato permette le prove Air), e [#266](https://github.com/pampa-stack/shiftanything/issues/266), etichette Installa bianche in due letture della finestra Pro in background. Nessuna correzione speculativa. Il taglio dei record di Gestisci nell’helper di prova è stato eliminato e non è attribuito al prodotto.

Ricevute: [AniCraft installazione/rimozione UI](anicraft-ui.txt), [tre aggiornamenti](tre-aggiornamenti.json), [due rimozioni Pro](due-rimozioni.json), [motore Air](ui-air-motore.txt), [AI globale](ai-globale-air.txt), [MCP](ai-mcp-air.txt), [impostazioni](impostazioni-air.txt), [updater ufficiale](updater-ufficiale-air.txt). [Preflight candidati](preflight-candidati.tsv) contiene soli controlli statici: non incrementa i cicli.

Verifiche: [68 test Rust Tauri con i nomi effettivi](test-tauri-mac.txt), 47 Python catalogo/funzioni, fmt e clippy Tauri passati dopo main; build del fix #274 8,59s, Node syntax e sezioni_tauri --check passati. I sei test browser Node sul Pro sono saltati, non passati; esecuzione delegata al MAIN/VPS. La compilazione dell’intero workspace è stata fermata su richiesta MAIN: nessun risultato attribuito. Export catalog-only già eseguito senza differenze.

A chiusura del controllo funzionale: Mac 173, Linux 311, Windows 88 su 618. I cicli nuovi iniziano dopo queste prove.

Precisazioni delle ricevute: `due-rimozioni.json` precede la reinstallazione di AniCraft; il suo elenco residuo non descrive lo stato successivo alla rimozione finale in `anicraft-ui.txt`. I due `Error: "Desktop proof failed"` in `ui-air-motore.txt` e i due nel log AniCraft seguono la terminazione manuale del processo figlio per sostituzione build/chiusura della prova; il wrapper traduce il suo stato non riuscito in quell’errore. Nessuna uscita pulita è dimostrata da questi log. L’ultima sessione Air termina al messaggio API perché la copia del log precede la chiusura manuale del PID 30575 (19:15). Non dimostra la risposta 401 né lo spegnimento dell’API: quelle azioni restano provate senza ricevuta conservata.

La ricevuta MCP conserva lo stato installato, non le transizioni undo/rimozione. Quella dell’updater conserva il messaggio AX, non la firma o l’ambiente di avvio. Le righe corrispondenti lo dichiarano esplicitamente.

Test fuori target Mac, esclusi da cfg (non test saltati o filtrati durante l’esecuzione):

- `startup.rs::isolated_profile_arguments_are_rejected_before_creating_files` — solo Windows (ultimo anche feature windows-lifecycle)
- `startup.rs::msi_broker_requires_exact_arguments` — solo Windows (ultimo anche feature windows-lifecycle)
- `startup.rs::msi_broker_completes_without_a_desktop_launch` — solo Windows (ultimo anche feature windows-lifecycle)
- `deb.rs::a_package_swapped_before_the_copy_is_not_installed` — solo Linux
- `deb.rs::a_package_swapped_while_the_installer_runs_is_not_the_one_it_installs` — solo Linux
- `deb.rs::only_a_plain_file_is_copied` — solo Linux
- `deb.rs::a_package_that_is_not_this_release_is_not_installed` — solo Linux
- `deb.rs::a_hash_that_is_not_a_sha256_is_refused_before_anything_is_read` — solo Linux
- `deb.rs::a_failing_installer_is_an_error` — solo Linux
- `signed.rs::the_codes_of_the_root_half_reach_the_interface_as_different_errors` — solo Linux
- `signed.rs::the_interface_explains_in_both_languages_the_errors_the_root_half_and_the_download_can_report` — solo Linux
- `main.rs::a_package_that_does_not_match_the_signed_hash_exits_with_its_own_code` — solo Linux
