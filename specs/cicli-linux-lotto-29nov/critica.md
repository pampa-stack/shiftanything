# Critica del piano (fase 4)

**Modello vero usato: un agente Claude (`codex-consultant`) che ha letto il codice a mano.** Codex non
ha prodotto niente: limite d'uso esaurito fino al 3 dicembre 2026. Non è quindi una critica di una
casa diversa dall'autore: la regola della fase 4 non è soddisfatta e lo dico qui e nella PR.

## Punti accolti
| Gravità | Punto | Cosa cambia nel piano |
|---|---|---|
| Alta | Aggiungere un'app alle ricette AppImage fa tornare `false` a `recipe_platform_verified` su Mac e Windows (`platform.rs:765-772`), togliendo app già verificate lì (Atomic Chat, Locally Uncensored, Whispering su Windows; molte su Mac). | Le app nuove stanno in una lista a parte che per Linux x64 risponde `true` e per gli altri sistemi lascia scorrere la logica di prima. Prima e dopo: una matrice di `recipe_platform_verified` e `pick_asset` su tutto il catalogo per 6 piattaforme, confrontata riga per riga (solo le righe Linux x64 delle app nuove possono cambiare). |
| Alta | «Una riga di ricetta» è falso: import, elenco, ramo in `release_tag_version`, ricevute, test. | Ogni app ha un commit solo suo con tutte queste parti. |
| Alta | Tag non standard (`desktop-v0.15.1`, `sv_v5.2.1`, `v1.2.26.2934`, `v1.0.2` con file 1.0.0) fallirebbero in silenzio. | Un ramo per repository in `release_tag_version` e un test con i tag veri; l'app che non regge resta fuori. |
| Alta | Stato diviso tra host e contenitore. | Il profilo è una cartella nel worktree montata nel contenitore allo stesso percorso: un solo filesystem. Gli hash dei dati dell'utente si calcolano su quella cartella. |
| Alta | AppImage in Docker: FUSE e sandbox Chromium. | `APPIMAGE_EXTRACT_AND_RUN=1` (come il processo Tauri Linux) e `--no-sandbox` nei comandi di apertura, come già in `pro-371-beta-021-lot/termix/verify.rs`; si dice nel README. Provato su un'app sola prima delle altre. |
| Media | Worktree montato in scrittura nel contenitore. | Nel contenitore entra solo la cartella di lavoro dell'app, non il worktree. |
| Media | Controllo hash circolare. | L'hash si confronta con tre fonti: `sha256sum` del file, digest GitHub dell'API (dove c'è), ricevuta in `release.rs`. |
| Media | Pattern `is_none_or` fail-open a `release.rs:1281`. | Non si copia: `is_some_and` e un test negativo per ogni app. |

## Non accolto
Eseguire senza contenitore su VPS1: mancano xfwm4 e x11-utils e Bubblewrap è bloccato da AppArmor
(`kernel.apparmor_restrict_unprivileged_userns=1`); cambiare il sistema condiviso con il lavoro EE non è nel mandato.
