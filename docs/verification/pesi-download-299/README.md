# Pesi dei download giusti (#299)

Le schede di otto app mostravano un intervallo di peso più largo del vero, perché il generatore
contava anche i file accessori della release (un server staccato, un client da riga di comando, un
bridge MCP). Qui il peso torna a essere quello dei file che l'utente scarica per quella piattaforma.

## Cosa è cambiato

- `tools/aggiorna_release.py`: un file il cui nome contiene come parola intera `cli`, `mcp` o
  `server` è un file compagnia. Resta nel conteggio solo se è l'unico file di quella piattaforma
  (un'app che è essa stessa un server non perde il suo download), e la parola che fa parte del nome
  della repository non è mai accessoria. I formati già riconosciuti (`.dmg`, `.msi`, `.exe`,
  `.AppImage`, `.deb`, `.rpm`, `.flatpak`, `.pkg.tar.zst`) non cambiano.
- `tools/tests/test_aggiorna_release.py`: quattro casi sui file da escludere (file compagnia, file
  `portable`/`symbols`/`dsym`/`src`, piattaforma raggiunta solo da un compagno, app che è un server).
- `crates/core/curated.json`: rigenerato con `tools/aggiorna_release.py --app … --output …` per le
  otto app del ticket. Pagine (`export_tauri_proof.py … --catalog-only`) ed edizione del catalogo
  (`catalogo_remoto.py build`) rigenerate con gli strumenti del repo.

## Prima e dopo

Pesi in MB come li mostra la scheda. «Prima» è `origin/main`.

| App | Piattaforma | Prima | Dopo | File che danno l'intervallo (dopo) | File compagnia esclusi |
|---|---|---|---|---|---|
| solomd v5.5.2 | Linux | 1,5–95,1 | 13,8–95,1 | [SoloMD_5.5.2_aarch64.flatpak](https://github.com/zhitongblog/solomd/releases/download/v5.5.2/SoloMD_5.5.2_aarch64.flatpak) · [SoloMD_5.5.2_amd64.AppImage](https://github.com/zhitongblog/solomd/releases/download/v5.5.2/SoloMD_5.5.2_amd64.AppImage) | solomd-mcp-linux-arm64.tar.gz, solomd-mcp-linux-x64.tar.gz |
| solomd v5.5.2 | Windows | 1,5–15,6 | 15,1–15,6 | [SoloMD_5.5.2_arm64_en-US.msi](https://github.com/zhitongblog/solomd/releases/download/v5.5.2/SoloMD_5.5.2_arm64_en-US.msi) · [SoloMD_5.5.2_x64_en-US.msi](https://github.com/zhitongblog/solomd/releases/download/v5.5.2/SoloMD_5.5.2_x64_en-US.msi) | solomd-mcp-win-arm64.zip, solomd-mcp-win-x64.zip |
| codenomad v1.3.0 | Linux | 25,8–213,7 | 58,8–213,7 | [CodeNomad-Rune-linux-arm64-1.3.0.AppImage](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Rune-linux-arm64-1.3.0.AppImage) · [CodeNomad-Tauri-linux-x64-1.3.0.AppImage](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Tauri-linux-x64-1.3.0.AppImage) | CodeNomad-Server-linux-arm64-1.3.0.tar.gz, CodeNomad-Server-linux-x64-1.3.0.tar.gz |
| codenomad v1.3.0 | macOS | 25,5–211,4 | 58,4–211,4 | [CodeNomad-Rune-macos-arm64-1.3.0.app.tar.gz](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Rune-macos-arm64-1.3.0.app.tar.gz) · [CodeNomad-Electron-macos-x64-1.3.0.zip](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Electron-macos-x64-1.3.0.zip) | CodeNomad-Server-macos-arm64-1.3.0.tar.gz, CodeNomad-Server-macos-x64-1.3.0.tar.gz |
| codenomad v1.3.0 | Windows | 27,9–233,3 | 62,9–233,3 | [CodeNomad-Rune-windows-x64-1.3.0-setup.exe](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Rune-windows-x64-1.3.0-setup.exe) · [CodeNomad-Electron-windows-x64-1.3.0.zip](https://github.com/NeuralNomadsAI/CodeNomad/releases/download/v1.3.0/CodeNomad-Electron-windows-x64-1.3.0.zip) | CodeNomad-Server-windows-x64-1.3.0.zip |
| photocraft v0.24.3 | macOS | 138,9–397,3 | 398,5 | [photocraft-0.24.3-macos-universal.dmg](https://github.com/storytold/photocraft/releases/download/v0.24.3/photocraft-0.24.3-macos-universal.dmg) | photocraft-cli-0.24.3-macos-universal.zip |
| pdfcraft v0.23.2 | Linux | 49,2–164,4 | 104,5–164,4 | [pdfcraft-0.23.2-linux-aarch64.flatpak](https://github.com/storytold/pdfcraft/releases/download/v0.23.2/pdfcraft-0.23.2-linux-aarch64.flatpak) · [pdfcraft-0.23.2-linux-x86_64.deb](https://github.com/storytold/pdfcraft/releases/download/v0.23.2/pdfcraft-0.23.2-linux-x86_64.deb) | pdfcraft-cli-0.23.2-linux-aarch64.tar.gz, pdfcraft-cli-0.23.2-linux-x86_64.tar.gz |
| pdfcraft v0.23.2 | macOS | 103,5–207,7 | 207,7 | [pdfcraft-0.23.2-macos-universal.dmg](https://github.com/storytold/pdfcraft/releases/download/v0.23.2/pdfcraft-0.23.2-macos-universal.dmg) | pdfcraft-cli-0.23.2-macos-universal.zip |
| texturecraft v0.7.1 | macOS | 28,5–136,1 | 136,1 | [texturecraft-0.7.1-macos-universal.dmg](https://github.com/storytold/texturecraft/releases/download/v0.7.1/texturecraft-0.7.1-macos-universal.dmg) | texturecraft-cli-0.7.1-macos-universal.zip |
| orca v1.4.295 | Linux | 67,8–285,1 | 169,7–285,1 | [orca-ide-1.4.295.aarch64.rpm](https://github.com/stablyai/orca/releases/download/v1.4.295/orca-ide-1.4.295.aarch64.rpm) · [orca-linux.AppImage](https://github.com/stablyai/orca/releases/download/v1.4.295/orca-linux.AppImage) | orca-server-linux-arm64.tar.gz, orca-server-linux-x64.tar.gz |
| zed v1.31.0 | Windows | 33,7–67,1 | 59,3–67,1 | [Zed-aarch64.exe](https://github.com/zed-industries/zed/releases/download/v1.31.0/Zed-aarch64.exe) · [Zed-x86_64.exe](https://github.com/zed-industries/zed/releases/download/v1.31.0/Zed-x86_64.exe) | zed-remote-server-windows-aarch64.zip, zed-remote-server-windows-x86_64.zip |

- **openpencil v0.18.0 resta uguale** (Linux 22,9–100,7, macOS 20,3–21,0, Windows 18,9–21,7): i file
  contati sono tutti pacchetti dell'app ([deb](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil_0.18.0_amd64.deb),
  [rpm](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil-0.18.0-1.x86_64.rpm),
  [AppImage](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil_0.18.0_amd64.AppImage),
  [dmg](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil_0.18.0_x64.dmg),
  [setup.exe](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil_0.18.0_x64-setup.exe),
  [msi](https://github.com/open-pencil/open-pencil/releases/download/v0.18.0/OpenPencil_0.18.0_x64_en-US.msi)).
  L'intervallo più largo era dovuto ai formati nuovi riconosciuti dalla PR #259, non a file accessori.
- **photocraft è passata da v0.24.2 a v0.24.3** durante il lavoro: il generatore legge l'ultima release
  stabile, quindi la scheda è aggiornata. Linux 128,0–204,1 → 128,3–204,7 e Windows 153,8–164,4 → 154,2–164,9
  cambiano solo per la versione nuova.
- codenomad pubblica tre varianti dell'app (Electron, Rune, Tauri) nella stessa release: l'intervallo
  copre quelle tre, come prima; sparisce solo il server.

## Controlli

```sh
python3 docs/verification/pesi-download-299/verifica_asset.py --cache <cartella fuori dalla repo>
python3 docs/verification/pesi-download-299/confronta_catalogo.py origin/main lavoro
```

- `verifica_asset.py` legge una risposta API per app (poi la tiene nella cartella di cache), classifica
  ogni asset con le funzioni del generatore e stampa minimo, massimo e file esclusi. Esce 0: per le
  otto app l'intervallo del catalogo coincide con quello calcolato sugli asset. I nomi degli asset
  sono stati letti anche dalle pagine pubbliche delle release.
- `confronta_catalogo.py` confronta app per app il catalogo di lavoro con `origin/main`: 618 app da
  entrambe le parti, nessuna scheda nuova, 7 app con metadati di release cambiati, **0 perdite** di
  pacchetti, piattaforme o versioni.
