# Prova Windows del ponte (#497): 0.25.0 → 0.26.0 senza errore di firma

Data: 9 dic 2026, VM A (Windows 11 Enterprise, immagine in modalità audit; la console è l'Administrator elevato, vedi #493). Il launcher è girato come utente **standard `W7Std`** (creato dalla prova, tolto alla fine), sul desktop della console, con accesso secondario.

**Esito: passa**, e si ripete: la prova è stata rifatta da zero con gli script corretti dopo la revisione della #501 (output reali in [log/](log/), qui sotto). Il launcher 0.25.0 ha visto l'aggiornamento 0.26.0, lo ha installato senza errore, è ripartito come 0.26.0 e non ha proposto altro.

## Gli script e cosa hanno stampato
Gli otto script sono in [strumenti/](strumenti/), lanciati in ordine da [esegui.sh](strumenti/esegui.sh); ognuno scrive il suo output in `log/<script>.log`. Ognuno (tranne `0`) **si ferma** se non è nella VM A: il file `C:\sq\vm-a.txt` (scritto da `0-marca-vm-a.ps1`, che a sua volta controlla il nome macchina `DESKTOP-36VK9R3`) deve dire `shift-vm-a DESKTOP-36VK9R3`, altrimenti `NOT_VM_A` prima di scaricare o toccare qualsiasi cosa. `w7common.ps1` si esegue solo se il suo SHA-256 è quello fissato nello script. Gli script agiscono solo sui processi del programma `ShiftAnything.exe` che stanno nella cartella dell'utente `W7Std` e hanno `W7Std` come proprietario; il bottone «Install» vale solo se sta nella riga del banner «Sh*ftAnything 0.26.0 update».

| Script | Cosa ha stampato ([log](log/)) |
|---|---|
| `0-marca-vm-a` | `MARKER_WRITTEN shift-vm-a DESKTOP-36VK9R3` |
| `1-installa-0.25.0` | `GUARD_OK`; `SETUP_SHA256=61c638ac9a91c0d19abb75355393a0e5bf3dd8868af506457011ce9853849a77` e `SETUP_SHA256_OK` (confronto pieno con `SHA256SUMS.txt` della v0.25.0, altrimenti il setup non parte); `/S` come `W7Std`: `SETUP_EXIT=0 SECONDS=13.7`; chiave `ShiftAnything`; programma `FILE_VERSION=0.25.0`, SHA-256 `7d7c2c56…4178e` |
| `2-apri-e-cattura` | avviato PID 8340 (08:37:03), `PROC_VERSION v=0.25.0`, finestra «Sh*ftAnything»; cattura [1-prima](1-prima-0.25.0-vede-0.26.0.png): banner «Sh*ftAnything 0.26.0 update / Current version: 0.25.0» e «Install» |
| `3-trova-bottone-install` | `BUTTONS named Install: 0`: è la prima interrogazione, che sveglia l'albero di accessibilità della pagina web (il launcher 0.25.0 è un'app Tauri); nella prova precedente la stessa interrogazione, rifatta, trovava un solo bottone a y=87 |
| `4-aggiorna-con-uia` | `BANNER text=[Sh*ftAnything 0.26.0 update] y=86; button y=87`; `INVOKE Install button (UI Automation InvokePattern, no mouse)` alle 08:37:57; a 8 s il setup nuovo gira, a 16 s `exe_version=0.26.0`, a 30 s il launcher è ripartito (PID 5092, avviato 08:38:21); fino a 248 s `exe_version=0.26.0`, un solo processo, nessun setup in corso; cattura [2-durante](2-durante-0.26.0-dopo-113s.png) |
| `5-verifica-0.26.0` | `FILE_VERSION=0.26.0 PRODUCT_VERSION=0.26.0`, SHA-256 `2a644d6f1671b8e31bde2231fa4b34cba6011610e6db7fb6f42ef9b3c386047d`; PID 5092; `DisplayVersion REG_SZ 0.26.0` nel registro dell'utente (4 min dopo l'avvio); `BUTTONS named Install (y):` vuoto, `BANNER_TEXTS=` vuoto; cattura [3-dopo](3-dopo-0.26.0-nessun-aggiornamento.png) |
| `6-disinstalla` | `STOP launcher 5092 of W7Std`; `UNINSTALL_EXIT=0`, `EXE_STILL_THERE=False`, `UNINSTALL_KEYS_LEFT=0`, `LAUNCHERS_LEFT=0` |
| `7-pulizia` | utente `W7Std` tolto (solo se è l'account fatto da `w7common`, riconosciuto dalla descrizione), voce di profilo `C:\Users\W7Std` tolta, `C:\sq\w7 exists=False`, `W7Std user exists=False` |

La prima corsa (con gli script di prima) e la seconda mostrano gli stessi numeri; i tempi del setup variano molto (92 s la prima volta, 5–14 s poi).

## Cosa dimostra e cosa no
- Con il `latest.json` della v0.26.0 (firma della chiave vecchia) un launcher 0.25.0 si aggiorna senza errore di firma: scarica, verifica e installa da solo. Il file `latest.json` che il launcher ha letto non è stato salvato (nessun log del launcher): lo stato di `latest.json` va letto dalla prova sul sito, non da qui.
- Non provato: 0.20.4–0.24 su Windows; il passaggio alla 0.27.1 dopo il 23 dic; un utente amministratore; un'apertura dopo il riavvio della VM. Il «nessun altro aggiornamento» è osservato per circa 4 minuti.
- Il bottone è stato attivato via UI Automation, non con il mouse. Nella cattura «prima» compare sopra il launcher il dialogo di Sysprep dell'immagine audit (non toccato, non fa parte del launcher).

## Trappola trovata nella VM
Se un profilo di `W7Std` non si riesce a togliere (cartella in uso da un processo di web view dell'utente), il conto nuovo riceve `C:\Users\W7Std.DESKTOP-36VK9R3` e il setup, per utente, non mette il programma dove gli script lo cercano (una corsa: `SETUP_NO_PROGRAM`, setup di 303 s). `7-pulizia` ora ferma tutti i processi di `W7Std`, riprova a togliere le cartelle `W7Std*` e le voci di profilo; `1-installa` si ferma con `SETUP_NO_PROGRAM` se il programma non c'è.
