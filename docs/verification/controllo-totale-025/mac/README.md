# Controllo totale Mac — 7 dicembre 2026

In corso sul Mac Pro Apple Silicon. Base: `dffcff8aac54eb16bda907fc25526b3eb3a04bb2` (main), versione 0.24.0, destinata alla verifica prima della 0.25.0.

Prove solo a testo, attraverso `orca computer`, con HOME separata dentro il worktree. Nessuna cattura Mac nel repo. Alcune catture temporanee della sola finestra sono state lette nella cache di Orca, fuori dal worktree, per compensare i pannelli omessi dall’albero AX. Build con `CARGO_BUILD_JOBS=4`, target dentro il worktree. Soglia minima disco: 8 GiB. Prima di aprire ogni bundle: controllo Info.plist ed entitlements con il filtro dei cicli precedenti. Nessuna interazione con finestre di permesso di sistema.

| Funzione | Esito e prova |
|---|---|
| Build di main | PASS — build `--locked -p shiftanything-tauri-proof`, 4 job, 2m53s; build dopo il fix AI 8s |
| Catalogo | PASS — main mostra 618 schede; profilo isolato su macOS/arm64 |
| Filtri e ricerca | PASS — ricerca AniCraft: 1 risultato; Avanzate: 260; schede/tabella commutate |
| Installabili qui | PASS — attivo: 124 schede con pacchetto disponibile; spento: 618; distinto dai 173 cicli verificati |
| Installa, aggiorna, disinstalla — AniCraft DMG | PASS — installa 0.3.0 e rimuovi dalla finestra; preparata 0.2.1 dal motore, poi Aggiorna tutte porta a 0.3.0. Ricevuta e stato `completed` verificati |
| Installa, aggiorna, disinstalla — TextureCraft DMG | Parziale — motore installa 0.6.0; Aggiorna tutte dalla finestra porta a 0.6.1. Rimozione UI completata e bundle assente; reinstallazione UI ancora da provare |
| Installa, aggiorna, disinstalla — Sloth zip | Parziale — motore installa 3.5; Aggiorna tutte dalla finestra porta a 3.6. Rimozione UI completata e bundle assente; reinstallazione UI ancora da provare; apertura esclusa per entitlement AppleEvents |
| Sezione AI | BUG corretto [#262](https://github.com/pampa-stack/shiftanything/issues/262): primo Installa con cartella vuota; dopo fix si apre la scelta. superpowers installata globale solo nella HOME temporanea: 60 record/cartelle in quattro client; pulsante diventa Gestisci |
| Preferiti | PASS parziale — AniCraft salvata, pagina Preferiti: 1; `favorites.json` conserva il dato al riavvio |
| Impostazioni | PASS — sistema macOS Arm64; lingua EN poi IT; API locale spenta, nessuna chiave letta o creata |
| Aggiornamento del launcher | Da provare |

Conteggio iniziale da `python3 packaging/release-notes.py origin/main`: Mac 173, Linux 311, Windows 88, catalogo 618. I cicli aggiuntivi iniziano dopo il controllo delle funzioni.

Alle 18:14 CET: main `792705d4` unito nel branch (`bc000497`) e build riuscita in 22s. Test Tauri: 68 passati; Python catalogo/funzioni: 47 passati; fmt e clippy Tauri passati. I 6 test Node AI sono saltati per assenza di browser utilizzabile, non passati; il MAIN li esegue separatamente. Export Doop `--catalog-only` rilanciato dalla fonte approvata: 618 app / 460 AI, nessuna differenza generata.

[Issue #265](https://github.com/pampa-stack/shiftanything/issues/265): alcuni pannelli WebKit in background mancano nell’albero AX, pur essendo presenti nei pixel della sola finestra; causa ancora da accertare. Il referto distingue la presenza visiva dall’accessibilità.

[Issue #266](https://github.com/pampa-stack/shiftanything/issues/266): due letture della finestra in background mostrano pulsanti Installa bianchi senza etichetta leggibile, mentre AX li nomina correttamente. Causa non ancora accertata; nessun fix CSS applicato senza riprodurre la causa.

Canale updater: il binario ufficiale 0.24.0, con `--check-update-channel` (senza avviare finestre), conferma `darwin-aarch64` e il manifesto GitHub ufficiale `releases/latest/download/latest.json`. La build locale senza variabili di pubblicazione risponde `channel_disabled`; non è un controllo remoto riuscito. Resta da provare il controllo reale nella 0.24.0 con HOME separata in modalità normale.
