# Ciclo live: speech-note (`net.mkiol.SpeechNote`) — 9/10 dic 2026

Guest usa e getta: Ubuntu 24.04.5 x64 (cloud image ufficiale, SHA256 verificato),
KVM sull'AX42, 4 vCPU, 6 GB RAM, rete user-mode, utente `ubuntu` col profilo di
prova in `/home/ubuntu/cycle` (HOME/XDG isolati, Flatpak `--user` dentro il
profilo). Launcher: `flathub-cycle` (driver temporaneo su `NativeBackend` di
questo ramo, cancellato dopo la prova) + `flatpak` 1.14.6 del guest, Xvfb `:99`
per la finestra.

Id Flathub verificato (`flathub::verification::verified=true`, sito mkiol.net)
e dello stesso progetto della scheda (`github.com/mkiol/dsnote`).

| Passo | Come | Esito (log) |
|---|---|---|
| Primo tentativo | `./flathub-cycle install speech-note` su disco da 8 GB | rifiuto onesto per spazio (`Delta requires 3.9 GB free space, but only 1.1 GB available`, perso col reboot del guest per ingrandire il disco); disco ingrandito a 31 GB |
| Installa | `./flathub-cycle install speech-note` | `Ok("Flathub app installed")`, versione 4.8.4, commit `00253bfe…`, `installation=user` ([in-speech2.log](in-speech2.log)) |
| Apri | `./flathub-cycle open speech-note` sotto Xvfb | `Launch request accepted`; finestra `Speech Note` (`dsnote`) 768x480 ([op-speech.log](op-speech.log)) |
| Prepara update | `flatpak update --commit=c0609db0…` (4.8.3, firmato) + adozione manifest (stesso metodo del ciclo jellyfin: il launcher non adotta copie esterne) | status `update=true` ([manifest-before-speech.json](manifest-before-speech.json)) |
| Aggiorna | `./flathub-cycle update speech-note` | `Ok("Flathub app updated")`, `c0609db0…` → `00253bfe…`, versione 4.8.4 ([up-speech.log](up-speech.log)) |
| Riapri | `./flathub-cycle open speech-note` | `Launch request accepted`, finestra 768x480 ([op2-speech.log](op2-speech.log)) |
| Rimuovi | `./flathub-cycle remove speech-note` | `Ok("Flathub app removed")`, lista user vuota, cartella dati `.var/app/net.mkiol.SpeechNote` conservata, status `installable=true installed=false` ([rm-speech.log](rm-speech.log), [st-speech.log](st-speech.log)) |

Nota: il lotto F aveva escluso Speech Note per il runtime KDE 5.15 a fine vita.
In questo guest l'installazione e l'apertura riescono (il remoto serve ancora un
runtime che l'app accetta: avviso `org.freedesktop.Platform 24.08 ... no longer
receiving fixes` solo informativo nel downgrade); resta un'app da tenere d'occhio
se Flathub rimuove il runtime.
