# Prova Windows del ponte (#497): 0.25.0 → 0.26.0 senza errore di firma

Data: 9 dic 2026, VM A (Windows 11 Enterprise, immagine in modalità audit; la console è l'Administrator elevato, vedi #493). Il launcher è girato come utente **standard `W7Std`** (creato per la prova, tolto alla fine), sul desktop della console, con accesso secondario.

**Esito: passa.** Il launcher 0.25.0 ha visto l'aggiornamento 0.26.0, lo ha installato senza errore, è ripartito come 0.26.0 e non ha proposto altro.

| Passo | Risultato |
|---|---|
| Setup della release v0.25.0 | `ShiftAnything-0.25.0-windows-x64-setup.exe`, SHA-256 `61c638ac…9a77`, uguale a `SHA256SUMS.txt` della release (letto dalla pagina web). NSIS, `asInvoker`; installato con `/S` come `W7Std`, per utente, uscita 0, 92 s, nessun dialogo. Cartella `C:\Users\W7Std\AppData\Local\ShiftAnything`, `DisplayVersion` 0.25.0 nel registro dell'utente |
| Apertura (avvio normale, nessun argomento) | dopo 25 s: banner «Sh*ftAnything 0.26.0 update — Current version: 0.25.0» con il bottone «Install» ([1-prima](1-prima-0.25.0-vede-0.26.0.png)). Il launcher 0.25.0 è un'app Tauri (`tauri.localhost`): la pagina web è nel suo albero di accessibilità |
| Installazione dell'aggiornamento | un solo bottone «Install» nell'albero (y=87, il banner), attivato con **UI Automation, `InvokePattern`**: nessun clic del mouse, nessun tasto. Dopo 8 s il setup nuovo gira; il file `ShiftAnything.exe` diventa 0.26.0 a 40 s; il launcher riparte da solo (processo 7016, avviato 07:27:52) a ~97 s. Nessun messaggio di errore |
| Dopo | `FileVersion` e `ProductVersion` 0.26.0 (SHA-256 del programma `2a644d6f…047d`), `DisplayVersion` 0.26.0 nel registro; 5 minuti dopo l'avvio nessun banner e nessun bottone «Install» in alto (nessuna delle parole update/signature/failed/error nei testi) ([2-dopo](2-dopo-0.26.0-nessun-aggiornamento.png)) |
| Pulizia | processo chiuso, `uninstall.exe /S` come `W7Std` (uscita 0, programma e chiave di disinstallazione spariti), utente `W7Std` e il suo profilo tolti, `C:\sq\w7` tolta, file miei tolti dal relay |

## Cosa dimostra e cosa no
- Dimostra che con il `latest.json` della v0.26.0 (firma della chiave vecchia) un launcher 0.25.0 si aggiorna senza errore di firma: l'aggiornamento è stato scaricato, verificato e installato dal launcher stesso. Non ho letto il file dalla rete a parte: è quello che il launcher ha letto da `releases/latest/download/latest.json` alle 07:26 (ora della VM).
- Non provato: le versioni 0.20.4–0.24 su Windows; l'aggiornamento dopo il 23 dic alla 0.27.1; il caso di un utente amministratore; una seconda apertura dopo il riavvio della VM. Il «nessun altro aggiornamento» è osservato per ~5 minuti, non per giorni.
- Limiti: il bottone è stato attivato via UI Automation, non con il mouse (lo stesso codice del clic). Nella cattura «prima» compare sopra il launcher il dialogo di Sysprep dell'immagine audit (non toccato, non fa parte del launcher). L'orologio della VM mostra l'ora del fuso della VM.

`strumenti/`: i sei job usati, in ordine (usano `w7common.ps1` di `docs/verification/prova-windows-profondita/punta-53592a57/strumenti` della bozza #499).
