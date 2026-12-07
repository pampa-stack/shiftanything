# Cicli Mac — 7 dicembre 2026

MacBook Air Apple Silicon, macOS 26.6.2, via SSH su disposizione MAIN. Nessuna immagine; finestra e processi letti a testo con AX/System Events. Base main `86a3cdc9`, motore nativo e probe [lotto-cycle.rs](../mac-testo-lotto-pro/lotto-cycle.rs). Nessun sorgente di app terze letto.

Un ciclo nuovo completo: **Mac 173 → 174**, Linux 311 e Windows 88 invariati, 618 schede. Solo SoloMD riceve ricetta Mac, ricevute dei due DMG e piattaforma verificata. Koharu, DashBeam e Doop restano escluse dalle ricette Mac e dal conteggio.

| Funzione SoloMD | Esito / ricevuta |
|---|---|
| Elenco versioni | PASS — v5.5.1 e v5.5.2 ufficiali in cache, non interrogazione live |
| Installa precedente | PASS — 5.5.1, DMG 32759373 byte; log con digest atteso, ricevuta del digest ricalcolato mancante |
| Cerca aggiornamenti normale | PASS — CheckForUpdates propone v5.5.2 senza selezionare una versione |
| Aggiorna | PASS — 5.5.2, DMG 33247652 byte; log con digest atteso, ricevuta del digest ricalcolato mancante |
| Architettura, firma, Gatekeeper | PASS prima di ogni apertura — arm64 nel bundle universale, Team 6NQM3XP5RF, notarizzata |
| Filtro permessi | PASS — Info.plist anche annidati ed entitlements: nessuna chiave bloccante |
| Apri | PASS — processo 43598 e AXWindow SoloMD letti; versione 5.5.2 |
| Permessi dopo apertura | PASS — TCC distingue sei controlli silenziosi da richieste; prompted=none; nessun clic su finestre di sistema |
| Chiudi | Provato dal trap prima della rimozione; ricevuta indiretta nel PASS finale, manca una riga esplicita con la seconda ricerca processi |
| Rimuovi | PASS — motore nativo completed, Cestino privato, dati sintetici invariati |
| Pulizia | Profilo cancellato dal trap: ricevuta indiretta nel PASS finale, manca una riga esplicita dopo la cancellazione; confronto dei nomi esterni PASS |

[Ricevuta SoloMD integrale](solomd-air-cycle.txt), [due pacchetti](solomd.tsv), [repos](repos.tsv), [script Air](run-air.sh), [helper AX](ax.swift), [filtro](permission-keys.sh). Lo script deriva dal lotto Pro: il MAIN ha assegnato l’Air inutilizzato, quindi il controllo idle è sostituito da un marcatore esplicito di autorizzazione. HOME/CFFIXED_USER_HOME, Keychain, Applications e Cestino rimangono nel worktree. Il Keychain predefinito e l’elenco dei Keychain della persona restano invariati; il loro contenuto non viene letto. Si controllano soltanto i nomi al primo livello delle cartelle personali: modifiche dentro cartelle già esistenti, LaunchServices e righe TCC non sono escluse da questo controllo.

La prima coppia PASS OFFICIAL del log verifica i metadati della cache sintetica, incluso il digest atteso; installazione e aggiornamento riportano i byte trasferiti. Il digest ricalcolato sul file scaricato non è stampato: ricevuta specifica mancante. La lettura AX dimostra una finestra, non la resa visiva né ogni funzione dell’app terza. Nessun test attribuito a immagini Air. run-air.sh è lo stato finale del lotto, non una copia identica dello script usato per SoloMD: il confronto ca6b64f6→d39a6f1e documenta l’estrazione di check_system_windows e la chiamata prima di Apri. La cronologia esatta delle altre modifiche durante i tentativi non ha una ricevuta conservata. Nessun permesso è stato accettato o rifiutato automaticamente; l’helper AX consegnato ora contiene soltanto lettura.

| App esclusa | Prova e motivo |
|---|---|
| DashBeam 0.7.2 → 0.7.3 | Installazione/aggiornamento e controlli statici riusciti; dopo Apri, finestra UserNotificationCenter. Nessun testo della richiesta conservato, quindi tipo di permesso non attribuito. App chiusa, profilo tolto, finestra scomparsa. [Ricevuta](dashbeam-air-cycle.txt), [#276](https://github.com/pampa-stack/shiftanything/issues/276). Non riaperta. |
| Koharu 0.116.3 → 0.117.0 | Installazione/aggiornamento e controlli statici riusciti; prima apertura senza finestra AX; seconda espone SecurityAgent: richiesta password del portachiavi login. Nessuna risposta né password letta. App/helper chiusi, profilo tolto; finestra di sistema rimasta aperta, segnalata al MAIN. [Ricevuta seconda prova](koharu-air-cycle-retry.txt), [#277](https://github.com/pampa-stack/shiftanything/issues/277). Finestre di sistema lasciate alla regia; nessuna nuova apertura. |

Le esclusioni non sono successi parziali presentati come cicli. Gli altri preflight statici non incrementano il conteggio.

| Ulteriore app esclusa | Prova e motivo |
|---|---|
| Doop desktop 0.15.1 → 0.15.2 | Installazione, controllo normale e aggiornamento riusciti; DMG firmati/notarizzati N29YR8ZK97, filtro pulito. Dopo Apri compare la stessa richiesta SecurityAgent del portachiavi login. Nessuna risposta, app/helper chiusi, profilo tolto. [Ricevuta](doop-air-cycle.txt), [#279](https://github.com/pampa-stack/shiftanything/issues/279). Ricetta sperimentale completamente rimossa; non contata. |

Koharu e Doop possono essere bloccate dal metodo di prova SSH/HOME privato: la richiesta non dimostra un difetto delle app. [#280](https://github.com/pampa-stack/shiftanything/issues/280) propone un portachiavi di prova creato e sbloccato, con verifica dell’uso effettivo da parte dell’app e nessun cambiamento a quello personale. Il MAIN ha fermato ulteriori aperture sull’Air per stasera. SoloMD resta l’unica nuova qualificata di questa PR. Il lavoro successivo sul metodo e le nuove prove Koharu/Doop sono separati nella PR282.

[Preflight aggiuntivi](preflight-aggiuntivi.tsv): solo metadati dei pacchetti, nessuna apertura, nessun incremento dei cicli. La ricetta Doop temporanea usava il prefisso desktop-v distinto dalla CLI; non è inclusa nel codice consegnato.

Verifiche dopo merge di origin/main `8d087c7e`: cargo fmt --all --check e clippy core --all-targets -D warnings PASS; cargo test core --no-fail-fast: 416 unitari e 2 integrazione PASS, un test feed già ignorato perché richiede un campione storyteller-web. Python catalogo/funzioni/release-notes: 48 PASS; catalogo_remoto check --release e funzioni_catalogo verifica PASS; syntax Bash PASS. [Estratti dei comandi reali](verifiche.txt). Nessuna pagina modificata in questa PR: export_tauri_proof non necessario. Cargo xtask wasm e intero workspace non eseguiti sul Mac su disposizione MAIN di limitare le compilazioni; i test browser del fix AI sono nel perimetro #260 già unito dal MAIN.

Pulizia finale (19:46 CET): cargo clean rimuove 21472 file / 9,8 GiB; tolti da elenchi scritti lo scratch .proof025 su Pro/Air, probe temporaneo e file generati ignorati. Nessun processo di app di prova né DMG montato nel worktree. Pro/Air restano sopra 8 GiB liberi; nessuna VM avviata. Restano solo codice del clone Air, referti e note locali per il MAIN; nessun profilo o pacchetto di prova.

Revisione20:20: aggiunte sotto le ricevute dei quattro controlli mancanti, eseguiti di nuovo sul ramo di questa PR; SHA e chiusura/pulizia distinguono la prova dalla ricevuta mancante. L’helper AX non contiene più pressioni, scritture, click o tasti. Nel trap legacy un cambiamento inatteso delle preferenze personali ferma il test: nessun ripristino automatico che scriva sul portachiavi reale. Per nuove prove usare il metodo della PR282.
