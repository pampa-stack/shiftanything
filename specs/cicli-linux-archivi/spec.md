# Cicli Linux degli archivi tar.gz con disposizione per app (lavoro figlio di SHIFTANYTHING - MAIN)

## Obiettivo
Portare da «non verificate» a «verificate» su Linux x64 le app del catalogo il cui `.tar.gz` non ha
`bin/<id>` (il formato che il launcher sa già installare), dichiarando per ognuna una disposizione
d'archivio (eseguibile, cartella, icona, dati dell'utente) sul modello di Umi-OCR (PR #88), con una
ricevuta per versione (regola di #104, `docs/install-sources.md`) e un ciclo vero del motore nativo:
installa la versione precedente, apri, aggiorna, apri, rimuovi. Un'app che fallisce resta non
verificata e la PR dice perché. In più si riprovano le tre escluse della #139 con una causa risolvibile.

## Misure di partenza (origin/f/pro-371-next-verification, b6951537, 29 novembre)
- Schede desktop non verificate su Linux x64: 139 su 422 (`verified-platforms.json`: 283 app).
- Con un `.tar.gz` Linux x64 in almeno 2 delle ultime 5 release stabili (`gh api repos/<r>/releases`):
  Filee, OpenRefine, Cardinal (1,1 GB), textgen, eSearch, TaskExplorer (2 release). Misura in
  `target/archivi` e in `docs/verification/cicli-linux-archivi/misura.md`.
- Fuori per motivo: Subtitle Edit e OpenUtau (solo beta/alpha), Everywhere (`.tar.zst`), Meshroom
  (nightly e 2023), PDFsam e DeepChat (ramo `f/cicli-linux-lotto-ax42`, da non toccare), SoftEther e
  Ollama (servizi senza finestra), sorgenti (GRASS, Timeshift, Back In Time, Celestia, Sonic Visualiser),
  `.app.tar.gz` di macOS e Tauri (Doop, Vibe, Clash Verge Rev, Atomic Chat, Whispering).

## Criteri di finito (per ogni app)
1. Il ciclo gira sul codice della PR: install → open → update → open → remove, con la versione prima
   e dopo letta dal rilevamento del launcher e dalla finestra o dal log dell'app.
2. SHA-256 uguale in tre fonti: `sha256sum` di un download separato, ricevuta nel codice, byte
   scaricati dal launcher (il launcher li controlla da solo).
3. Una cattura per versione, della sola finestra, su Xvfb in Linux, letta (il PNG aperto) prima del commit.
4. Dati sintetici dell'utente intatti dopo aggiornamento e rimozione (hash prima/dopo).
5. L'app entra in `verified-platforms.json` nello stesso commit della sua prova.
6. Per ogni altra piattaforma e per ogni altra app `recipe_platform_verified` e `pick_asset` non cambiano:
   matrice prima/dopo su tutte le schede e 6 piattaforme, differenze solo nelle righe Linux x64 delle app nuove.
7. Una release senza ricevuta non si installa; un file con nome, dimensione o hash diversi non passa.
8. Nessun codice nuovo in `crates/core/src/linux_lot.rs` (ramo AX42): il codice sta nei moduli
   `archivi_linux` (core) e `install/archivi_gz` (native), con ganci minimi nei file condivisi.
9. Niente immagini fatte su Mac; tag mai pushati; `5985503d…` non è antenato di HEAD prima di ogni push.
10. Alla fine: nuova edizione dell'elenco (`tools/catalogo_remoto.py build`, senza firma), `catalogo_remoto check`,
    `funzioni_catalogo verifica`, fmt, clippy `-D warnings`, `cargo test --no-fail-fast` di core e native, test di `tools`.

## Fuori scope
Provare le funzioni delle app; firmare e pubblicare l'elenco; `.tar.zst`, `.zip`, DEB e AppImage dei lotti AX42;
cambiare i cicli già fatti; installare librerie di sistema per l'utente (il launcher dice quali mancano).
