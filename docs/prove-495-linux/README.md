# Prova #495: le app installate si aggiornano alla versione nuova dell'autore (Linux x64)

Prova vera su main `51a0a441`, app Tauri (build di debug), Xvfb 1440×900, profilo isolato (`--lifecycle --resume`), tre app installate a una versione vecchia dal file ufficiale della release (scaricato da github.com, SHA-256 = digest di GitHub) e registrate nel manifest del launcher come farebbe lui. Le catture sono della sola finestra e sono state lette prima del commit.

| App | Tipo | Installata → autore | «Aggiorna» prima della correzione | Esito |
|---|---|---|---|---|
| Handy | verificata | 0.10.2 → 0.10.3 | sì | aggiornata; SHA-256 del file = digest GitHub; dati utente identici |
| Mouzi | solo controllo automatico, legato alla release più nuova | 0.2.0 → 0.2.1 | sì | aggiornata; SHA-256 = digest GitHub; dati identici |
| Mouzi | stesso, controllo legato a v0.2.0, autore già a v0.2.1 | 0.2.0 → 0.2.1 | **no** (`newer_without_package`) | resta sulla vecchia |
| PhotoCraft | Craft | 0.24.3 → 0.24.4 | **no**: la tabella delle ricevute Linux ferma la «più recente» alla 0.23.1 | resta sulla 0.24.3 |

`catture/01…05`: catalogo (Handy «Aggiorna», PhotoCraft «Apri» con la nota sulla 0.24.4), «Le mie app» prima, conferma, dopo, e il caso del controllo legato al tag vecchio.

## Rifare la prova

1. `scarica_vecchie.sh` (versioni vecchie, SHA-256 controllato contro il digest di GitHub) e un profilo con `.shiftanything-proof` (`shiftanything-tauri-proof-v1`), `home/{config,data,cache,state,.Trash}` e `home/Applications` con i file; `home/data/shiftanything/installed.json` con un record per app (`version`, `kind: AppImage`, `path`, `installed_at`).
2. `xvfb-run -a -s "-screen 0 1440x900x24" shiftanything-tauri-proof <profilo> it --lifecycle --resume --capture-window`.
3. `xh.py` (ctypes, X11 + XTest) con `DISPLAY` e `XAUTHORITY` dello Xvfb: `shot file.png` cattura la sola finestra, `click x y` preme.
4. `profilo/native-state.json` ha l'inventario (`update_available`, `installable`, `newer_without_package`) che la finestra mostra.

Il caso «controllo legato al tag vecchio» si ottiene in una build di prova con `auto-checked-platforms.json` che lega `mouzi` a `v0.2.0` (file, SHA-256 e dimensione di quella release): non si committa.
