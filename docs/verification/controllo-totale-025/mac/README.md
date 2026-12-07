# Controllo totale Mac — 7 dicembre 2026

In corso sul Mac Pro Apple Silicon. Base: `dffcff8aac54eb16bda907fc25526b3eb3a04bb2` (main), versione 0.24.0, destinata alla verifica prima della 0.25.0.

Prove solo a testo, attraverso `orca computer`, con HOME separata dentro il worktree. Nessuna cattura Mac nel repo. Alcune catture temporanee della sola finestra sono state lette nella cache di Orca, fuori dal worktree, per compensare i pannelli omessi dall’albero AX. Build con `CARGO_BUILD_JOBS=4`, target dentro il worktree. Soglia minima disco: 8 GiB. Prima di aprire ogni bundle: controllo Info.plist ed entitlements con il filtro dei cicli precedenti. Nessuna interazione con finestre di permesso di sistema.

| Funzione | Esito e prova |
|---|---|
| Build di main | PASS — build `--locked -p shiftanything-tauri-proof`, 4 job, 2m53s; build dopo il fix AI 8s |
| Catalogo | PASS — main mostra 618 schede; profilo isolato su macOS/arm64 |
| Filtri e ricerca | PASS — ricerca AniCraft: 1 risultato; Avanzate: 260; schede/tabella commutate |
| Installabili qui | PASS — attivo: 124 schede con pacchetto disponibile; spento: 618; distinto dai 173 cicli verificati |
| Installa, aggiorna, disinstalla — app 1 DMG | Da provare |
| Installa, aggiorna, disinstalla — app 2 | Da provare |
| Installa, aggiorna, disinstalla — app 3 zip | Da provare |
| Sezione AI | BUG corretto [#262](https://github.com/pampa-stack/shiftanything/issues/262): primo Installa con cartella vuota; dopo fix si apre la scelta. superpowers installata globale solo nella HOME temporanea: 60 record/cartelle in quattro client; pulsante diventa Gestisci |
| Preferiti | PASS parziale — AniCraft salvata, pagina Preferiti: 1; `favorites.json` conserva il dato al riavvio |
| Impostazioni | PASS — sistema macOS Arm64; lingua EN poi IT; API locale spenta, nessuna chiave letta o creata |
| Aggiornamento del launcher | Da provare |

Conteggio iniziale da `python3 packaging/release-notes.py origin/main`: Mac 173, Linux 311, Windows 88, catalogo 618. I cicli aggiuntivi iniziano dopo il controllo delle funzioni.
