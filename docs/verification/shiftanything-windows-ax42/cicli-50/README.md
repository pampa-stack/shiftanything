# Windows x64: cicli di installazione verso 50 app

Prove del 28 novembre 2026 nella VM Windows 11 Enterprise Evaluation x64 (build 26100) sull'AX42, la stessa delle [prove precedenti](../README.md). La VM gira in Audit Mode con l'account Administrator integrato; lo stato fuori da Audit Mode è conservato nello snapshot qcow2 `post-oobe-2026-11-28`.

Ogni ciclo usa il motore del launcher (`NativeBackend`) tramite l'esempio [`verify_windows_msi`](../../../../crates/native/examples/verify_windows_msi.rs), compilato nel guest in Release per `x86_64-pc-windows-msvc`. Nessun clic nell'interfaccia Tauri. I passi sono sempre gli stessi:

1. **Installa** la versione precedente: il runner mette in cache la release ufficiale di quel tag e il comando `Install` scarica l'MSI dalla release GitHub, ne controlla byte e SHA-256 contro la ricevuta in `crates/core/src/release.rs` e lo installa con Windows Installer.
2. Scrive un file sintetico in `%APPDATA%\ShiftQa50\<app>.txt`.
3. **Apre** l'app con il comando `Launch`; dopo 25 secondi la cattura dello schermo viene letta e il processo aperto viene registrato con la sua `FileVersion`, poi chiuso.
4. **Aggiorna** alla versione nuova con lo stesso comando `Install`, che sostituisce l'installazione Windows Installer precedente.
5. **Riapre** la versione nuova e la cattura viene letta.
6. **Rimuove** con il comando `Uninstall`; il controllo indipendente verifica che l'eseguibile non c'è più, che nessuna voce di disinstallazione punta ancora alla cartella e che il file sintetico è rimasto.

Il log completo di ogni app (`cycle.log`) riporta URL ufficiale, byte e SHA-256 di entrambi gli MSI, tempi, record di registro prima e dopo e i processi chiusi.

## Limiti dichiarati

- Il runner gira come Administrator con privilegi elevati: Windows Installer non mostra la richiesta UAC e le app si aprono con lo stesso account. Le prove precedenti con utente standard e UAC restano valide per il percorso dell'interfaccia.
- L'indirizzo IP dell'AX42 ha esaurito la quota anonima dell'API GitHub. La risposta JSON di ogni tag viene presa sul Mac con `gh api repos/<repo>/releases/tags/<tag>` e passata al runner (`SHIFT_WINDOWS_MSI_RELEASES`); l'MSI viene comunque scaricato dal suo URL ufficiale e confrontato con la ricevuta.
- Le due catture di una stessa app possono sembrare uguali: la versione aperta si legge nella colonna `FileVersion` del processo e nel registro.

## Risultati

| App | Versioni | MSI installato per ultimo | Firma Authenticode | Cartella | Processo aperto (FileVersion) | Prove |
|---|---|---|---|---|---|---|
| VectorCraft | v0.24.0 → v0.24.1 | `vectorcraft-0.24.1-windows-x64.msi` 130.002.944 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\VectorCraft` | versione dal registro | [prima](vectorcraft/open-old.png) · [dopo](vectorcraft/open-new.png) · [log](vectorcraft/cycle.log) |
| Craft Anything | v0.6.0 → v0.6.1 | `craft-anything-0.6.1-windows-x64.msi` 58.265.600 byte | Learning Machines Inc | `C:\Program Files\Craft Anything` | 0.6.0 / 0.6.1 | [prima](craft-anything/open-old.png) · [dopo](craft-anything/open-new.png) · [log](craft-anything/cycle.log) |
| FilmCraft | v0.20.0 → v0.20.1 | `filmcraft-0.20.1-windows-x64.msi` 93.388.800 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\FilmCraft` | 0.20.0 / 0.20.1 | [prima](filmcraft/open-old.png) · [dopo](filmcraft/open-new.png) · [log](filmcraft/cycle.log) |
| PdfCraft | v0.21.1 → v0.22.0 | `pdfcraft-0.22.0-windows-x64.msi` 107.872.256 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\PdfCraft` | 0.21.1 / 0.22.0 | [prima](pdfcraft/open-old.png) · [dopo](pdfcraft/open-new.png) · [log](pdfcraft/cycle.log) |
| DesignCraft | v0.20.1 → v0.21.1 | `designcraft-0.21.1-windows-x64.msi` 108.253.184 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\DesignCraft` | 0.20.1 / 0.21.1 | [prima](designcraft/open-old.png) · [dopo](designcraft/open-new.png) · [log](designcraft/cycle.log) |
| FigCraft | v0.18.0 → v0.18.1 | `figcraft-0.18.1-windows-x64.msi` 81.408.000 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\FigCraft` | 0.18.0 / 0.18.1 | [prima](figcraft/open-old.png) · [dopo](figcraft/open-new.png) · [log](figcraft/cycle.log) |
| DeckCraft | v0.18.1 → v0.19.1 | `deckcraft-0.19.1-windows-x64.msi` 84.463.616 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\DeckCraft` | 0.18.1 / 0.19.1 | [prima](deckcraft/open-old.png) · [dopo](deckcraft/open-new.png) · [log](deckcraft/cycle.log) |
| CADCraft | v0.20.0 → v0.20.1 | `cadcraft-0.20.1-windows-x64.msi` 59.478.016 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\CADCraft` | 0.20.0 / 0.20.1 | [prima](cadcraft/open-old.png) · [dopo](cadcraft/open-new.png) · [log](cadcraft/cycle.log) |
| GridCraft | v0.19.0 → v0.19.1 | `gridcraft-0.19.1-windows-x64.msi` 41.926.656 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\GridCraft` | 0.19.0 / 0.19.1 | [prima](gridcraft/open-old.png) · [dopo](gridcraft/open-new.png) · [log](gridcraft/cycle.log) |
| SolidCraft | v0.51.1 → v0.51.2 | `solidcraft-0.51.2-windows-x64.msi` 182.046.720 byte | non firmato | `C:\Program Files\SolidCraft` | 0.51.1 / 0.51.2 | [prima](solidcraft/open-old.png) · [dopo](solidcraft/open-new.png) · [log](solidcraft/cycle.log) |
