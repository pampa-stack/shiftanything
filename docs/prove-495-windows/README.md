# Prova Windows #495: un'app del controllo automatico si aggiorna alla versione nuova dell'autore

VM A (Windows 11, immagine in modalità audit), 9 dic 2026. Il launcher gira come utente **standard** creato per la prova (`P495Std`, tolto alla fine), build di debug `windows-gnu` di questa PR con `windows-lifecycle`. Nessun clic del mouse: i bottoni della finestra del launcher sono attivati con UI Automation (`InvokePattern`), come nella prova del ponte #497. Nessun dialogo di sistema è comparso.

**App:** GUI.for.SingBox (portatile `.zip`, solo controllo automatico). Il controllo compilato nel launcher è legato a `v1.28.1` (la release precedente), l'autore ha già pubblicato `v1.29.0`: è il caso di ogni release nuova.

| Passo | Risultato |
|---|---|
| Copia vecchia | `GUI.for.SingBox-windows-amd64.zip` di v1.28.1 dalla release ufficiale, SHA-256 `b281ae02…` = digest di GitHub, messa nella cartella delle app del launcher con il suo record (versione, file, cartella) e una cartella `data\` dell'utente accanto al programma (SHA-256 del file di prova `ae6f5641…`) |
| Prima | «Update» c'è ([win-1](catture/win-1-prima.png)) (con il controllo legato alla release vecchia, prima della correzione la scheda non lo proponeva: provato in Linux con Mouzi, vedi `docs/prove-495-linux`) |
| Conferma | «Update / GUI.for.SingBox · Action on this computer» ([win-2](catture/win-2-conferma.png)), «Approve» attivato con UIA |
| Dopo (4 s) | record 1.29.0, tag `v1.29.0`, SHA-256 registrato `8af71af4…` = digest di GitHub della 1.29.0; il launcher mostra «Open» ([win-3](catture/win-3-dopo.png)). Il file di prova dell'utente ha lo stesso SHA-256 di prima |

## Un difetto trovato e corretto qui (#502)
Il primo tentativo con la stessa prova è fallito: l'aggiornamento di un `.zip` toglieva il programma e poi non riusciva a mettere la cartella nuova (esiste ancora la cartella `data\` dell'utente): app senza programma. `windows_generic::install_zip` ora sostituisce solo i file che il launcher aveva registrato e lascia quelli dell'utente; un file nuovo che finirebbe su un file dell'utente ferma l'aggiornamento prima di togliere qualcosa (test `a_zip_update_keeps_what_the_user_put_beside_the_program`).

## Cosa NON è provato
- Craft e verificate su Windows sono MSI o hanno ricetta propria (setup con ricevuta): il launcher stesso dice che «0.24.4 non ha un pacchetto per Windows» per PhotoCraft e Handy, e un MSI da utente standard non si installa (serve l'elevazione, che il launcher rifiuta). Non c'è stato modo di provare il loro aggiornamento senza un dialogo di sistema.
- Setup `.exe` (NSIS/Inno) del controllo automatico: stesso codice (`standard_package` con la copia installata), non provato dal vivo.
- La copia vecchia è stata messa con i record scritti a mano (il launcher non sa installare una versione vecchia senza che l'autore la renda «ultima»): le stesse strutture che il launcher scrive (`installed.json`, `windows-generic.json`).

`strumenti/`: `s1.ps1` (prepara utente, copia vecchia, record), `s2.ps1` (apre il launcher, aggiorna, controlla), `uia.ps1` e `common-p495.ps1` (aiuti), `clean.ps1` (pulizia). Usano `w7common.ps1` della bozza #499.
