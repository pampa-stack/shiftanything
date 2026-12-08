# Strumento del lotto linux-f

VPS1 non ha né VM né `sudo`: l'«ospite» è una cartella in `/var/tmp/shift-linux-f.<casuale>` con gli strumenti che mancavano (flatpak 1.14.6, ostree, x11-utils e le librerie relative) presi con `apt-get download` ed estratti con `dpkg -x` (nessuna installazione di sistema); `env.sh` li mette nel `PATH`. Bubblewrap di sistema funziona senza `sudo`. Non c'è un window manager (xfwm4 chiede librerie che qui mancano): le finestre sono catturate da Xvfb senza cornice. Le catture sono la sola finestra, convertita da `xwd` con ImageMagick, di app girate su Xvfb di Linux.

- `native-cycle.rs`: la sonda, copia di quella delle [prove Flathub di novembre](../../pro-371-linux-utilities/native-cycle.rs), compilata come `crates/native/src/bin/native-cycle.rs` (`cargo build --release -p artcraft-launcher-native --locked --bin native-cycle`). Passi `install`, `external`, `update`, `open`, `remove` del `NativeBackend`.
- `ciclo-flathub.sh <id> <flatpak-id> <commit-precedente> <regex-titolo> [secondi] [tasto]`: tutto il ciclo di un'app, dentro `dbus-run-session`. Scrive `lifecycle.log`, le catture, le firme dei commit, il manifesto prima dell'aggiustamento della revisione precedente e i controlli dei dati sintetici. Il commit precedente si sceglie da `flatpak remote-info --log flathub <ref>`, dopo aver letto versione e runtime (senza fine vita).
- `EXTRA_OVERRIDE` aggiunge un'opzione di `flatpak override` (per Wireshark: `--env=SKIP_WARNING=1`).
- Il ciclo parte da un profilo vuoto: il remoto `flathub` lo aggiunge il launcher da solo.
