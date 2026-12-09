# Ciclo live: jellyfin (`org.jellyfin.JellyfinServer`) — 9/10 dic 2026

Guest usa e getta: Ubuntu 24.04.5 x64 (cloud image ufficiale, SHA256 verificato),
KVM sull'AX42, 4 vCPU, 6 GB RAM, rete user-mode, utente `ubuntu` col profilo di
prova in `/home/ubuntu/cycle` (HOME/XDG isolati, Flatpak `--user` dentro il
profilo). Launcher: `flathub-cycle` (driver temporaneo su `NativeBackend` di
questo ramo, cancellato dopo la prova) + `flatpak` 1.14.6 del guest.

Id Flathub verificato (`flathub::verification::verified=true`, sito
jellyfin.org) e dello stesso progetto della scheda (`github.com/jellyfin/jellyfin`).

| Passo | Come | Esito (log) |
|---|---|---|
| Installa | `./flathub-cycle install jellyfin` | `Ok("Flathub app installed")`, commit `86a2cf8b…1ae`, `installation=user`, `origin=flathub` ([in2-jellyfin.log](in2-jellyfin.log)) |
| Firma | `ostree show --gpg-verify-remote=flathub 86a2cf8b…` | `Good signature from "Flathub Repo Signing Key <flathub@flathub.org>"` ([signature-86a2.txt](signature-86a2.txt)) |
| Solo `--user` | `flatpak --user/--system list` | app in user, system 0 righe; remote solo `flathub https://dl.flathub.org/repo/` |
| Apri | `./flathub-cycle open jellyfin` | `Launch request accepted`; `GET 127.0.0.1:8096/System/Info/Public` → Jellyfin Server 12.4.0 ([jellyfin-public.json](jellyfin-public.json), [op3-jellyfin.log](op3-jellyfin.log)) |
| Prepara update | `flatpak update --commit=9abf7a4e…` + adozione manifest (metodo lotto F: il launcher non adotta copie esterne, il record viene riallineato al commit firmato) | commit `9abf7a4e…` (firma `Good signature` verificata), status `update=true` |
| Aggiorna | `./flathub-cycle update jellyfin` | `Ok("Flathub app updated")`, `9abf7a4e…` → `86a2cf8b…` ([up-jellyfin.log](up-jellyfin.log)) |
| Riapri | `./flathub-cycle open jellyfin` | `Launch request accepted`, HTTP 200 ([op2-jellyfin.log](op2-jellyfin.log)) |
| Rimuovi | `./flathub-cycle remove jellyfin` | `Ok("Flathub app removed")`, lista user vuota, cartella dati `.var/app/org.jellyfin.JellyfinServer` conservata, status `installable=true installed=false` ([rm2-jellyfin.log](rm2-jellyfin.log), [st-jellyfin.log](st-jellyfin.log)) |

Il rifiuto intermedio (`This Flatpak is managed outside the launcher` dopo il
downgrade esterno, prima dell'adozione) è il comportamento voluto: il launcher
aggiorna/rimuove solo installazioni sue, verificate commit per commit.
