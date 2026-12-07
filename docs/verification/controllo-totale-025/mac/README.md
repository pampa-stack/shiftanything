# Controllo totale Mac — 7 dicembre 2026

Controllo funzionale eseguito dalle 17:35 alle 19:17 CET, prima sul Pro, poi sull’Air via SSH per disposizione del MAIN. Base main `dffcff8a`, successivamente unito `792705d4`; versione 0.24.0, verifica per 0.25.0. Build locale con i fix #262 e #274.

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
| AI: skill globale e gestione | PASS — superpowers: 60 record Pro e 45 Air in profili client sintetici; Air Rimuovi per tre client porta 45→30→15→0, pulsante torna Installa |
| AI: cartella/globale | PASS dopo fix [#274](https://github.com/pampa-stack/shiftanything/issues/274): scegliendo Globale la cartella sparisce dall’AX; nuova regola CSS rispetta hidden |
| AI: installazione MCP | PASS — MCP reference servers: tre configurazioni private create, riepilogo dei file e Gestisci letti; nessun server/client eseguito |
| AI: annulla scrittura MCP | PASS — Claude Code passa da Installato a Non più presente; record poi rimosso |
| AI: rimozione MCP | PASS — tre rimozioni UI, registro finale vuoto, pulsante torna Installa |
| Preferiti | PASS — AniCraft persiste dopo riavvio Pro; TextureCraft aggiunta e tolta Air, pagina 1→0 e favorites.json vuoto |
| Impostazioni: sistema e lingua | PASS — macOS Arm64, EN poi IT |
| Impostazioni: API locale | PASS — accesa su 127.0.0.1:47615, richiesta senza chiave HTTP 401, spenta di nuovo; nessuna chiave creata o letta |
| Trova app | PASS — esempio gestore password: tre risultati, KeePassXC e due opzioni browser distinte; scheda KeePassXC aperta |
| Scheda dettagli e indietro | PASS — nome, versione, dimensioni, licenza e funzioni letti; ritorno con Indietro |
| Kit di lavoro | PASS — Designer, selezione GIMP e Rivedi installazione aprono conferma GIMP; Rifiuta impedisce l’installazione |
| SH*FTER | PASS — Photoshop, Seleziona tutte: quattro funzioni e quattro alternative, coperture 75/75/50/33% con dati mancanti distinti |
| Explain | PASS — ricerca Ackee: 1/225 pronte; scheda v3.7.1, Base e Avanzato cambiano contenuto; nessun sorgente terzo aperto |
| Prompticraft | PASS dello stato previsto — scheda ExplainCraft e attribuzione; download dichiarato non disponibile, nessuna release firmata |
| Creator e funzioni In arrivo | PASS dello stato previsto — indisponibilità dichiarata; nessun successo d’installazione attribuito |
| Aggiornamento automatico del launcher | PASS — 0.24.0 ufficiale firmata/notarizzata, HOME privata, modalità normale: «AGGIORNAMENTI CONTROLLATI · NESSUNA NOVITÀ» su darwin-aarch64 |

Le prove AI verificano scritture, ripristino e rimozione nei soli profili sintetici, non l’esecuzione di Claude Code/Codex/Cursor. Creazione di chiavi API esclusa dal vincolo sui segreti; link esterni non seguiti perché avrebbero avviato il browser personale. Non sono prove visive dell’Air.

Restano aperte [#265](https://github.com/pampa-stack/shiftanything/issues/265), omissioni nell’albero AX WebKit (la risalita dal controllo focalizzato permette le prove Air), e [#266](https://github.com/pampa-stack/shiftanything/issues/266), etichette Installa bianche in due letture della finestra Pro in background. Nessuna correzione speculativa. Il taglio dei record di Gestisci nell’helper di prova è stato eliminato e non è attribuito al prodotto.

Ricevute: [tre aggiornamenti](tre-aggiornamenti.json), [due rimozioni Pro](due-rimozioni.json), [motore Air](ui-air-motore.txt), [AI globale](ai-globale-air.txt), [MCP](ai-mcp-air.txt), [impostazioni](impostazioni-air.txt), [updater ufficiale](updater-ufficiale-air.txt). [Preflight candidati](preflight-candidati.tsv) contiene soli controlli statici: non incrementa i cicli.

Verifiche: 68 test Rust Tauri, 47 Python catalogo/funzioni, fmt e clippy Tauri passati dopo main; build del fix #274 8,59s, Node syntax e sezioni_tauri --check passati. I sei test browser Node sul Pro sono saltati, non passati; esecuzione delegata al MAIN/VPS. La compilazione dell’intero workspace è stata fermata su richiesta MAIN: nessun risultato attribuito. Export catalog-only già eseguito senza differenze.

A chiusura del controllo funzionale: Mac 173, Linux 311, Windows 88 su 618. I cicli nuovi iniziano dopo queste prove.
