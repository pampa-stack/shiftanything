# Prova dal vivo della PR #45: aggiornamento Linux con copia di root

Eseguita il 28 novembre 2026 (UTC) in un guest Ubuntu 24.04.5 usa-e-getta sull'AX42, cancellato alla fine. Utente `qa` senza privilegi di root nella sessione grafica (Xvfb, xfwm4, agente polkit `policykit-1-gnome`), `pkexec 124-2ubuntu1.24.04.4`.

## Pacchetti

| DEB | Codice | Ruolo |
|---|---|---|
| A 0.21.1 | punta della PR `fed2407` | installato |
| B 0.21.2 | punta della PR `fed2407` | offerto dal server di prova, firmato con una chiave usa-e-getta |
| C 0.21.0 | `b1da352` (base della PR, senza correzione) | controllo |

Tutti `release`, costruiti con `DEB_PROFILE=release packaging/linux/local-deb.sh`, cambiando solo la versione in `Cargo.toml`, nelle voci del workspace di `Cargo.lock` e in `tauri.conf.json`. Hash in [builds.txt](builds.txt). Il server (`tailscale serve` sull'AX42, solo tailnet) è rimasto acceso 6 minuti, dentro uno script con `trap` ([serve.txt](serve.txt)).

## Esiti

1. **Prova positiva** (regola polkit che concede `org.freedesktop.policykit.exec` a `qa`): A → 0.21.2. pkexec esegue `/usr/bin/shiftanything --install-update-deb /tmp/.tmpyP7VsJ/shiftanything.deb 6319fdec… 0.21.2`, apt installa `/run/shiftanything-update-61lra5/shiftanything.deb`, che poi sparisce. Nessuna nota di apt su `_apt` o sandbox. [positive.txt](positive.txt) · [prima](shot-A-before.png) · [dopo](shot-A-after.png)
2. **Prova di scambio** (regola tolta, A reinstallato): con la finestra della password aperta il file in `/tmp` è stato sostituito da un DEB con `Description: SCAMBIATO` (hash `0f672df1…` invece di `6319fdec…`). Dopo la password: launcher «Aggiornamento non riuscito.», stderr `Error: "package_changed"`, installata resta 0.21.1, descrizione senza `SCAMBIATO`, nessuna cartella in `/run`, nessuna voce nuova in `/var/log/apt/history.log`. [swap.txt](swap.txt) · [finestra polkit](shot-swap-1-dialog.png) · [dopo](shot-swap-2-after.png)
3. **Prova di annullamento**: Cancel nella finestra polkit → pkexec «Request dismissed», launcher «Installazione annullata.», resta 0.21.1. [cancel.txt](cancel.txt) · [dopo](shot-cancel-1-after.png)
4. **Controllo senza la PR** (C 0.21.0): lo stesso scambio passa. La finestra chiede `/usr/bin/apt-get … /tmp/.tmprr0CN6/shiftanything.deb`, apt installa il file scambiato: installata 0.21.2 con `Description: SCAMBIATO`. Il difetto era vero. [control.txt](control.txt) · [finestra polkit](shot-ctrl-1-dialog.png) · [dopo](shot-ctrl-2-after.png)

## Note

- Nel primo tentativo della prova di scambio la password digitata con `xdotool type --window` non è arrivata alla finestra (GTK ignora gli eventi sintetici); il blocco segnato «NON VALIDO» in `swap.txt` è lo stato prima dell'autenticazione. Il secondo tentativo, con il campo attivo, è quello valido.
- Dopo la prova positiva il launcher si è riaperto da solo (processo 28195 sostituito da 28998, avviato dopo l'installazione della 0.21.2).
- Su un guest pulito `dpkg -i A.deb` si ferma per la dipendenza `libfuse2t64`; `apt-get -f install` la completa.
- La chiave di prova (ID `FD9E263BE1A918C2`) e la password di `qa` sono esistite solo nel guest, cancellato con esso.
