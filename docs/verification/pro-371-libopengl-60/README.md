# OrcaSlicer senza libopengl0 e avvisi di avvio su Linux (#60)

Prove del 29 novembre 2026 sul ramo `f/orcaslicer-libopengl-60`, nel guest Ubuntu 24.04 x64 dell'AX42. La finestra Tauri di Sh\*ftAnything (build di debug di questo ramo) gira nell'avvio normale, con `HOME` in una cartella usa e getta, sotto Xvfb 1440×900 con xfwm4. Lo script è [live.sh](live.sh). Ogni PNG qui sotto è stato aperto e letto.

OrcaSlicer 2.5.3 e LocalSend 1.19.0 sono stati installati dal pulsante Installa della finestra, con conferma. libopengl0 era entrata nel guest con le dipendenze di compilazione: per il caso 1 è stata tolta con `dpkg -r --force-depends` e rimessa per i casi 2-4.

## Casi

| Caso | Cosa si vede | Esito registrato ([native-results.log](native-results.log)) |
|---|---|---|
| 1. OrcaSlicer senza libopengl0, italiano | Sotto Apri: [«Si è chiusa subito dopo l'avvio.»](it-card-closed-at-startup.png). In fondo alla scheda, dopo i requisiti nuovi: [messaggio completo con le 3 righe di OrcaSlicer](it-detail-full-message.png). In Le mie app: [stesso messaggio](it-my-apps-message.png). | `failed: Couldn't open OrcaSlicer: it closed right after it started (exit code 1). It said: …libopengl0…libglvnd`, circa 2 secondi dopo Approva |
| 1 bis. Stesso caso in inglese | [«It closed right after starting (exit code 1). The app said: …»](en-my-apps-message.png) | uguale |
| 2. OrcaSlicer con libopengl0 | [La finestra di OrcaSlicer si apre](it-with-libopengl0-opens.png) (prima il suo dialogo dei certificati, come nella PR #59); nessun avviso | `completed: Launch request accepted` dopo 5 secondi |
| 3. Launcher chiuso con OrcaSlicer aperta | Chiusa la finestra del launcher, [OrcaSlicer resta](launcher-closed-orca-alive.png); dopo Yes nel suo dialogo [carica la finestra principale](launcher-closed-orca-working.png) e continua a scrivere nel log (797 byte) per 60 secondi | processo di OrcaSlicer e relay vivi, nello stesso gruppo di processi |
| 4. App normale che resta aperta (LocalSend) | [Nessun avviso sotto Apri](en-localsend-no-alarm.png), [finestra di LocalSend aperta](en-localsend-window.png) | `completed: Launch request accepted` |

Le righe `NATIVE` sono quelle che la finestra salva nei risultati, gli stessi che l'interfaccia per agenti (MCP) legge: prima di questa modifica il caso 1 restituiva `completed: Launch request accepted`.

Processi del caso 3, prima e dopo la chiusura del launcher (`ps -eo pid,ppid,pgid,args`):

```
129910  129415  129910 /bin/sh -c dd bs=4096 count="$1" iflag=count_bytes status=none; exec cat > /dev/null sh 65536
129911  129415  129910 …/OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.3.AppImage --appimage-extract-and-run
129914  129911  129910 /tmp/appimage_extracted_…/bin/orca-slicer
# launcher chiuso
129910       1  129910 /bin/sh -c dd bs=4096 …
129914  129911  129910 /tmp/appimage_extracted_…/bin/orca-slicer
```

## Dopo la revisione

Il relay ora tiene anche la coda dell'output (ultimi 16 KiB in `<app>.end.log`, scritti quando l'app chiude) e l'avvio Flathub non tiene più il lucchetto Flatpak durante i 5 secondi. Ripetuto il caso 1 con la build nuova: [stesso messaggio, LocalSend accanto con «Operazione completata»](it-after-review-two-apps.png). Il file di coda resta vuoto quando l'output sta nei primi 64 KiB, e allora si usa l'inizio.

Seconda lettura della revisione: il file di coda si apre subito (`exec 3>`), e le righe citate vengono dalla fine del log seguita dalla coda. Con la build finale: [messaggio di OrcaSlicer](final-it-my-apps-message.png), e LocalSend [resta aperta dopo la chiusura del launcher](final-launcher-closed-localsend-alive.png), con il relay nello stesso gruppo di processi. La tabella del caso 3 sopra mostra i processi della prima versione del relay.

## Limiti

- **LightCraft** non è servita come app di controllo: su Linux si installa con l'installatore di sistema, che nella sessione di prova senza agente polkit si ferma (errore 127). Non dipende da questa modifica; al suo posto LocalSend.
- La prima prova del caso 3 aveva il bus D-Bus della sessione legato al processo del launcher (`dbus-run-session`): chiudendo il launcher spariva il bus e con lui OrcaSlicer e xfwm4. Su un desktop vero il bus vive con la sessione; la prova valida usa un bus indipendente.
- Non provati: launcher dentro Flatpak (`flatpak-spawn --host`), app Flathub (stessa funzione di controllo, coperta dai test), Linux ARM, altre distribuzioni.
- La «Setup Wizard» di OrcaSlicer resta nera sotto Xvfb con rendering software: non riguarda il launcher.
