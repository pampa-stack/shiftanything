# Controllo totale Mac — 7 dicembre 2026

In corso sul Mac Pro Apple Silicon. Base: `dffcff8aac54eb16bda907fc25526b3eb3a04bb2` (main), versione 0.24.0, destinata alla verifica prima della 0.25.0.

Prove solo a testo, attraverso `orca computer`, con HOME separata dentro il worktree. Nessuna cattura Mac. Build con `CARGO_BUILD_JOBS=4`, target dentro il worktree. Soglia minima disco: 8 GiB. Prima di aprire ogni bundle: controllo Info.plist ed entitlements con il filtro dei cicli precedenti. Nessuna interazione con finestre di permesso di sistema.

| Funzione | Esito e prova |
|---|---|
| Build di main | In corso; nessun esito dichiarato |
| Catalogo | Da provare |
| Filtri e ricerca | Da provare |
| Installabili qui | Da provare |
| Installa, aggiorna, disinstalla — app 1 DMG | Da provare |
| Installa, aggiorna, disinstalla — app 2 | Da provare |
| Installa, aggiorna, disinstalla — app 3 zip | Da provare |
| Sezione AI | Da provare |
| Preferiti | Da provare |
| Impostazioni | Da provare |
| Aggiornamento del launcher | Da provare |

Conteggio iniziale da `python3 packaging/release-notes.py origin/main`: Mac 173, Linux 311, Windows 88, catalogo 618. I cicli aggiuntivi iniziano dopo il controllo delle funzioni.
