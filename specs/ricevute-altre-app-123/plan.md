# Piano: ricevute per versione per le altre app (#123)

Spec: [spec.md](spec.md). Ramo `f/ricevute-altre-app-123` da `origin/f/pro-371-next-verification`. PR con «Refs #123».

Regole del lavoro: nessuna immagine fatta sui Mac nel repo; le catture sono solo di Linux (Xvfb nel guest), della sola finestra, lette prima del commit. Prima di ogni push `git merge-base --is-ancestor 5985503d… HEAD` deve fallire (nel repo l'oggetto non esiste: esce con 128). Niente tag, release, spese, segreti. Il guest sta in `/var/tmp/shift-ax-123-*`; le altre VM dell'AX42 non si toccano.

## Pezzi, in ordine

**A. Misurare il perimetro** (prima di scrivere codice).
- `crates/core/examples/probe123.rs`, solo locale: per ogni app del catalogo verificata su Linux x64 e su macOS arm64, una release `v9.8.7` con pacchetti dal nome convenzionale; stampa chi la accetta.
- Esito in `perimetro.md`: perimetro Linux, elenco macOS, app che restano fuori con il motivo.
- Uscita: l'elenco decide chi entra nelle ricevute e chi in `EXEMPT`.

**B. Il guest Linux.**
- Qemu 8.2.2 dai pacchetti Ubuntu (estratti, nessuna installazione di sistema), immagine Ubuntu 24.04 `noble` con firma GPG controllata, overlay qcow2, cloud-init via HTTP su loopback, utente `qa`, host `shift-launcher-qa` (il copione di #89 lo controlla), 2 vCPU, 6 GiB.
- Pacchetti: `xvfb xfwm4 xdotool x11-utils x11-apps xauth libfuse2t64 python3 dbus-x11` e le librerie grafiche per i programmi egui con rendering software.
- Uscita: `ssh qa@127.0.0.1 -p 2223` risponde e `cloud-init status` è `done`.

**C. Misurare i pacchetti sul file.**
- Per ogni coppia (penultima, ultima) di ogni app del perimetro: `curl -fsSL` del `*-linux-x86_64.AppImage` dal repository ufficiale, `stat -c %s` e `sha256sum`, confronto con il digest dell'API di GitHub e, dove la release lo pubblica, con `SHA256SUMS.txt`.
- Uscita: `docs/verification/ricevute-altre-app-123/hashes-computed.tsv` e `github-digests.tsv`; qualunque differenza ferma quell'app.

**D. Il codice.**
1. `crates/core/src/linux_receipts.rs` (nuovo): `LinuxReceipt`, `RECEIPTS`, `APPS` (id → repository), `EXEMPT` (id → motivo), `for_release(repo, tag)`.
2. `release.rs`: `linux_receipt_repo`, `reviewed_linux_receipt_asset` accanto ai gemelli macOS; `reviewed_assets` aggiunge le ricevute del file nuovo.
3. `platform.rs`: ramo `Os::Linux` in `receipted_package`; `reviewed_recipe_on(Linux)`.
4. `docs/install-sources.md`: Linux entra nella regola; chi resta fuori.
5. Test come in «Test» della spec, scritti **prima** delle ricevute, così si vede fallire la guardia di catalogo con le ricevute tolte.
- Uscita: `cargo test -p artcraft-launcher-core` verde; con la riga di una ricevuta tolta il test «accettata con ricevuta» fallisce; con `EXEMPT` svuotato la guardia fallisce.

**E. Il ciclo Linux per ogni app.**
- Strumento: `docs/verification/ricevute-altre-app-123/linux/shift123-appimage.rs` (copia di `shift89-appimage.rs` con l'elenco delle app del perimetro), compilato dal ramo con le ricevute, e `run-appimage.sh` (copia con la cartella `shift123`); copiati nel guest con `scp`.
- Metadati delle due release: `gh api repos/<repo>/releases/tags/<tag>` sull'host, passati al guest come `<app>-old.json` e `<app>-new.json` (il guest non ha quota anonima).
- Per ogni app: installa la penultima, apri (finestra visibile, cattura della sola finestra), aggiorna all'ultima, apri, rimuovi, dati sintetici conservati. Log in `linux/<app>/cycle.log`, finestre in `open-old.png` e `open-new.png` (lette una a una prima del commit).
- Se un'app non apre una finestra: resta fuori con il motivo in `EXEMPT` e senza ricevuta.
- Uscita: `PASS NATIVE APPIMAGE CYCLE <app>; DATA PRESERVED` per ogni app che entra.

**F. Elenco macOS.**
- `mac-da-fare-sull-air.tsv` e la sezione «da fare sull'Air» del README: per app, versioni, DMG, dimensione, digest, stato.
- Uscita: nessun cambio di codice per macOS.

**G. Chiusura.**
- README di `docs/verification/ricevute-altre-app-123/` con: tabella per app e sistema, cosa è provato, cosa no, i comandi per rifare il ciclo.
- Unire di nuovo `origin/f/pro-371-next-verification`, rilanciare `catalogo_remoto check`, `funzioni_catalogo verifica`, `cargo fmt --all --check`, clippy `-D warnings`, `cargo test --no-fail-fast -p core -p native -p ui-egui`, test Python e Node di `tools/`, `cargo xtask wasm` (si tocca `core`).
- Revisione: Claude in una sessione nuova, in sola lettura, sul diff; correggere o rispondere a ogni punto.
- Push a ogni commit, PR con base `f/pro-371-next-verification` e «Refs #123». Se l'hook di Linear la blocca: testo in `pr-da-aprire/`.
- `cargo clean`, spegnere e cancellare il guest e le cartelle `/var/tmp/shift-ax-123-*`, dire cosa resta.

## Rischi che cambiano il piano

- La sonda trova app sul ramo generico di cui non ci siamo accorti: entrano nell'elenco o in `EXEMPT` con il motivo, prima di scrivere ricevute.
- Il guest non regge GUI pesanti (SolidCraft 226 MB): si prova a mano un'app alla volta, se non si apre sta in `EXEMPT`.
- Una ricevuta e il suo digest non coincidono col file: l'app si ferma e si segnala, nessuna ricevuta di ripiego.
