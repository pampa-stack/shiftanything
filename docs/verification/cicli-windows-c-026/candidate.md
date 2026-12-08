# Lotto Windows C (0.26): censimento delle schede non verificate su Windows x64

Stato di partenza: `origin/main` `72ad5684` (Merge #364). Il catalogo ha 618 schede, 108 verificate su Windows x64 (`verified-platforms.json`) e **510 no**. La richiesta parlava di 104 dopo la #357: sulla punta attuale sono già 108, quindi l'elenco parte da questa. Nessun ciclo eseguito: questo è solo il censimento.

## Come è fatto

- Per ogni scheda con un repository GitHub ho letto la **pagina HTML delle release** (`/releases`) e, per le ultime tre release stabili al massimo, la lista degli asset con digest (`/releases/expanded_assets/<tag>`). Nessuna chiamata all'API GitHub; ogni pagina è stata letta una sola volta e riusata.
- Una release è stabile se la pagina non la marca «Pre-release». Un pacchetto Windows x64 è un file `.msi`, un `.exe` con `setup` o `install` nel nome, un `.exe` senza indicazioni (tipo da accertare), un `.zip` con `win`, `x64`, `x86_64`, `amd64` o `portable` nel nome. Scartati i nomi con `arm64`, `ia32`, `x86` a 32 bit, `linux`, `mac`, `darwin`.
- **Tipo di pacchetto per nome file**: non ho aperto i pacchetti. Se un `.exe` è Inno Setup o NSIS, se supporta l'installazione silenziosa, e se lo ZIP ha l'eseguibile alla radice (come chiede `PortableZip`), si sa solo scaricandoli: va accertato prima del ciclo. Il launcher oggi installa su Windows solo MSI e ZIP portabile (`PackageKind::Msi`, `PortableZip`); un setup `.exe` richiede prima una ricetta nuova.
- **Attuale** = ultima release stabile con un pacchetto di quel tipo. **Precedente** = la stabile successiva, tra le prime tre, con lo stesso tipo. La pagina mostra la dimensione arrotondata, non in byte: i byte esatti si misurano al ciclo.
- I digest sono quelli che la pagina della release pubblica (`sha256:`); non sono stati confrontati con i file scaricati.
- Le schede già provate e non verificate nei cicli Windows precedenti sono nel gruppo «Già provate», con il motivo dei loro referti (`docs/verification/cicli-windows-103`, `cicli-windows-B-7dic`, `cicli-windows-lotto-ax42-2`). Ferrite e Notepad Next non compaiono: non sono tra le schede non verificate o non hanno più un pacchetto che la regola riconosca.
- Nessuna PR aperta sta aprendo cicli Windows su queste schede.
- Limite: guardo solo le ultime tre release stabili; un pacchetto Windows presente solo in release più vecchie risulta «nessun pacchetto».

## Totali

| Gruppo | Schede |
|---|---|
| Candidate: desktop con pacchetto Windows x64 in due release stabili | 123 |
| Già provate e non verificate (da non ripetere senza una causa nuova) | 6 |
| Server o strumenti senza finestra con pacchetto Windows (criterio da decidere) | 22 |
| Una sola release stabile con pacchetto Windows x64 tra le ultime tre | 15 |
| Solo formati che il launcher non installa | 2 |
| La scheda dichiara un pacchetto Windows ma il nome del file non lo dice | 2 |
| Solo pre-release | 20 |
| Nessun pacchetto Windows x64 nelle ultime release stabili | 220 |
| Senza release GitHub leggibile | 100 |
| **Totale** | **510** |

Le candidate per tipo di pacchetto: setup .exe (Inno/NSIS da accertare) 59, .exe (tipo da accertare) 31, ZIP portabile (exe alla radice da accertare) 29, MSI 4.

## Elenco completo

| id | Nome | Consegna | Tipo di pacchetto | Attuale | Precedente | Esito |
|---|---|---|---|---|---|---|
| activitywatch | ActivityWatch | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.14.3 | v0.14.2 | candidata |
| actual | Actual Budget | desktop | .exe (tipo da accertare) (anche: MSIX) | v26.12.0 | v26.11.0 | candidata, tipo del setup da accertare |
| aiderdesk | AiderDesk | desktop | setup .exe (Inno/NSIS da accertare) | v0.95.0 | v0.94.0 | candidata |
| amnezia-vpn | AmneziaVPN | desktop | .exe (tipo da accertare) | 5.1.1.10 | 5.1.0.6 | candidata, tipo del setup da accertare |
| angryip | Angry IP Scanner | desktop | setup .exe (Inno/NSIS da accertare) (anche: .exe) | 3.12.2 | 3.12.1 | candidata |
| anythingllm | AnythingLLM | desktop | .exe (tipo da accertare) | v1.20.0 | v1.19.0 | candidata, tipo del setup da accertare |
| bleachbit | BleachBit | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v6.0.6 | v6.0.4 | candidata |
| blockbench | Blockbench | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe, .exe portatile singolo) | v5.2.4 | v5.2.3 | candidata |
| bolt-diy | bolt.diy | desktop | setup .exe (Inno/NSIS da accertare) | v1.0.3 | v1.0.2 | candidata |
| cardinal | Cardinal | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 26.02 | 26.01 | candidata |
| carla | Carla | desktop | ZIP portabile (exe alla radice da accertare) | v2.5.10 | v2.5.9 | candidata |
| celestia | Celestia | desktop | .exe (tipo da accertare) | 1.6.4 | 1.6.3 | candidata, tipo del setup da accertare |
| chainner | chaiNNer | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.26.1 | v0.26.0 | candidata |
| cherrytree | CherryTree | desktop | setup .exe (Inno/NSIS da accertare) (anche: archivio 7z) | v1.7.4 | v1.7.3 | candidata |
| clash-verge-rev | Clash Verge Rev | desktop | setup .exe (Inno/NSIS da accertare) | v2.5.10 | v2.5.9 | candidata |
| copyq | CopyQ | desktop | setup .exe (Inno/NSIS da accertare) | v17.0.0 | v16.0.0 | candidata |
| czkawka | Czkawka | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 12.0.2 | 12.0.1 | candidata |
| darktable | darktable | desktop | .exe (tipo da accertare) | release-5.6.2 | release-5.6.1 | candidata, tipo del setup da accertare |
| dbeaver-ce | DBeaver Community | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 26.3.0 | 26.2.5.2 | candidata |
| deepchat | DeepChat | desktop | .exe (tipo da accertare) | v1.1.5 | v1.1.4 | candidata, tipo del setup da accertare |
| deeptutor | DeepTutor | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v1.7.5 | v1.7.4 | candidata |
| deskflow | Deskflow | desktop | MSI (anche: ZIP portabile) | v1.27.0 | v1.26.0 | candidata |
| dosbox-staging | DOSBox Staging | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.83.1 | v0.83.0 | candidata |
| dosbox-x | DOSBox-X | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | dosbox-x-v2026.12.01-osfree | dosbox-x-v2026.12.01-ai | candidata |
| dyad | Dyad Community | desktop | setup .exe (Inno/NSIS da accertare) | v1.25.0 | v1.24.0 | candidata |
| esearch | eSearch | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 15.8.0 | 15.7.1 | candidata |
| famistudio | FamiStudio | desktop | ZIP portabile (exe alla radice da accertare) | 4.5.4 | 4.5.3 | candidata |
| filee | Filee | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v2.5.0 | v2.4.1 | candidata |
| floorp | Floorp | desktop | setup .exe (Inno/NSIS da accertare) | v12.21.4 | v12.21.3 | candidata |
| flow-launcher | Flow Launcher | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v2.1.4 | v2.1.3 | candidata |
| fontforge | FontForge | desktop | .exe (tipo da accertare) | 20251009 | 20230101 | candidata, tipo del setup da accertare |
| friction | Friction | desktop | setup .exe (Inno/NSIS da accertare) (anche: archivio 7z) | v1.0.0 | v1.0.0-rc.3 | candidata |
| ganttproject | GanttProject | desktop | MSI (anche: .exe) | ganttproject-3.4.3400 | ganttproject-3.3.3330 | candidata |
| geany | Geany | desktop | setup .exe (Inno/NSIS da accertare) | 2.1.0 | 2.0.0 | candidata |
| ghost-downloader-3 | Ghost Downloader 3 | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v4.6.5 | v4.6.4 | candidata |
| github-desktop | GitHub Desktop | desktop | MSI (anche: setup .exe, ZIP portabile) | release-3.7.2 | release-3.7.1 | candidata |
| gnucash | GnuCash | desktop | setup .exe (Inno/NSIS da accertare) | 5.17 | 5.16 | candidata |
| goxel | Goxel | desktop | ZIP portabile (exe alla radice da accertare) | v0.15.1 | v0.15.0 | candidata |
| gpt4all | GPT4All | desktop | setup .exe (Inno/NSIS da accertare) | v3.10.0 | v3.9.0 | candidata |
| gui-for-singbox | GUI.for.SingBox | desktop | ZIP portabile (exe alla radice da accertare) | v1.29.0 | v1.28.1 | candidata |
| handbrake | HandBrake | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 1.11.2 | 1.11.1 | candidata |
| hydrogen | Hydrogen | desktop | .exe (tipo da accertare) | 1.2.7 | 1.2.6 | candidata, tipo del setup da accertare |
| hydrus | Hydrus | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v697 | v696 | candidata |
| invoke-community | Invoke Community | desktop | setup .exe (Inno/NSIS da accertare) | v1.9.0-post.1 | v1.8.5 | candidata |
| jan | Jan | desktop | setup .exe (Inno/NSIS da accertare) | v0.8.8 | v0.8.7 | candidata |
| jellyfin-desktop | Jellyfin Desktop | desktop | .exe (tipo da accertare) | v1.12.0 | v1.11.1 | candidata, tipo del setup da accertare |
| jitsi-meet | Jitsi Meet | desktop | .exe (tipo da accertare) | v2026.10.0 | v2026.8.0 | candidata, tipo del setup da accertare |
| joplin | Joplin | desktop | setup .exe (Inno/NSIS da accertare) (anche: .exe portatile singolo) | v3.7.24 | v3.7.22 | candidata |
| koboldcpp | KoboldCpp | desktop | .exe (tipo da accertare) | v1.126.2 | v1.125.1 | candidata, tipo del setup da accertare |
| lazpaint | LazPaint | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v7.3 | v7.2.2 | candidata |
| leocad | LeoCAD | desktop | .exe (tipo da accertare) | v26.09 | v25.09 | candidata, tipo del setup da accertare |
| librecad | LibreCAD | desktop | .exe (tipo da accertare) | v2.2.1.6 | v2.2.1.5 | candidata, tipo del setup da accertare |
| lmms | LMMS | desktop | .exe (tipo da accertare) | v1.2.2 | v1.2.1 | candidata, tipo del setup da accertare |
| localai | LocalAI Desktop | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile, .exe) | v5.2.0 | v5.1.1 | candidata |
| magpie | Magpie | desktop | .exe (tipo da accertare) | v0.1.5916 | v0.1.5915 | candidata, tipo del setup da accertare |
| mandelbulber | Mandelbulber | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 2.35 | 2.34 | candidata |
| mesh-lab | MeshLab | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | MeshLab-2025.07 | MeshLab-2023.12 | candidata |
| mister-download-manager | Mister Download Manager | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.5.2 | v0.5.0 | candidata |
| money-manager-ex | Money Manager Ex | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v1.9.4 | v1.9.3 | candidata |
| mpv | mpv | desktop | ZIP portabile (exe alla radice da accertare) | v0.42.0 | v0.41.0 | candidata |
| mullvad-browser | Mullvad Browser | desktop | .exe (tipo da accertare) | 16.0.3 | 16.0.2 | candidata, tipo del setup da accertare |
| musicbrainz-picard | MusicBrainz Picard | desktop | setup .exe (Inno/NSIS da accertare) (anche: .exe, MSIX) | release-3.0.6 | release-3.0.5 | candidata |
| nicotine | Nicotine+ | desktop | ZIP portabile (exe alla radice da accertare) | 3.3.11 | 3.3.10 | candidata |
| nimbalyst | Nimbalyst | desktop | .exe (tipo da accertare) | v0.85.2 | v0.84.5 | candidata, tipo del setup da accertare |
| notepadnext | Notepad Next | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.15 | v0.14 | candidata |
| nuclear | Nuclear | desktop | MSI (anche: setup .exe) | player%401.58.0 | player%401.57.0 | candidata |
| nvda | NVDA | desktop | .exe (tipo da accertare) | release-2026.3.2 | release-2026.3.1 | candidata, tipo del setup da accertare |
| obs | OBS Studio | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 33.0.3 | 33.0.2 | candidata |
| ollama | Ollama | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.40.21 | v0.40.20 | candidata |
| openboard | OpenBoard | desktop | setup .exe (Inno/NSIS da accertare) | v1.7.7 | v1.7.6 | candidata |
| openchamber | OpenChamber | desktop | .exe (tipo da accertare) | v2.9.0 | v2.8.2 | candidata, tipo del setup da accertare |
| openclaw | OpenClaw | desktop | ZIP portabile (exe alla radice da accertare) | v2026.12.4 | v2026.12.3 | candidata |
| opencode | OpenCode | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v2.4.5 | v2.4.4 | candidata |
| openhands-canvas | OpenHands Agent Canvas | desktop | setup .exe (Inno/NSIS da accertare) | v1.50.0 | v1.49.0 | candidata |
| openmausbot | OpenMausBot | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.1.198 | v0.1.197 | candidata |
| openorienteering-mapper | OpenOrienteering Mapper | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v0.9.6 | v0.9.5 | candidata |
| openra | OpenRA | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | release-20250330 | release-20250303 | candidata |
| openrefine | OpenRefine | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 3.10.1 | 3.10.0 | candidata |
| openscreen | OpenScreen | desktop | setup .exe (Inno/NSIS da accertare) | v2.4.0 | v2.3.0 | candidata |
| openshot-video-editor | OpenShot Video Editor | desktop | .exe (tipo da accertare) | v4.3.0 | v4.1.1 | candidata, tipo del setup da accertare |
| opentabletdriver | OpenTabletDriver | desktop | ZIP portabile (exe alla radice da accertare) | v0.6.8.1 | v0.6.8 | candidata |
| opentoonz | OpenToonz | desktop | setup .exe (Inno/NSIS da accertare) | v1.8.0 | v1.8.0rc | candidata |
| openwhispr | OpenWhispr Local | desktop | setup .exe (Inno/NSIS da accertare) | v1.12.5 | v1.12.2 | candidata |
| openwork-desktop | OpenWork | desktop | .exe (tipo da accertare) | v0.18.76 | v0.18.75 | candidata, tipo del setup da accertare |
| orca | Orca | desktop | setup .exe (Inno/NSIS da accertare) | v1.4.297 | v1.4.296 | candidata |
| orca-slicer | OrcaSlicer | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v2.5.3 | v2.5.2 | candidata |
| outline-vpn | Outline VPN | desktop | .exe (tipo da accertare) | v1.10.1 | v1.10.0-2 | candidata, tipo del setup da accertare |
| parabolic | Parabolic | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 2026.5.0 | 2026.4.1 | candidata |
| paseo | Paseo | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.20.2 | v0.20.1 | candidata |
| pinta | Pinta | desktop | .exe (tipo da accertare) | 3.1.2 | 3.1.1 | candidata, tipo del setup da accertare |
| powertoys | Microsoft PowerToys | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.102.3290 | v0.102.3101 | candidata |
| qbittorrent | qBittorrent | desktop | setup .exe (Inno/NSIS da accertare) | release-5.3.1 | release-5.3.0 | candidata |
| raspberry-pi-imager | Raspberry Pi Imager | desktop | .exe (tipo da accertare) | v2.0.12 | v2.0.11.1 | candidata, tipo del setup da accertare |
| rawtherapee | RawTherapee | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 5.13 | 5.12 | candidata |
| restic-browser | Restic Browser | desktop | ZIP portabile (exe alla radice da accertare) | v0.3.3 | v0.3.2 | candidata |
| rizzo-pii | Rizzo-PII | desktop | setup .exe (Inno/NSIS da accertare) | v2.2.0 | v2.1.0 | candidata |
| rnote | Rnote | desktop | setup .exe (Inno/NSIS da accertare) | v0.14.2 | v0.14.1 | candidata |
| rssguard | RSS Guard | desktop | .exe (tipo da accertare) (anche: archivio 7z) | 5.3.0 | 5.2.5 | candidata, tipo del setup da accertare |
| saber | Saber | desktop | setup .exe (Inno/NSIS da accertare) | v1.38.0 | v1.37.2 | candidata |
| seamly | Seamly2D | desktop | ZIP portabile (exe alla radice da accertare) | v2026.12.7.131 | v2026.11.30.131 | candidata |
| sharex | ShareX | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v22.5.0 | v22.4.0 | candidata |
| sigil | Sigil | desktop | setup .exe (Inno/NSIS da accertare) | 2.8.6 | 2.8.1 | candidata |
| simplewall | simplewall | desktop | setup .exe (Inno/NSIS da accertare) | v.3.8.7 | v.3.8.6.1 | candidata |
| sioyek | Sioyek | desktop | ZIP portabile (exe alla radice da accertare) | v2.0.0 | v1.5.0 | candidata |
| softether-vpn-client | SoftEther VPN Client | desktop | .exe (tipo da accertare) | v4.44-9807-rtm | v4.43-9799-beta | candidata, tipo del setup da accertare |
| solvespace | SolveSpace | desktop | .exe (tipo da accertare) | v3.3 | v3.2 | candidata, tipo del setup da accertare |
| sonobus | SonoBus | desktop | .exe (tipo da accertare) | 1.7.2 | 1.7.1 | candidata, tipo del setup da accertare |
| stellarium | Stellarium | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v26.3 | v26.2 | candidata |
| super-productivity | Super Productivity | desktop | setup .exe (Inno/NSIS da accertare) (anche: .exe) | v20.3.2 | v20.2.0 | candidata |
| surge-xt | Surge XT | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | 1.3.4 | 1.3.3 | candidata |
| synfig-studio | Synfig Studio | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v1.5.5 | v1.5.4 | candidata |
| system-informer | System Informer | desktop | setup .exe (Inno/NSIS da accertare) | v4.0.26241.138 | v3.2.25011.2103 | candidata |
| taskexplorer | Task Explorer | desktop | .exe (tipo da accertare) | v2.1.1 | v2.1.0 | candidata, tipo del setup da accertare |
| text-grab | Text Grab | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v4.17.1 | v4.16.0 | candidata |
| textgen | textgen | desktop | ZIP portabile (exe alla radice da accertare) | v4.9 | v4.8 | candidata |
| umi-ocr | Umi-OCR | desktop | .exe (tipo da accertare) | v2.1.5 | v2.1.4 | candidata, tipo del setup da accertare |
| upscayl | Upscayl | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v2.15.0 | v2.11.5 | candidata |
| vibe-transcribe | Vibe | desktop | setup .exe (Inno/NSIS da accertare) | v3.4.0 | v3.3.8 | candidata |
| wxmaxima | wxMaxima | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | Version-26.12.0 | Version-26.10.0 | candidata |
| xournal | Xournal++ | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v1.3.8 | v1.3.7 | candidata |
| zed | Zed | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v1.31.0 | v1.30.2 | candidata |
| zen | Zen | desktop | setup .exe (Inno/NSIS da accertare) | 1.25.1b | 1.25b | candidata |
| zettlr | Zettlr | desktop | .exe (tipo da accertare) | v4.11.0 | v4.10.0 | candidata, tipo del setup da accertare |
| bespoke-synth | Bespoke Synth | desktop | MSI | v1.3.0 | v1.2.1 | cicli-windows-103, si chiude all'avvio (0xC0000005) |
| qview | qView | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | 7.1 | 7.0 | ciclo B 7 dic, ZIP con due cartelle radice |
| sniffnet | Sniffnet | desktop | MSI | v1.6.0 | v1.5.1 | ciclo B 7 dic, nessuna finestra (manca wpcap.dll) |
| sunshine | Sunshine | desktop | MSI (anche: ZIP portabile, archivio 7z) | v2026.914.233613 | v2026.906.222525 | cicli-windows-103, servizio sempre attivo |
| trilium | Trilium Notes | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v0.108.0 | v0.107.0 | ciclo B 7 dic, ZIP con separatori inversi rifiutato |
| ultimaker-cura | UltiMaker Cura | desktop | MSI (anche: .exe) | 5.14.0 | 5.13.0 | cicli-windows-103, «Failed to probe OpenGL» nella VM |
| adguard-home | AdGuard Home | self-hosted | ZIP portabile (exe alla radice da accertare) | v1.0.2 | v1.0.1 | self-hosted: senza finestra |
| backrest | Backrest | self-hosted | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v1.14.1 | v1.14.0 | self-hosted: senza finestra |
| beszel | Beszel | self-hosted | ZIP portabile (exe alla radice da accertare) | v0.21.2 | v0.21.1 | self-hosted: senza finestra |
| casdoor | Casdoor | self-hosted | ZIP portabile (exe alla radice da accertare) | v4.34.0 | v4.33.0 | self-hosted: senza finestra |
| certimate | Certimate | self-hosted | ZIP portabile (exe alla radice da accertare) | v0.4.39 | v0.4.38 | self-hosted: senza finestra |
| ezbookkeeping | ezBookkeeping | self-hosted | ZIP portabile (exe alla radice da accertare) | v2.2.0 | v2.1.1 | self-hosted: senza finestra |
| fleetdm | Fleet Free | self-hosted | MSI (anche: ZIP portabile) | fleet-v4.96.0 | fleet-v4.95.0 | self-hosted: senza finestra |
| memos | Memos | self-hosted | ZIP portabile (exe alla radice da accertare) | 26.11.3 | 26.11.2 | self-hosted: senza finestra |
| navidrome | Navidrome | self-hosted | MSI (anche: ZIP portabile) | v0.65.0 | v0.64.2 | self-hosted: senza finestra |
| netbird | NetBird self-hosted | self-hosted | MSI (anche: setup .exe, ZIP portabile) | v0.85.0 | v0.84.1 | self-hosted: senza finestra |
| pocket-id | Pocket ID | self-hosted | .exe (tipo da accertare) | v2.19.3 | v2.19.2 | self-hosted: senza finestra |
| ragflow | RAGFlow | self-hosted | .exe (tipo da accertare) | v1.1.0 | v1.0.0 | self-hosted: senza finestra |
| sftpgo | SFTPGo Community | self-hosted | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v2.7.6 | v2.7.5 | self-hosted: senza finestra |
| silverbullet | SilverBullet Server | self-hosted | ZIP portabile (exe alla radice da accertare) | 3.0.1 | 3.0.0 | self-hosted: senza finestra |
| v2raya | v2rayA | self-hosted | setup .exe (Inno/NSIS da accertare) (anche: .exe) | v2.5.17 | v2.5.16 | self-hosted: senza finestra |
| velociraptor | Velociraptor | self-hosted | MSI | v0.77.4 | v0.77.3 | self-hosted: senza finestra |
| vibe-kanban | Vibe Kanban | self-hosted | ZIP portabile (exe alla radice da accertare) | v0.1.48.1796459290 | v0.1.47.1795936102 | self-hosted: senza finestra |
| vikunja | Vikunja Open Source | self-hosted | MSI (anche: ZIP portabile, .exe) | v2.8.0 | v2.7.1 | self-hosted: senza finestra |
| webodm | WebODM | self-hosted | setup .exe (Inno/NSIS da accertare) | v4.1.1 | v4.1.0 | self-hosted: senza finestra |
| wekan | WeKan | self-hosted | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v13.49 | v13.48 | self-hosted: senza finestra |
| wgdashboard | WGDashboard | self-hosted | setup .exe (Inno/NSIS da accertare) | v4.3.3 | v4.3.2 | self-hosted: senza finestra |
| zoraxy | Zoraxy | self-hosted | .exe (tipo da accertare) | v3.3.5 | v3.3.5-rc5 | self-hosted: senza finestra |
| calibre | calibre | desktop | MSI (anche: setup .exe) | v9.20.0 | — | manca la versione precedente |
| calibre-web | Calibre-Web | self-hosted | .exe (tipo da accertare) | 0.6.27 | — | manca la versione precedente |
| doop | Doop | desktop | setup .exe (Inno/NSIS da accertare) | desktop-v0.15.2 | — | manca la versione precedente |
| easytier | EasyTier | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v2.6.4 | — | manca la versione precedente |
| ente-auth | Ente Auth | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | ensu-v0.1.23 | — | manca la versione precedente |
| everywhere | Everywhere | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v0.9.0 | — | manca la versione precedente |
| free | FreeCAD | desktop | setup .exe (Inno/NSIS da accertare) (anche: archivio 7z) | 26.3 | — | manca la versione precedente |
| kaneo | Kaneo | self-hosted | .exe (tipo da accertare) | cli-v0.2.0 | — | manca la versione precedente |
| libresprite | LibreSprite | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | v1.3 | — | manca la versione precedente |
| meshroom | Meshroom | desktop | ZIP portabile (exe alla radice da accertare) | v2023.3.0 | — | manca la versione precedente |
| openscad | OpenSCAD | desktop | setup .exe (Inno/NSIS da accertare) (anche: ZIP portabile) | openscad-2021.01 | — | manca la versione precedente |
| prusaslicer | PrusaSlicer | desktop | setup .exe (Inno/NSIS da accertare) | version_2.9.7 | — | manca la versione precedente |
| recordly | Recordly | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v1.4.0 | — | manca la versione precedente |
| syncthing | Syncthing | self-hosted | ZIP portabile (exe alla radice da accertare) | v2.1.7 | — | manca la versione precedente |
| t3code | T3 Code | desktop | ZIP portabile (exe alla radice da accertare) (anche: .exe) | v0.1.15 | — | manca la versione precedente |
| comfyui | ComfyUI | self-hosted | archivio 7z | v0.47.0 | v0.46.0 | solo archivio 7z |
| losslesscut | LosslessCut | desktop | MSIX (anche: archivio 7z) | v3.70.2 | v3.70.1 | solo MSIX |
| dust3d | Dust3D | desktop | — | 1.1.6 | — | da controllare a mano: file `dust3d-1.1.6.zip` |
| photodemon | PhotoDemon | desktop | — | v2025.12 | — | da controllare a mano: file `PhotoDemon-2025.12.zip` |
| aerospace | AeroSpace | desktop | — | — | — | tutte le release recenti sono pre-release |
| azuracast | AzuraCast | self-hosted | — | — | — | tutte le release recenti sono pre-release |
| codenomad | CodeNomad | desktop | — | — | — | tutte le release recenti sono pre-release |
| dittofeed | Dittofeed | self-hosted | — | — | — | tutte le release recenti sono pre-release |
| freeplane | Freeplane | desktop | — | — | — | tutte le release recenti sono pre-release |
| freetube | FreeTube | desktop | — | — | — | tutte le release recenti sono pre-release |
| graphite | Graphite | web | — | — | — | tutte le release recenti sono pre-release |
| karing | Karing | desktop | — | — | — | tutte le release recenti sono pre-release |
| librechat | LibreChat | self-hosted | — | — | — | tutte le release recenti sono pre-release |
| matomo | Matomo On-Premise | self-hosted | — | — | — | tutte le release recenti sono pre-release |
| natron | Natron | desktop | — | — | — | tutte le release recenti sono pre-release |
| nextcloud-files | Nextcloud Files | self-hosted | — | — | — | tutte le release recenti sono pre-release |
| olive | Olive | desktop | — | — | — | tutte le release recenti sono pre-release |
| open-brush | Open Brush | desktop | — | — | — | tutte le release recenti sono pre-release |
| openttd | OpenTTD | desktop | — | — | — | tutte le release recenti sono pre-release |
| openutau | OpenUtau | desktop | — | — | — | tutte le release recenti sono pre-release |
| pock | Pock | desktop | — | — | — | tutte le release recenti sono pre-release |
| ruffle | Ruffle | desktop | — | — | — | tutte le release recenti sono pre-release |
| siyuan | SiYuan | desktop | — | — | — | tutte le release recenti sono pre-release |
| subtitle-edit | Subtitle Edit | desktop | — | — | — | tutte le release recenti sono pre-release |
| ackee | Ackee | self-hosted | — | — | — | nessun file Windows x64 in v3.7.2 |
| addyio | addy.io | self-hosted | — | — | — | nessun file Windows x64 in v1.7.4 |
| aerial | Aerial | desktop | — | — | — | nessun file Windows x64 in v4.2.0 |
| aionui | AionUi | desktop | — | — | — | nessun file Windows x64 in v2.2.2 |
| aliasvault | AliasVault | self-hosted | — | — | — | nessun file Windows x64 in 0.32.0 |
| alpaca | Alpaca | desktop | — | — | — | nessun file Windows x64 in 9.2.5 |
| alttab | AltTab | desktop | — | — | — | nessun file Windows x64 in v11.11.0 |
| amethyst | Amethyst | desktop | — | — | — | nessun file Windows x64 in v0.25.1 |
| apache-superset | Apache Superset | self-hosted | — | — | — | nessun file Windows x64 in superset-helm-chart-0.23.0 |
| arkime | Arkime | self-hosted | — | — | — | nessun file Windows x64 in v6.9.2 |
| audacious | Audacious | desktop | — | — | — | nessun file Windows x64 in audacious-4.6.2 |
| audiobookshelf | Audiobookshelf | self-hosted | — | — | — | nessun file Windows x64 in v2.38.0 |
| authelia | Authelia | self-hosted | — | — | — | nessun file Windows x64 in v4.39.28 |
| authentik-community | authentik Community | self-hosted | — | — | — | nessun file Windows x64 in version%2F2026.11.0 |
| back-in-time | Back In Time | desktop | — | — | — | nessun file Windows x64 in v1.7.0 |
| background-music | Background Music | desktop | — | — | — | nessun file Windows x64 in v0.5.0 |
| bagisto | Bagisto | self-hosted | — | — | — | nessun file Windows x64 in v2.5.2 |
| boring-notch | Boring Notch | desktop | — | — | — | nessun file Windows x64 in v2.7.3 |
| bottles | Bottles | desktop | — | — | — | nessun file Windows x64 in 67.11 |
| bunkerweb | BunkerWeb Community | self-hosted | — | — | — | nessun file Windows x64 in v1.6.19 |
| capso | Capso | desktop | — | — | — | nessun file Windows x64 in v1.2.12 |
| celluloid | Celluloid | desktop | — | — | — | nessun file Windows x64 in v0.30 |
| chartdb | ChartDB | self-hosted | — | — | — | nessun file Windows x64 in v1.21.0 |
| checkmate | Checkmate | self-hosted | — | — | — | nessun file Windows x64 in v4.2.1 |
| clipy | Clipy | desktop | — | — | — | nessun file Windows x64 in 1.4.2 |
| cloudcli | CloudCLI UI | self-hosted | — | — | — | nessun file Windows x64 in v1.37.12 |
| cloudcompare | CloudCompare | desktop | — | — | — | nessun file Windows x64 in v2.13.2 |
| codeedit | CodeEdit | desktop | — | — | — | nessun file Windows x64 in v0.3.6 |
| coolify | Coolify | self-hosted | — | — | — | nessun file Windows x64 in v4.7.10 |
| corteza | Corteza | self-hosted | — | — | — | nessun file Windows x64 in 2026.9.0 |
| coteditor | CotEditor | desktop | — | — | — | nessun file Windows x64 in 7.2.0 |
| cryptpad | CryptPad | self-hosted | — | — | — | nessun file Windows x64 in 2026.10.2 |
| defectdojo-community | DefectDojo Community | self-hosted | — | — | — | nessun file Windows x64 in 3.6.0 |
| dependency-track | OWASP Dependency-Track | self-hosted | — | — | — | nessun file Windows x64 in 5.2.2 |
| dfir-iris | DFIR-IRIS | self-hosted | — | — | — | nessun file Windows x64 in v2.4.29 |
| dockdoor | DockDoor Free | desktop | — | — | — | nessun file Windows x64 in 1.42.5 |
| docmost | Docmost Community | self-hosted | — | — | — | nessun file Windows x64 in v0.98.1 |
| docs | Teedy | self-hosted | — | — | — | nessun file Windows x64 in v1.12 |
| docsgpt | DocsGPT | self-hosted | — | — | — | nessun file Windows x64 in 1.2.0 |
| documenso | Documenso Community | self-hosted | — | — | — | nessun file Windows x64 in v2.22.0 |
| docuseal | DocuSeal Community | self-hosted | — | — | — | nessun file Windows x64 in 3.4.2 |
| dolibarr | Dolibarr | self-hosted | — | — | — | nessun file Windows x64 in 24.0.4 |
| dozer | Dozer | desktop | — | — | — | nessun file Windows x64 in v4.0.0 |
| dozzle | Dozzle | self-hosted | — | — | — | nessun file Windows x64 in v11.6.1 |
| drawdb | drawDB | self-hosted | — | — | — | nessun file Windows x64 in v1.9.0 |
| drawing | Drawing | desktop | — | — | — | nessun file Windows x64 in 1.0.2 |
| easyappointments | Easy!Appointments | self-hosted | — | — | — | nessun file Windows x64 in 1.6.1 |
| easydict | Easydict | desktop | — | — | — | nessun file Windows x64 in 2.28.1 |
| ebook2audiobook | ebook2audiobook | self-hosted | — | — | — | nessun file Windows x64 in v26.12.6 |
| element | Element | desktop | — | — | — | nessun file Windows x64 in v1.12.36 |
| enchanted-llm | Enchanted | desktop | — | — | — | nessun file Windows x64 in v1.8.2 |
| erpnext | ERPNext | self-hosted | — | — | — | nessun file Windows x64 in v14.92.15 |
| espocrm | EspoCRM | self-hosted | — | — | — | nessun file Windows x64 in 10.1.5 |
| etherpad | Etherpad | self-hosted | — | — | — | nessun file Windows x64 in v3.3.24 |
| eul | eul | desktop | — | — | — | nessun file Windows x64 in v1.6.2 |
| euro-office | Euro-Office | self-hosted | — | — | — | nessun file Windows x64 in v9.3.8 |
| excalidraw | Excalidraw | self-hosted | — | — | — | nessun file Windows x64 in v0.18.1 |
| finicky | Finicky | desktop | — | — | — | nessun file Windows x64 in v4.2.2 |
| firefly-iii | Firefly III | self-hosted | — | — | — | nessun file Windows x64 in v6.7.15 |
| flowblade | Flowblade | desktop | — | — | — | nessun file Windows x64 in v2.24.2 |
| foliate | Foliate | desktop | — | — | — | nessun file Windows x64 in 3.3.0 |
| formbricks | Formbricks Community | self-hosted | — | — | — | nessun file Windows x64 in 6.2.7 |
| frappe-crm | Frappe CRM | self-hosted | — | — | — | nessun file Windows x64 in v16.7.0 |
| frappe-helpdesk | Frappe Helpdesk | self-hosted | — | — | — | nessun file Windows x64 in v16.3.0 |
| freefield | Freefield | self-hosted | — | — | — | nessun file Windows x64 in v1.0 |
| freshrss | FreshRSS | self-hosted | — | — | — | nessun file Windows x64 in 1.31.0 |
| frog | Frog | desktop | — | — | — | nessun file Windows x64 in 1.6.0 |
| gatus | Gatus | self-hosted | — | — | — | nessun file Windows x64 in v5.38.0 |
| ghidra | Ghidra | desktop | — | — | — | nessun file Windows x64 in Ghidra_12.2_build |
| ghost | Ghost | self-hosted | — | — | — | nessun file Windows x64 in v6.81.2 |
| gifski | Gifski | desktop | — | — | — | nessun file Windows x64 in v3.0.6 |
| glances | Glances | self-hosted | — | — | — | nessun file Windows x64 in v5.0.0 |
| glpi | GLPI Community | self-hosted | — | — | — | nessun file Windows x64 in 12.0.3 |
| grafana | Grafana OSS | self-hosted | — | — | — | nessun file Windows x64 in v13.3.2 |
| grass-gis | GRASS GIS | desktop | — | — | — | nessun file Windows x64 in 8.5.0 |
| gromit | Gromit-MPX | desktop | — | — | — | nessun file Windows x64 in 1.9.0 |
| hammerspoon | Hammerspoon | desktop | — | — | — | nessun file Windows x64 in 1.1.1 |
| harbor | Harbor | self-hosted | — | — | — | nessun file Windows x64 in v2.15.5 |
| headplane | Headplane | self-hosted | — | — | — | nessun file Windows x64 in v0.8.2 |
| headscale-ui | Headscale UI | self-hosted | — | — | — | nessun file Windows x64 in 2026.03.17 |
| healthchecks | Healthchecks | self-hosted | — | — | — | nessun file Windows x64 in v5.0.3 |
| hermes-agent | Hermes Agent | desktop | — | — | — | nessun file Windows x64 in v0.23.6 |
| heyform | HeyForm | self-hosted | — | — | — | nessun file Windows x64 in v3.0.8 |
| hidden-bar | Hidden Bar | desktop | — | — | — | nessun file Windows x64 in v1.13.4 |
| home-assistant | Home Assistant | self-hosted | — | — | — | nessun file Windows x64 in 2026.12.1 |
| hyperframes | HyperFrames Browser Editor | self-hosted | — | — | — | nessun file Windows x64 in v0.10.22 |
| ice | Ice | desktop | — | — | — | nessun file Windows x64 in 0.11.12 |
| iina | IINA | desktop | — | — | — | nessun file Windows x64 in v1.5.2 |
| immich | Immich | self-hosted | — | — | — | nessun file Windows x64 in v3.4.2 |
| infisical | Infisical Community | self-hosted | — | — | — | nessun file Windows x64 in v0.167.23 |
| input-remapper | Input Remapper | desktop | — | — | — | nessun file Windows x64 in 2.2.1 |
| invidious | Invidious | self-hosted | — | — | — | nessun file Windows x64 in v2.20261114.0 |
| invoiceplane | InvoicePlane | self-hosted | — | — | — | nessun file Windows x64 in v1.7.2 |
| invoiceshelf | InvoiceShelf 2 | self-hosted | — | — | — | nessun file Windows x64 in 2.4.9 |
| jamovi | jamovi | desktop | — | — | — | nessun file Windows x64 in v2.7.30 |
| jellyfin | Jellyfin | self-hosted | — | — | — | nessun file Windows x64 in v12.4 |
| kanboard | Kanboard | self-hosted | — | — | — | nessun file Windows x64 in v1.2.58 |
| kap | Kap | desktop | — | — | — | nessun file Windows x64 in v3.6.0 |
| karabiner-elements | Karabiner-Elements | desktop | — | — | — | nessun file Windows x64 in v17.0.0 |
| karakeep | Karakeep | self-hosted | — | — | — | nessun file Windows x64 in v0.36.0 |
| keila | Keila | self-hosted | — | — | — | nessun file Windows x64 in 0.40.2 |
| keycastr | KeyCastr | desktop | — | — | — | nessun file Windows x64 in v0.11.1 |
| keycloak | Keycloak | self-hosted | — | — | — | nessun file Windows x64 in 26.8.2 |
| kimai | Kimai | self-hosted | — | — | — | nessun file Windows x64 in 2.74.0 |
| kooha | Kooha | desktop | — | — | — | nessun file Windows x64 in v2.3.2 |
| krayin | Krayin CRM | self-hosted | — | — | — | nessun file Windows x64 in v2.2.8 |
| langflow | Langflow | self-hosted | — | — | — | nessun file Windows x64 in v1.13.5 |
| leantime | Leantime | self-hosted | — | — | — | nessun file Windows x64 in v3.17.0 |
| librenms | LibreNMS | self-hosted | — | — | — | nessun file Windows x64 in 26.11.0 |
| librepcb | LibrePCB | desktop | — | — | — | nessun file Windows x64 in 2.1.1 |
| libretranslate | LibreTranslate | self-hosted | — | — | — | nessun file Windows x64 in v1.10.0 |
| liferea | Liferea | desktop | — | — | — | nessun file Windows x64 in v2.0.4 |
| linearmouse | LinearMouse | desktop | — | — | — | nessun file Windows x64 in v0.13.0 |
| listmonk | listmonk | self-hosted | — | — | — | nessun file Windows x64 in v7.0.0-beta.3 |
| live-captions | Live Captions | desktop | — | — | — | nessun file Windows x64 in v0.4.2 |
| live-helper-chat | Live Helper Chat | self-hosted | — | — | — | nessun file Windows x64 in 5.05v |
| loop-macos | Loop | desktop | — | — | — | nessun file Windows x64 in 1.4.2 |
| lulu | LuLu | desktop | — | — | — | nessun file Windows x64 in v4.6.0 |
| maccy | Maccy | desktop | — | — | — | nessun file Windows x64 in 2.8.0 |
| macshot | macshot | desktop | — | — | — | nessun file Windows x64 in v4.4.0 |
| macvim | MacVim | desktop | — | — | — | nessun file Windows x64 in release-184 |
| mailcow-dockerized | mailcow | self-hosted | — | — | — | nessun file Windows x64 in 2026-11b |
| malcolm | Malcolm | self-hosted | — | — | — | nessun file Windows x64 in v26.12.0 |
| markedit | MarkEdit | desktop | — | — | — | nessun file Windows x64 in v1.37.1 |
| mautic | Mautic | self-hosted | — | — | — | nessun file Windows x64 in 7.2.3 |
| meetingbar | MeetingBar | desktop | — | — | — | nessun file Windows x64 in v5.0.0 |
| meshcentral | MeshCentral | self-hosted | — | — | — | nessun file Windows x64 in 1.3.2 |
| misp | MISP | self-hosted | — | — | — | nessun file Windows x64 in v2.5.54 |
| mist | Mist | desktop | — | — | — | nessun file Windows x64 in v0.40 |
| mixpost-lite | Mixpost Lite | self-hosted | — | — | — | nessun file Windows x64 in 2.6.0 |
| mixxx-dj-software | Mixxx DJ Software | desktop | — | — | — | nessun file Windows x64 in 2.5.6 |
| monitorcontrol | MonitorControl | desktop | — | — | — | nessun file Windows x64 in v4.4.0 |
| netalertx | NetAlertX | self-hosted | — | — | — | nessun file Windows x64 in v26.11.1 |
| netbox | NetBox Community | self-hosted | — | — | — | nessun file Windows x64 in v4.7.6 |
| netnewswire | NetNewsWire | desktop | — | — | — | nessun file Windows x64 in iOS-7.3.1-7244 |
| nextcloud-calendar | Nextcloud Calendar | self-hosted | — | — | — | nessun file Windows x64 in v6.7.1 |
| nginx-proxy-manager | Nginx Proxy Manager | self-hosted | — | — | — | nessun file Windows x64 in v2.17.1 |
| node-red | Node-RED | self-hosted | — | — | — | nessun file Windows x64 in 5.0.10 |
| novnc | noVNC | self-hosted | — | — | — | nessun file Windows x64 in v1.7.0 |
| ntopng | ntopng Community | self-hosted | — | — | — | nessun file Windows x64 in 7.0 |
| open-notebook | Open Notebook | self-hosted | — | — | — | nessun file Windows x64 in v1.16.0 |
| opencti | OpenCTI Community | self-hosted | — | — | — | nessun file Windows x64 in 7.261207.0 |
| openinterminal | OpenInTerminal | desktop | — | — | — | nessun file Windows x64 in v2.3.9 |
| openmaic | OpenMAIC | self-hosted | — | — | — | nessun file Windows x64 in v1.6.1 |
| openmtp | OpenMTP | desktop | — | — | — | nessun file Windows x64 in v3.3.0 |
| openobserve | OpenObserve OSS | self-hosted | — | — | — | nessun file Windows x64 in v1.2.0 |
| openproject | OpenProject Community | self-hosted | — | — | — | nessun file Windows x64 in v18.0.1 |
| opensearch-dashboards | OpenSearch Dashboards | self-hosted | — | — | — | nessun file Windows x64 in 3.10.0 |
| opensnitch | OpenSnitch | desktop | — | — | — | nessun file Windows x64 in v1.8.0 |
| opnform | OpnForm Community | self-hosted | — | — | — | nessun file Windows x64 in v2.8.7 |
| osaurus | Osaurus | desktop | — | — | — | nessun file Windows x64 in 1.0.19 |
| pangolin | Pangolin Community | self-hosted | — | — | — | nessun file Windows x64 in 1.28.0 |
| paperless-ngx | Paperless-ngx | self-hosted | — | — | — | nessun file Windows x64 in v3.5.1 |
| passbolt-community | Passbolt Community Edition | self-hosted | — | — | — | nessun file Windows x64 in v5.18.0 |
| penpot | Penpot | self-hosted | — | — | — | nessun file Windows x64 in 2.19.5 |
| pensieve | Pensieve | self-hosted | — | — | — | nessun file Windows x64 in v0.37.0 |
| pi-hole | Pi-hole | self-hosted | — | — | — | nessun file Windows x64 in v6.6 |
| pika-color | Pika | desktop | — | — | — | nessun file Windows x64 in 2.1.1 |
| plakar-community | Plakar Community | self-hosted | — | — | — | nessun file Windows x64 in v1.1.9-rc.2 |
| plane | Plane Community | self-hosted | — | — | — | nessun file Windows x64 in v1.5.1 |
| playcover | PlayCover | desktop | — | — | — | nessun file Windows x64 in 3.1.0 |
| portainer-ce | Portainer Community Edition | self-hosted | — | — | — | nessun file Windows x64 in 2.45.4 |
| portmaster | Portmaster Free | desktop | — | — | — | nessun file Windows x64 in v2.2.9 |
| postiz | Postiz | self-hosted | — | — | — | nessun file Windows x64 in v2.26.2 |
| prestashop | PrestaShop Core | self-hosted | — | — | — | nessun file Windows x64 in 9.2.1 |
| qgis | QGIS | desktop | — | — | — | nessun file Windows x64 in final-4_4_0 |
| quickrecorder | QuickRecorder | desktop | — | — | — | nessun file Windows x64 in 1.6.9 |
| rectangle | Rectangle | desktop | — | — | — | nessun file Windows x64 in v2.0.5 |
| rescuezilla | Rescuezilla | desktop | — | — | — | nessun file Windows x64 in 2.6.2 |
| saleor | Saleor + Dashboard | self-hosted | — | — | — | nessun file Windows x64 in 3.23.53 |
| scummvm | ScummVM | desktop | — | — | — | nessun file Windows x64 in v2026.4.0 |
| sendportal | SendPortal | self-hosted | — | — | — | nessun file Windows x64 in v4.0.0.1 |
| shlink | Shlink + Web Client | self-hosted | — | — | — | nessun file Windows x64 in v5.1.9 |
| shutter-encoder | Shutter Encoder | desktop | — | — | — | nessun file Windows x64 in 20.5 |
| signal-desktop | Signal Desktop | desktop | — | — | — | nessun file Windows x64 in v8.37.0 |
| sillytavern | SillyTavern | self-hosted | — | — | — | nessun file Windows x64 in 1.19.1 |
| simplelogin | SimpleLogin | self-hosted | — | — | — | nessun file Windows x64 in v4.83.9 |
| sketchybar | SketchyBar | desktop | — | — | — | nessun file Windows x64 in v2.24.1 |
| sloth | Sloth | desktop | — | — | — | nessun file Windows x64 in 3.6 |
| speech-note | Speech Note | desktop | — | — | — | nessun file Windows x64 in v4.9.0 |
| stats | Stats | desktop | — | — | — | nessun file Windows x64 in v3.1.3 |
| strawberry-music-player | Strawberry Music Player | desktop | — | — | — | nessun file Windows x64 in 1.2.31 |
| suitecrm | SuiteCRM 7 | self-hosted | — | — | — | nessun file Windows x64 in v7.15.2 |
| sumatrapdf | SumatraPDF | desktop | — | — | — | nessun file Windows x64 in 3.6.1rel |
| swarmui | SwarmUI | self-hosted | — | — | — | nessun file Windows x64 in 0.9.8-Beta |
| swiftbar | SwiftBar | desktop | — | — | — | nessun file Windows x64 in v2.1.1 |
| syncthing-macos | Syncthing for macOS | desktop | — | — | — | nessun file Windows x64 in v2.1.7-1 |
| tailscale-linux | Tailscale per Linux | desktop | — | — | — | nessun file Windows x64 in v1.106.4 |
| technitium-dns-server | Technitium DNS Server | self-hosted | — | — | — | nessun file Windows x64 in v15.6.2 |
| tigervnc | TigerVNC Viewer | desktop | — | — | — | nessun file Windows x64 in v1.16.2 |
| timeshift | Timeshift | desktop | — | — | — | nessun file Windows x64 in master.mint27 |
| timesketch | Timesketch | self-hosted | — | — | — | nessun file Windows x64 in 20261014 |
| trayscale | Trayscale | desktop | — | — | — | nessun file Windows x64 in v0.21.0 |
| tunnelblick | Tunnelblick | desktop | — | — | — | nessun file Windows x64 in v10.0.3 |
| twenty | Twenty Core | self-hosted | — | — | — | nessun file Windows x64 in twenty%2Fv2.70.0 |
| umami | Umami | self-hosted | — | — | — | nessun file Windows x64 in v3.5.1 |
| ungoogled-chromium | Ungoogled Chromium | desktop | — | — | — | nessun file Windows x64 in 158.0.8127.107-1 |
| uptime | Uptime Kuma | self-hosted | — | — | — | nessun file Windows x64 in 2.5.13 |
| utm | UTM | desktop | — | — | — | nessun file Windows x64 in v5.0.9-2 |
| vaultwarden | Vaultwarden | self-hosted | — | — | — | nessun file Windows x64 in 1.37.5 |
| video-downloader | Video Downloader | desktop | — | — | — | nessun file Windows x64 in v0.12.31 |
| videolingo | VideoLingo | self-hosted | — | — | — | nessun file Windows x64 in v3.2.0 |
| virt-manager | Virtual Machine Manager | desktop | — | — | — | nessun file Windows x64 in v5.1.0 |
| virtualbuddy | VirtualBuddy | desktop | — | — | — | nessun file Windows x64 in 2.1-326 |
| vokoscreenng | vokoscreenNG | desktop | — | — | — | nessun file Windows x64 in 4.11.0 |
| vorssaint | Vorssaint | desktop | — | — | — | nessun file Windows x64 in v3.4.6 |
| vorta | Vorta | desktop | — | — | — | nessun file Windows x64 in v0.12.2 |
| warehouse | Warehouse | desktop | — | — | — | nessun file Windows x64 in 2.2.0 |
| wazuh | Wazuh | self-hosted | — | — | — | nessun file Windows x64 in v4.14.11 |
| weknora | WeKnora | self-hosted | — | — | — | nessun file Windows x64 in v0.9.1 |
| wg-easy | WireGuard Easy | self-hosted | — | — | — | nessun file Windows x64 in v15.5.0 |
| wg-portal | WireGuard Portal | self-hosted | — | — | — | nessun file Windows x64 in v2.3.1 |
| whisper-webui | Whisper-WebUI | self-hosted | — | — | — | nessun file Windows x64 in v1.0.8 |
| wiki-js | Wiki.js | self-hosted | — | — | — | nessun file Windows x64 in 3.8.1 |
| woocommerce | WooCommerce | self-hosted | — | — | — | nessun file Windows x64 in 11.3.1 |
| wwdc | WWDC for macOS | desktop | — | — | — | nessun file Windows x64 in 7.5 |
| xbar | xbar | desktop | — | — | — | nessun file Windows x64 in v2.1.7-beta |
| yourls | YOURLS | self-hosted | — | — | — | nessun file Windows x64 in 1.10.6 |
| zammad | Zammad | self-hosted | — | — | — | nessun file Windows x64 in 7.3.1 |
| zitadel | ZITADEL | self-hosted | — | — | — | nessun file Windows x64 in v4.21.0 |
| abiword | AbiWord | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| apostrophe | Apostrophe | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| ardour | Ardour | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| ark | Ark | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| bazaar | Bazaar | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| blender | Blender | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| builder | Builder | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| checkmk-community | Checkmk Community | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| color-palette | Color Palette | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| d-j-dup-backups | Déjà Dup Backups | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| digikam | digiKam | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| dolphin | Dolphin | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| easyeffects | Easy Effects | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| evince | Evince | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| evolution | Evolution | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| file-roller | File Roller | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| filelight | Filelight | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| filezilla | FileZilla | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| firefox | Firefox | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| firmware | Firmware | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| flatseal | Flatseal | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| fractal | Fractal | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| fragments | Fragments | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gcompris | GCompris | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| geary | Geary | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gimp | GIMP | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| glaxnimate | Glaxnimate | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-boxes | GNOME Boxes | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-calculator | GNOME Calculator | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-calendar | GNOME Calendar | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-clocks | GNOME Clocks | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-connections | Connections | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-contacts | GNOME Contacts | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-maps | GNOME Maps | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-sound-recorder | GNOME Sound Recorder | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnome-text-editor | GNOME Text Editor | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| gnu-octave | GNU Octave | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| guacamole | Apache Guacamole | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| homebank | HomeBank | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| icon-library | Icon Library | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| imageoptim | ImageOptim | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| inks | Inkscape | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| iterm2 | iTerm2 | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| itsycal | Itsycal | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| jami | Jami | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kate | Kate | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kbackup | KBackup | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kdenlive | Kdenlive | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kicad | KiCad | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kid3 | Kid3 | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| koko | Koko | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kontact | Kontact | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| krita | Krita | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| kstars | KStars | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| labplot | LabPlot | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| librewolf | LibreWolf | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| loupe | Loupe | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| mission-center | Mission Center | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| neochat | NeoChat | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| odysseus | Odysseus | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| okular | Okular | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| opengame | OpenGame | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| openrgb | OpenRGB | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| openvpn-gui | OpenVPN GUI | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| opnsense | OPNsense Community | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| papers | Papers | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| passwords-and-keys | Passwords and Keys | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| pika-backup | Pika Backup | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| pitivi | Pitivi | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| plausible-ce | Plausible Community Edition | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| qtractor | Qtractor | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| remmina | Remmina | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| rhythmbox | Rhythmbox | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| rizzo-flow | Rizzo Flow | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| scilab | Scilab | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| scribus | Scribus | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| sdnext | SD.Next | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| searxng | SearXNG | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| secrets | Secrets | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| shotwell | Shotwell | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| showtime | Showtime | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| simple-scan | Simple Scan | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| snapshot | Snapshot | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| subtitlecomposer | Subtitle Composer | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| sweethome3d | Sweet Home 3D | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| tenacity | Tenacity | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| tokodon | Tokodon | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| tux-paint | Tux Paint | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| ultravnc | UltraVNC | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| video-trimmer | Video Trimmer | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| videox-fun | VideoX-Fun | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| vlc | VLC | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| voice-studio | VoiceStudio Community | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| wireguard-windows | WireGuard for Windows | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| wireshark | Wireshark | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| workbench | Workbench | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| yakuake | Yakuake | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| zabbix | Zabbix | self-hosted | — | — | — | release non su GitHub o pagina non leggibile |
| zim | Zim | desktop | — | — | — | release non su GitHub o pagina non leggibile |
| zotero | Zotero | desktop | — | — | — | release non su GitHub o pagina non leggibile |

## Digest delle candidate, dei server con pacchetto e delle già provate

File e SHA-256 come pubblicati nella pagina della release; dimensione arrotondata dalla pagina. «non pubblicato»: la pagina di quella release non mostra il digest (GitHub lo calcola solo per i file caricati dopo metà 2025); per queste righe il digest va preso dal file `SHA256SUMS` della release, se c'è, o misurato al ciclo.

| id | Versione | File | SHA-256 | Dimensione |
|---|---|---|---|---|
| activitywatch | v0.14.3 (attuale) | `activitywatch-tauri-v0.14.3-windows-x86_64-setup.exe` | `8b805abf933f1a57b8944f8af8515667cee61ffb82daac8f19e1740a363a5e88` | 42.2 MB |
| activitywatch | v0.14.3 (attuale) | `activitywatch-v0.14.3-windows-x86_64-setup.exe` | `6ce8b3d3b0e5a143047d56489c56423d234b90a41681f3a42724902a7e9653c1` | 80.6 MB |
| activitywatch | v0.14.2 (precedente) | `activitywatch-tauri-v0.14.2-windows-x86_64-setup.exe` | `b8666a2ce290c982fdb46bd9099885f4b9097ea54dfec4aec822dfbf9f0bb70e` | 42.2 MB |
| activitywatch | v0.14.2 (precedente) | `activitywatch-v0.14.2-windows-x86_64-setup.exe` | `86f2cd3c8eb8df1da30706bddee677e2af541a943ae32fbdc7de09135485a054` | 78.8 MB |
| actual | v26.12.0 (attuale) | `Actual-windows-x64.exe` | `d87ecfbf23f592065759a1e87ac148fad8b42fdbb0afc3375c179acdc2fd037c` | 129 MB |
| actual | v26.11.0 (precedente) | `Actual-windows-x64.exe` | `57fec4fd4484fa4fb9ac2dd015b9af581b60a00cd798679921b418bfee118cc2` | 122 MB |
| aiderdesk | v0.95.0 (attuale) | `aider-desk-0.95.0-setup.exe` | `66dacbc1c7fd2184a746729f3ab42fb330032859aad0eaa5a9278d72055de8f7` | 273 MB |
| aiderdesk | v0.94.0 (precedente) | `aider-desk-0.94.0-setup.exe` | `61558e1f953cbc6d1cedf3ec033b2ff2113a17582c6d666feabccdaa0e475df8` | 273 MB |
| amnezia-vpn | 5.1.1.10 (attuale) | `AmneziaVPN_5.1.1.10_windows_x64.exe` | `58ecdebd470cf74b5db081d18f0ab310d618b17f6defb55ce07804493c129d19` | 111 MB |
| amnezia-vpn | 5.1.0.6 (precedente) | `AmneziaVPN_5.1.0.6_windows_x64.exe` | `ed9b3794d90e5979579b05e8cd57721a21755e19bf80a7451221c3bd12995598` | 111 MB |
| angryip | 3.12.2 (attuale) | `ipscan-3.12.2-setup.exe` | `ed6daf48d8648f722900b9eee5d60a73f28715f7b4558050a09e0690aa324c04` | 24 MB |
| angryip | 3.12.1 (precedente) | `ipscan-3.12.1-setup.exe` | `b4dadf7e008012b78ae2ed545eb7965776b0eb05f8b7a1c5158a4e2726b7d872` | 23.9 MB |
| anythingllm | v1.20.0 (attuale) | `AnythingLLMDesktop.exe` | `63dad00f576986d5403a3ff5f354192347ecafdbb885e10168e3d8b77c725f55` | 378 MB |
| anythingllm | v1.19.0 (precedente) | `AnythingLLMDesktop.exe` | `743d10ddf920087b46cd614cafd2e0e31550089405436f00cbd827c43ca4c90a` | 385 MB |
| bleachbit | v6.0.6 (attuale) | `BleachBit-6.0.6-setup-English.exe` | `434f087df0d93feb1b4aadada75d8ce7c05cef4718f2f5504bf953a529494835` | 13.8 MB |
| bleachbit | v6.0.6 (attuale) | `BleachBit-6.0.6-setup.exe` | `a8d27535cdc53e89c21090eabca6026d32c4d385863f8dfc6fc8814bda7881c4` | 14.4 MB |
| bleachbit | v6.0.4 (precedente) | `BleachBit-6.0.4-setup.exe` | `c4cd6bb1f4b163dc28b13cef2995423de69e6776f16387f54943dcc6e7267a6d` | 16.4 MB |
| blockbench | v5.2.4 (attuale) | `Blockbench_x64_5.2.4.zip` | `ae1ca74f750341a80568d6a89fab2ee6edcc73b7f528308bface7789fc740f23` | 123 MB |
| blockbench | v5.2.3 (precedente) | `Blockbench_x64_5.2.3.zip` | `8aa34dfa729b5a68a57d017370559277bd7296f2c351c7f4915f7d2440e68ebb` | 123 MB |
| bolt-diy | v1.0.3 (attuale) | `bolt-1.0.3-win-x64-setup.exe` | `e7504e0b4861a8e4061a2f72a756859a762f9b75f0b8da339884a154f611a845` | 188 MB |
| bolt-diy | v1.0.2 (precedente) | `bolt-1.0.0-win-x64-setup.exe` | `db9d38edfe9fe645562d6ddc6280a44dfa767eb70e8ab3d762250c2b704bc893` | 188 MB |
| cardinal | 26.02 (attuale) | `Cardinal-win64-26.02-installer.exe` | `16f21250fe656fc766f6c1df79c45244bbdf55ffa90ff0c3c3ace9af70cf3e24` | 352 MB |
| cardinal | 26.01 (precedente) | `Cardinal-win64-26.01-installer.exe` | `ec6aafc40f2be2ed5c1333bf7bc7e47a6b5ccebc61a211b60d21977ee8fdb73e` | 351 MB |
| carla | v2.5.10 (attuale) | `Carla-2.5.10-win64.zip` | `56264cd860b3e6e7b29221fb1e46d7d8a288fb001500f830bcd739ec7b115650` | 236 MB |
| carla | v2.5.9 (precedente) | `Carla-2.5.9-win64.zip` | `non pubblicato` | 235 MB |
| celestia | 1.6.4 (attuale) | `celestia-1.6.4.exe` | `non pubblicato` | 36.3 MB |
| celestia | 1.6.3 (precedente) | `celestia-1.6.3.exe` | `non pubblicato` | 36.2 MB |
| chainner | v0.26.1 (attuale) | `chaiNNer-0.26.1-windows-setup.exe` | `03301c9addc5591ec54ec3053302470e67274fd788a852256332ac74eba07e2f` | 150 MB |
| chainner | v0.26.0 (precedente) | `chaiNNer-0.26.0-windows-setup.exe` | `4e3d599df97b41e71b66b8132e7f2bd73c5ce39aee74dc507a659135393ee25e` | 150 MB |
| cherrytree | v1.7.4 (attuale) | `cherrytree_1.7.4.0_win64_setup.exe` | `4ab1fac835b9fccbece2bb7412a28b8ebb133d8b4a4581a10cada4c5b7e2df44` | 93.1 MB |
| cherrytree | v1.7.4 (attuale) | `cherrytree_1.7.4.0_win64_setup_nolatex.exe` | `defca63776356c891be8b77c7b5fad6796956a2abb72e7a0f8dd3c1d47b7ffa8` | 59.2 MB |
| cherrytree | v1.7.3 (precedente) | `cherrytree_1.7.3.0_win64_setup.exe` | `77e5759903afe0ac5fb6d4e83cb4dae1c5416b080675fe5bcbdff098fe90c49f` | 92.7 MB |
| cherrytree | v1.7.3 (precedente) | `cherrytree_1.7.3.0_win64_setup_nolatex.exe` | `b4c8e0a5ef8aa40b9cd9da81dc3e0c819215e666a7452726235a0c70c1500351` | 59.3 MB |
| clash-verge-rev | v2.5.10 (attuale) | `Clash.Verge_2.5.10_x64-setup.exe` | `929da9303b643b80ce309ab29f618e37a5562f515d1fa55ebf5b86c822504450` | 57.3 MB |
| clash-verge-rev | v2.5.10 (attuale) | `Clash.Verge_2.5.10_x64_fixed_webview2-setup.exe` | `63332fbcba7d29bd5c4cb70e944e60a8053979581db7d95911982a9c28db9fa4` | 239 MB |
| clash-verge-rev | v2.5.9 (precedente) | `Clash.Verge_2.5.9_x64-setup.exe` | `bb78a983222ec98d017e77485f324ba994b10d00e4109ae0b54bf28ff8d727aa` | 57.3 MB |
| clash-verge-rev | v2.5.9 (precedente) | `Clash.Verge_2.5.9_x64_fixed_webview2-setup.exe` | `61cd2a36852d590340919c373253e5d1fd3f552172f75bba3590791bbbd2a64b` | 239 MB |
| copyq | v17.0.0 (attuale) | `copyq-17.0.0-setup.exe` | `33585174067273b391df13c0332adb60a3797ec47bfff9c26ff7c26e7dcd85d8` | 18.3 MB |
| copyq | v16.0.0 (precedente) | `copyq-16.0.0-setup.exe` | `f271a1467589ca55cd56d1faf727a4bc34e686b4965ac742854a93be4b186f82` | 18.3 MB |
| czkawka | 12.0.2 (attuale) | `windows_czkawka_gui_gtk_412.zip` | `de7e8a01cf16caf742a2da350f5c9a49477cdc75a63d05d0ea18fd1c50737285` | 84.7 MB |
| czkawka | 12.0.2 (attuale) | `windows_krokiet_on_windows_all_backends.zip` | `e1448221dd5df8c79653e25d094ec138150632a7b1929454648e0015ca4066ac` | 27.4 MB |
| czkawka | 12.0.1 (precedente) | `windows_czkawka_gui_gtk_412.zip` | `402fbf30ff5b8b675305e31b0da49c7e2a424f12fa20b9cb3cfe0c3a67f494c5` | 84.6 MB |
| czkawka | 12.0.1 (precedente) | `windows_krokiet_on_windows_all_backends.zip` | `13f68c9b29b7667caf913c1223dbcdb58e9e51b8a050e00ed1f1fd31508d17b5` | 27.4 MB |
| darktable | release-5.6.2 (attuale) | `darktable-5.6.2-win64.exe` | `7f7a1eabcd0a1b548dcfacac842c8203fc85a4175697fb09f90bb891c8931edd` | 132 MB |
| darktable | release-5.6.2 (attuale) | `darktable-5.6.2-woa64.exe` | `bcb700de8275f894c29ae4ccb5f600412b269bef1a581eecce9bbed697421fcc` | 103 MB |
| darktable | release-5.6.1 (precedente) | `darktable-5.6.1-win64.exe` | `bb15a8e4d24c21097cfdef0a560920f7fa0c05dec93482448dd538f2be02d6c4` | 133 MB |
| darktable | release-5.6.1 (precedente) | `darktable-5.6.1-woa64.exe` | `b215de036ac2b5a7a1a5eaa98c4bd4e4d8b40a8d403e195d923c7541611f2e26` | 105 MB |
| dbeaver-ce | 26.3.0 (attuale) | `dbeaver-ce-26.3.0-windows-x86_64.zip` | `ae9001ee2fc8a7caf37a505289b39c38d0603c5563376acc366c4d723a293797` | 122 MB |
| dbeaver-ce | 26.2.5.2 (precedente) | `dbeaver-ce-26.2.5.2-windows-x86_64.zip` | `c18ce1f6b7bde503a4532eb7a4c5120a41d8546776d45303d7bd1dce806667ea` | 120 MB |
| deepchat | v1.1.5 (attuale) | `DeepChat-1.1.5-windows-x64.exe` | `05b516d273cad3975e03fc005e53ef020748ea0adb852130d8c104e1c091838e` | 391 MB |
| deepchat | v1.1.4 (precedente) | `DeepChat-1.1.4-windows-x64.exe` | `b14fc715e8c496a78fde22b2b3520b0935681ef124f43a4346a6716812d8ab59` | 312 MB |
| deeptutor | v1.7.5 (attuale) | `Open-DeepTutor-Windows-Setup.exe` | `73f5570f1c3d2a737868ad9550f1324d07b10a95c2eea7a7f29fdc0e0029251b` | 486 MB |
| deeptutor | v1.7.5 (attuale) | `Open-DeepTutor-Windows-v1.7.5-Setup.exe` | `73f5570f1c3d2a737868ad9550f1324d07b10a95c2eea7a7f29fdc0e0029251b` | 486 MB |
| deeptutor | v1.7.4 (precedente) | `Open-DeepTutor-Windows-Setup.exe` | `636924fe00f127b05cd287c77301aee7ec4b893fc7307ed6bdfd72f78dccac23` | 471 MB |
| deeptutor | v1.7.4 (precedente) | `Open-DeepTutor-Windows-v1.7.4-Setup.exe` | `636924fe00f127b05cd287c77301aee7ec4b893fc7307ed6bdfd72f78dccac23` | 471 MB |
| deskflow | v1.27.0 (attuale) | `deskflow-1.27.0-win-x64.msi` | `0ca5668c4731f5477d0b189bdb11196a2ca51281985d9d8c0757bf7f3b782d64` | 15.2 MB |
| deskflow | v1.26.0 (precedente) | `deskflow-1.26.0-win-x64.msi` | `25525334fb33c7b6479884a9ef343212c1edafe57c6f39001a435afbb1ea9b02` | 15.1 MB |
| dosbox-staging | v0.83.1 (attuale) | `dosbox-staging-windows-x64-v0.83.1-setup.exe` | `bb474223d1a80c9c4647546adb7fa80495b97418c1e2ca33ca3b10b6dc346c87` | 30.2 MB |
| dosbox-staging | v0.83.0 (precedente) | `dosbox-staging-windows-x64-v0.83.0-setup.exe` | `a3f30b34870c1a3845258bee92f325d0efe22761adce9827820fb86edeac651d` | 31.3 MB |
| dosbox-x | dosbox-x-v2026.12.01-osfree (attuale) | `dosbox-x-windows-2026.12.01-osfree-setup.exe` | `ab30c5e80cc6122da025b2f5f67fca53fa7c7a3d0b6d69c380608ec074b77c48` | 63.3 MB |
| dosbox-x | dosbox-x-v2026.12.01-osfree (attuale) | `dosbox-x-winXP-2026.12.01-osfree-setup.exe` | `f717ad27c6ab4bad1550d55e3e4afa2fceb39802d898f137d94c734249585fca` | 33.4 MB |
| dosbox-x | dosbox-x-v2026.12.01-ai (precedente) | `dosbox-x-winXP-2026.12.01-setup.exe` | `a790a4064f686348af583719e1f2858bdf5399217af7385fa1a0ccde7f50042b` | 52.2 MB |
| dyad | v1.25.0 (attuale) | `dyad-1.25.0.Setup.exe` | `cdf54730c1899f93af6c732bb7d79de23c341cb9c1fecdb2d114ea4638a82331` | 170 MB |
| dyad | v1.24.0 (precedente) | `dyad-1.24.0.Setup.exe` | `05d10498bd487c36b46c47ca137974d7af909b04d1a90f905da7d5720dae0c43` | 170 MB |
| esearch | 15.8.0 (attuale) | `eSearch-15.8.0-win32-x64.zip` | `9d5d16d90cfa54009bed019a4b6d1cf4792989eedb1f82e8525764a7bdb20ec5` | 201 MB |
| esearch | 15.7.1 (precedente) | `eSearch-15.7.1-win32-x64.zip` | `00475573c43245ab22dcc39496b2f5ffca37f6e7b682866aa0f49c4901ac6d73` | 200 MB |
| famistudio | 4.5.4 (attuale) | `FamiStudio454-WinInstaller.zip` | `2f837102154d8c50dd7dcd64d7d191edaf40ed96ea9f9fa57422814d4e8b6c16` | 32.6 MB |
| famistudio | 4.5.4 (attuale) | `FamiStudio454-WinPortableExe.zip` | `a35cfaa75c0585d8e94f5f63872b8375837b1d2550516293bc2f9f49dc85acbc` | 31.1 MB |
| famistudio | 4.5.3 (precedente) | `FamiStudio453-WinInstaller.zip` | `50c4f680360d70323cfedc5f0fac70ce7d2292b803b19765eff6b8ec5dc2b09e` | 32.6 MB |
| famistudio | 4.5.3 (precedente) | `FamiStudio453-WinPortableExe.zip` | `a46b6b53f3e248f4bed83b8ad80412a534a84ce3ce334a8d42b4a9ff123b5373` | 31.1 MB |
| filee | v2.5.0 (attuale) | `Filee-2.5.0-win-Setup.exe` | `08d7f5519f32e3d6635312745164d4cb18836010129108ce1a65e55bd7c781a5` | 143 MB |
| filee | v2.4.1 (precedente) | `Filee-2.4.1-win-Setup.exe` | `abda38bb9c5b00af242ed033e8a47045ede6d8722318126c26abb63c797a97a8` | 132 MB |
| floorp | v12.21.4 (attuale) | `floorp-stub.installer.exe` | `82771672d921d531f9d996ff888c6e1ae5b3ebb3b3baf13c406d115d5c20a43f` | 4.21 MB |
| floorp | v12.21.4 (attuale) | `floorp-windows-x86_64.installer.exe` | `3916228407026eae23afa9afc4637c5e38d025b6fac921f011634151df4e67af` | 113 MB |
| floorp | v12.21.3 (precedente) | `floorp-stub.installer.exe` | `82771672d921d531f9d996ff888c6e1ae5b3ebb3b3baf13c406d115d5c20a43f` | 4.21 MB |
| floorp | v12.21.3 (precedente) | `floorp-windows-x86_64.installer.exe` | `08bf8af00c393fa21b0f6ea393ecc01bda364aeaca9efef1dc9b07577caa6f0f` | 113 MB |
| flow-launcher | v2.1.4 (attuale) | `Flow-Launcher-Setup.exe` | `0e7b4ea82192702a98a10f8ec257c3830f6591b80517d291a83854c0df54fc20` | 97.1 MB |
| flow-launcher | v2.1.3 (precedente) | `Flow-Launcher-Setup.exe` | `fae25a7c9ea72c51aa7591fe1487b4d1c2d51153e306cbf4c9f87620868bf7e1` | 97.1 MB |
| fontforge | 20251009 (attuale) | `FontForge-2025-10-09-Windows-x64.exe` | `548523f08834e344bda69abb759e30c0f84a1a5ef9a5e965eb946d86a11118a3` | 30.3 MB |
| fontforge | 20230101 (precedente) | `FontForge-2023-01-01-Windows.exe` | `non pubblicato` | 22.5 MB |
| friction | v1.0.0 (attuale) | `friction-1.0.0-setup-win64.exe` | `73aaba5a9681d829bf6b06699b1d509902fe5f39890e4c56d681f210f70a271f` | 27.1 MB |
| friction | v1.0.0-rc.3 (precedente) | `friction-1.0.0-rc.3-setup-win64.exe` | `0150c000aa61c8f7d05a8270ffd71f363634e158f618d9a7594fc1e1fb22357b` | 27.2 MB |
| ganttproject | ganttproject-3.4.3400 (attuale) | `ganttproject-3.4.3400.msi` | `5e93d3fc8ac603867b197e932305bf885aec61dcc1025dee80c27f7a8ede9e69` | 168 MB |
| ganttproject | ganttproject-3.3.3330 (precedente) | `ganttproject-3.3.3330.msi` | `b4ac76bbfcfec8434478cf93a12dbd58536bf88a16e2f63c19d56415fcf459cb` | 138 MB |
| geany | 2.1.0 (attuale) | `geany-2.1_setup.exe` | `50c7835b31bc736d0b5e5f894aa8ec08a95185873fb64d29a95727d2859107d8` | 26.9 MB |
| geany | 2.1.0 (attuale) | `geany-2.1_setup_unsigned.exe` | `e7cffcfe86344fcd87dc3bc911e446464a844444a3dc946a99daabbd8877a65a` | 26.9 MB |
| geany | 2.0.0 (precedente) | `geany-2.0_setup.exe` | `non pubblicato` | 21.8 MB |
| ghost-downloader-3 | v4.6.5 (attuale) | `Ghost-Downloader-v4.6.5-Windows-x86_64-Setup.exe` | `b8935d5e38d8c4265955f26f7a0cdb6623ed3f2a3fa04d045903f039415c29de` | 36.6 MB |
| ghost-downloader-3 | v4.6.4 (precedente) | `Ghost-Downloader-v4.6.4-Windows-x86_64-Setup.exe` | `128797ec364a8f46edcb5888a7d69162794dde34de5fc0cf5bbf5883b8fe046a` | 36.6 MB |
| github-desktop | release-3.7.2 (attuale) | `GitHubDesktopSetup-x64.msi` | `0eff41bcee2223b921731dfccb3ab40ddfbcf3237976c40b9bc08c3081c72539` | 276 MB |
| github-desktop | release-3.7.1 (precedente) | `GitHubDesktopSetup-x64.msi` | `75aa838ab0956a5c28e4f34a3bfee26d5e7eed115000146513766c2d1a2f06a1` | 276 MB |
| gnucash | 5.17 (attuale) | `gnucash-5.17.setup.exe` | `a3e8049755e536f647640762a483ebe1b6c79cc50cc81a746fa64a404e98d271` | 176 MB |
| gnucash | 5.16 (precedente) | `gnucash-5.16.setup.exe` | `405930f8ae3e943c2b8f0a6ca3336e62922ad041384706f1688823c2135b7d2c` | 176 MB |
| goxel | v0.15.1 (attuale) | `goxel-0.15.1-windows.zip` | `non pubblicato` | 3.07 MB |
| goxel | v0.15.0 (precedente) | `goxel-0.15.0-windows.zip` | `non pubblicato` | 2.97 MB |
| gpt4all | v3.10.0 (attuale) | `gpt4all-installer-win64-arm-v3.10.0.exe` | `non pubblicato` | 303 MB |
| gpt4all | v3.10.0 (attuale) | `gpt4all-installer-win64-v3.10.0.exe` | `non pubblicato` | 710 MB |
| gpt4all | v3.9.0 (precedente) | `gpt4all-installer-win64-arm-v3.9.0.exe` | `non pubblicato` | 303 MB |
| gpt4all | v3.9.0 (precedente) | `gpt4all-installer-win64-v3.9.0.exe` | `non pubblicato` | 710 MB |
| gui-for-singbox | v1.29.0 (attuale) | `GUI.for.SingBox-windows-386.zip` | `8135a7230f785a0f7b98d9544bea5569b69b1feaba6e5d15d03c94fe035c6c67` | 6.08 MB |
| gui-for-singbox | v1.29.0 (attuale) | `GUI.for.SingBox-windows-amd64.zip` | `8af71af43e25ddfe5e4f60e264efa46e94968d84ff9fbf81e477e746e03d2a95` | 6.2 MB |
| gui-for-singbox | v1.28.1 (precedente) | `GUI.for.SingBox-windows-386.zip` | `c57c5bde567ba8809f664f7f68ccd7fa596aa199369218263207506cbaa34922` | 6.01 MB |
| gui-for-singbox | v1.28.1 (precedente) | `GUI.for.SingBox-windows-amd64.zip` | `b281ae02d8a83bb5df154de175b110d109ce781750b6f6bd8e66d223bb2331e3` | 6.12 MB |
| handbrake | 1.11.2 (attuale) | `HandBrake-1.11.2-x86_64-Win_GUI.zip` | `a8b9e38b085da2ed7309868bdf8b49a900453946d25d58612071957f21eebd27` | 33.3 MB |
| handbrake | 1.11.2 (attuale) | `HandBrakeCLI-1.11.2-win-x86_64.zip` | `80bfe8d5f5d11cc3ef76b834add3ed4e82dee6523ffeb435c283f88b1a21f09d` | 24.5 MB |
| handbrake | 1.11.2 (attuale) | `LibHB-1.11.2-win-x86_64.zip` | `d9bd679822f2c313f4918e7833eb2f57a9d2ceeb7ed0152343bc99c9cb44bdb0` | 25 MB |
| handbrake | 1.11.1 (precedente) | `HandBrake-1.11.1-x86_64-Win_GUI.zip` | `2755446dd27a5276bbf6f32e78af44dba0c36a0d801e00bf2f4374fd21e2f5a7` | 33.3 MB |
| handbrake | 1.11.1 (precedente) | `HandBrakeCLI-1.11.1-win-x86_64.zip` | `83f7600fb14375d1a6cb96c37d9ee20a2832afe4ce1d5453a490e08ff5859863` | 24.5 MB |
| handbrake | 1.11.1 (precedente) | `LibHB-1.11.1-win-x86_64.zip` | `40441151746af458c18562b062e9241a68490c8cb22a68746309be70291fda00` | 25 MB |
| hydrogen | 1.2.7 (attuale) | `Hydrogen-1.2.7-win64.exe` | `ae3b9d31b5e65ddf127c7aabb56a6f39cc85cb714729a74ce65acfe97623220c` | 45 MB |
| hydrogen | 1.2.6 (precedente) | `Hydrogen-1.2.6-win64.exe` | `4c0c198de0e939a956ffaa526dd289aee51d4840de60127c761498ccf92ac94c` | 44.7 MB |
| hydrus | v697 (attuale) | `Hydrus.Network.697.-.Windows.-.Installer.exe` | `50b77b9bb671e069ed7f0d3855f76e7661eec39b5d8f2fce42eaad5c6b9cff0c` | 250 MB |
| hydrus | v696 (precedente) | `Hydrus.Network.696.-.Windows.-.Installer.exe` | `6305d829c108ecdd52a773132638894d15827cfc187c5814d3b32cdd28d66d34` | 250 MB |
| invoke-community | v1.9.0-post.1 (attuale) | `Invoke-Community-Edition-Setup-1.9.0-post.1.exe` | `6c91005bd1d2ee16f85856d9832e3c535dc77cd65c35fb9992a368f9b57a0715` | 108 MB |
| invoke-community | v1.9.0-post.1 (attuale) | `Invoke.Community.Edition.Setup.latest.exe` | `6c91005bd1d2ee16f85856d9832e3c535dc77cd65c35fb9992a368f9b57a0715` | 108 MB |
| invoke-community | v1.8.5 (precedente) | `Invoke-Community-Edition-Setup-1.8.5.exe` | `922c321752e27d38fcb6b1867e2eba6889959811819c2562896bd01f38aca2c1` | 108 MB |
| invoke-community | v1.8.5 (precedente) | `Invoke.Community.Edition.Setup.latest.exe` | `922c321752e27d38fcb6b1867e2eba6889959811819c2562896bd01f38aca2c1` | 108 MB |
| jan | v0.8.8 (attuale) | `Jan_0.8.8_x64-setup.exe` | `08aca371733b76200e44e95d677cdd15e96609f86f919de57b97a5358ca21e9b` | 545 MB |
| jan | v0.8.7 (precedente) | `Jan_0.8.7_x64-setup.exe` | `d44c587c53e6eff8c00a01c171d23eff31d3a4ecaa88936c0d253b0bd5248952` | 534 MB |
| jellyfin-desktop | v1.12.0 (attuale) | `JellyfinMediaPlayer-1.12.0-windows-x64-legacy.exe` | `non pubblicato` | 149 MB |
| jellyfin-desktop | v1.12.0 (attuale) | `JellyfinMediaPlayer-1.12.0-windows-x64.exe` | `non pubblicato` | 149 MB |
| jellyfin-desktop | v1.11.1 (precedente) | `JellyfinMediaPlayer-1.11.1-windows-x64.exe` | `non pubblicato` | 149 MB |
| jitsi-meet | v2026.10.0 (attuale) | `jitsi-meet.exe` | `30e56ea530efd1eeee44ef9ef9f8db9e3d2890f1543024574de5d56bffe5d9dc` | 308 MB |
| jitsi-meet | v2026.8.0 (precedente) | `jitsi-meet.exe` | `7879fd567241dc741ffce9cbc3ab6d52a52a2f2142a24a39d28dd091ac6c54e2` | 274 MB |
| joplin | v3.7.24 (attuale) | `Joplin-Setup-3.7.24.exe` | `9b528527bf24c4657c35052309437d2798c2ab38f80e32b66f0dedb8daeb3ec9` | 352 MB |
| joplin | v3.7.22 (precedente) | `Joplin-Setup-3.7.22.exe` | `ee11551239e7d680f76c6a4ddbc2362dda850981904fdb365298e4d43bf1df4d` | 352 MB |
| koboldcpp | v1.126.2 (attuale) | `koboldcpp-nocuda.exe` | `6943814a54ffdbf7b28d9097882cce866bbca237c35598ba91881932bf2234ac` | 87.5 MB |
| koboldcpp | v1.126.2 (attuale) | `koboldcpp-oldpc.exe` | `17d58a64624270fb1789b10ee753f5a0bd93f5bb176ea43840c942b91a873ebc` | 485 MB |
| koboldcpp | v1.126.2 (attuale) | `koboldcpp.exe` | `2307290b5dd7d8a2c37975344627a10af892393c8dcf9a565ebe49b3e4406847` | 630 MB |
| koboldcpp | v1.125.1 (precedente) | `koboldcpp-nocuda.exe` | `eb2bf8f8ef81745592c8a3d6032676871ffe708e17c6cd3e6698484b8605c5f4` | 88.9 MB |
| koboldcpp | v1.125.1 (precedente) | `koboldcpp-oldpc.exe` | `2f37eaf5f5768307672ee4c5819de4aab16f49c8abdd1f3ea5010c8b88443408` | 480 MB |
| koboldcpp | v1.125.1 (precedente) | `koboldcpp.exe` | `7c5b28ef064a8e3671884947bb6814215b6b78d77ac41ee5e44caa71f3d7d5a9` | 629 MB |
| lazpaint | v7.3 (attuale) | `lazpaint7.3_setup_win32_win64.exe` | `non pubblicato` | 13.5 MB |
| lazpaint | v7.2.2 (precedente) | `lazpaint7.2.2_setup_win32_win64.exe` | `non pubblicato` | 13.2 MB |
| leocad | v26.09 (attuale) | `LeoCAD-Windows-26.09.exe` | `700f51718a2ad46ea2072df5b4c6a83ec1b1c554cfc9cd8e8bfe9f6bb32bb0a4` | 174 MB |
| leocad | v25.09 (precedente) | `LeoCAD-Windows-25.09.exe` | `aef1c5d032a84208006883666b6714c26c9095392790f8d3a1c345646f2152e5` | 163 MB |
| librecad | v2.2.1.6 (attuale) | `LibreCAD-v2.2.1.6-msvc.exe` | `d55588f6bbe59e2512ef0f1681246cfff302b0ee78d9dc69b709f51fc917c207` | 66.9 MB |
| librecad | v2.2.1.6 (attuale) | `LibreCAD-v2.2.1.6-win64-msvc.exe` | `0cd876d0e3fbfcdcdb85e5019080aca243908f4ad5c3b3c93a55ee9ba154f95b` | 80.7 MB |
| librecad | v2.2.1.5 (precedente) | `LibreCAD-v2.2.1.5-msvc.exe` | `7af37e61badaa4b9215f182cc843e0075cb976eb79d2ac59bf9dd77d56516261` | 38.1 MB |
| librecad | v2.2.1.5 (precedente) | `LibreCAD-v2.2.1.5-win64-msvc.exe` | `738912fea40aca934689444af9c5cd281572417983cc081c204fe6c779f6941d` | 51.8 MB |
| lmms | v1.2.2 (attuale) | `lmms-1.2.2-win64.exe` | `non pubblicato` | 35.1 MB |
| lmms | v1.2.1 (precedente) | `lmms-1.2.1-win64.exe` | `non pubblicato` | 33.5 MB |
| localai | v5.2.0 (attuale) | `LocalAI-Launcher-Setup-x64.exe` | `37228c948ff42c1dd9957c7e2c3a9ea791183056f6089137f14d604601f6c22b` | 116 MB |
| localai | v5.1.1 (precedente) | `LocalAI-Launcher-Setup-x64.exe` | `26fdf0ea322ae5ddf86e2eaf4894319e3f63c58a4ba9ecef720e0aec70f701ef` | 116 MB |
| magpie | v0.1.5916 (attuale) | `magpie-cli-windows-amd64.exe` | `55ad286547511a1e73e239abd7abddef5cda290e948617bdfce905ff2aa647bc` | 99.8 MB |
| magpie | v0.1.5916 (attuale) | `magpie-windows-amd64.exe` | `f1f31727c493b13e5d490802e84d85dfbea4dfa86156c4c1d13d85ce30c3668e` | 113 MB |
| magpie | v0.1.5915 (precedente) | `magpie-cli-windows-amd64.exe` | `ec7c6613bc9b070ccced604f94c422f3f5598067447800f47aa750c6f30f3fbd` | 99.8 MB |
| magpie | v0.1.5915 (precedente) | `magpie-windows-amd64.exe` | `608fb37fb15fb11bb79e4534ed0358f1122d6e5a7827e3cb9227f246e4177dc5` | 113 MB |
| mandelbulber | 2.35 (attuale) | `Mandelbulber2-v2.35-Setup.exe` | `e8dff8d1c8b2f6576903241d915bbc2f37f60187c79ba6f2301f9068d66f6b96` | 235 MB |
| mandelbulber | 2.34 (precedente) | `Mandelbulber2-v2.34.2-Setup.exe` | `0929eab9126f759dc8a9a7c64c579e8cd3bac92bb923e5c93d516dc97996f3a2` | 144 MB |
| mesh-lab | MeshLab-2025.07 (attuale) | `MeshLab2025.07-windows_x86_64.zip` | `29d2108b57189a7bb8cda1138255f3e24017ee9beb1fcc5a821d0936574769d0` | 75.9 MB |
| mesh-lab | MeshLab-2025.07 (attuale) | `MeshLab2025.07d-windows_x86_64.zip` | `c577e40510944f83471d07314ff8f6d27b207ca9781abf7c81763697dfc5bd21` | 76 MB |
| mesh-lab | MeshLab-2023.12 (precedente) | `MeshLab2023.12-windows.zip` | `non pubblicato` | 75.4 MB |
| mesh-lab | MeshLab-2023.12 (precedente) | `MeshLab2023.12d-windows.zip` | `non pubblicato` | 75.5 MB |
| mister-download-manager | v0.5.2 (attuale) | `MisterDownloadManager-0.5.2-setup.exe` | `a8c9586fd6e9c6385e3b85242bb658e029be1b9d81ed0911200e272c380ec31d` | 16.3 MB |
| mister-download-manager | v0.5.0 (precedente) | `MisterDownloadManager-0.5.0-setup.exe` | `b9d38c1279bb9f28cfd0d82b116d55cd31da3c885d5c4a2fd6b422e9117682a9` | 16.2 MB |
| money-manager-ex | v1.9.4 (attuale) | `mmex-1.9.4-win64-portable.zip` | `f43c52390d7d8fc98a9552ac438b92fd7569324a2b5f7817ae80c040320b221d` | 28 MB |
| money-manager-ex | v1.9.3 (precedente) | `mmex-1.9.3-win64-portable.zip` | `6a78ac925b81289549bfd8b5cc9de7f7a6d9c971154f10522197c34242e1b0ac` | 28 MB |
| mpv | v0.42.0 (attuale) | `libmpv-v0.42.0-x86_64-w64-mingw32-gpl.zip` | `b99e0d183024ae479d1b36a93fa262c0297dfb025b99715b98da377ffb6c2913` | 62.7 MB |
| mpv | v0.42.0 (attuale) | `libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip` | `8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce` | 53.7 MB |
| mpv | v0.42.0 (attuale) | `mpv-v0.42.0-x86_64-pc-windows-msvc-pdb.zip` | `b2f53d946ad71902b157b9ad9956a8cb912418e300f2a4a0d6cb43076e455943` | 52.5 MB |
| mpv | v0.42.0 (attuale) | `mpv-v0.42.0-x86_64-pc-windows-msvc.zip` | `8dd69cbab079086765fa5d873c09513b2834b85d146c1301718a757e8c0595ef` | 27.4 MB |
| mpv | v0.42.0 (attuale) | `mpv-v0.42.0-x86_64-w64-mingw32-full.zip` | `c7d4ff6a67dd33659f71d81efa56335fea2213c7522fd67235f3abf0d9ea1dbd` | 62.7 MB |
| mpv | v0.41.0 (precedente) | `mpv-v0.41.0-x86_64-pc-windows-msvc.zip` | `4e197f729f5071c6772f35fffd96e0f36e3e8a044bd9479b136bb09b7c6a80ff` | 73.6 MB |
| mpv | v0.41.0 (precedente) | `mpv-v0.41.0-x86_64-w64-mingw32.zip` | `a49811c0752c108b8260636f9c6f6fcb97406641c98b30f1e7b500dfb20177de` | 37.2 MB |
| mullvad-browser | 16.0.3 (attuale) | `mullvad-browser-windows-x86_64-16.0.3.exe` | `22d99048713e00ca8d5094feade7363f7c7653b131424df7149f419dc87ca530` | 105 MB |
| mullvad-browser | 16.0.2 (precedente) | `mullvad-browser-windows-x86_64-16.0.2.exe` | `d2f8c8e98e619c1ac8cbae56ce4f5d0f599fd65f674ca4c9408bdf9be8ac35af` | 105 MB |
| musicbrainz-picard | release-3.0.6 (attuale) | `picard-setup-3.0.6.exe` | `fda9c393df094fb65b8224ca668f5f437460985a9d23706ff85ba83116c285d6` | 61.9 MB |
| musicbrainz-picard | release-3.0.5 (precedente) | `picard-setup-3.0.5.exe` | `9af6baa80c39d59bf8f1c0759d0b4d015256963bd7e44437a4eda8221b37fe3c` | 61.8 MB |
| nicotine | 3.3.11 (attuale) | `flatpak-x86_64-package.zip` | `3c35762d017020624bd934a7a0e178c47e49f5517714dee228235df94661a0bf` | 1.93 MB |
| nicotine | 3.3.11 (attuale) | `snap-x86_64-package.zip` | `caa8a77f1f16a1b5da2f32c148fdfdb5bc5b853cfced90a91791d6536ec4c026` | 7.62 MB |
| nicotine | 3.3.11 (attuale) | `windows-x86_64-installer.zip` | `27508b0e5ca496a998011855afa120f8eebc6d34828e5f445d172318a4715733` | 29.2 MB |
| nicotine | 3.3.11 (attuale) | `windows-x86_64-package.zip` | `4924f9f60c6b1a60e9fe62f5e94a4289058c6826cc7ee33f26ca43dea8ca8608` | 38 MB |
| nicotine | 3.3.10 (precedente) | `windows-x86_64-installer.zip` | `non pubblicato` | 39.3 MB |
| nicotine | 3.3.10 (precedente) | `windows-x86_64-package.zip` | `non pubblicato` | 37.9 MB |
| nimbalyst | v0.85.2 (attuale) | `Nimbalyst-Windows-x64.exe` | `3a1a4005ea5a8008b5558feb9f04af06cf0e694b0bc14bad303511e03d449c6b` | 453 MB |
| nimbalyst | v0.85.2 (attuale) | `Nimbalyst-Windows.exe` | `3a1a4005ea5a8008b5558feb9f04af06cf0e694b0bc14bad303511e03d449c6b` | 453 MB |
| nimbalyst | v0.84.5 (precedente) | `Nimbalyst-Windows-x64.exe` | `dbf2c435574ed5b115dd655bc3e5b270362009c1fada260e3268ed10fb7b885c` | 463 MB |
| nimbalyst | v0.84.5 (precedente) | `Nimbalyst-Windows.exe` | `dbf2c435574ed5b115dd655bc3e5b270362009c1fada260e3268ed10fb7b885c` | 463 MB |
| notepadnext | v0.15 (attuale) | `NotepadNext-v0.15-Installer.exe` | `e867a0809a5b99272f60e2207852165e3d7939656157784d648fec7acfef3d1e` | 10.4 MB |
| notepadnext | v0.14 (precedente) | `NotepadNext-v0.14-Installer.exe` | `bd344d08c8cf0f6b6fc1d393b8d28e9f087df67d6e41527f5c9fb1719773e212` | 10.4 MB |
| nuclear | player%401.58.0 (attuale) | `Nuclear_1.58.0_x64_en-US.msi` | `9f8490e6d611bdbf3e42e089a30af198e9f40699dd33bcdd755b171072daf6ce` | 20.7 MB |
| nuclear | player%401.57.0 (precedente) | `Nuclear_1.57.0_x64_en-US.msi` | `f4ce98e240d02244a840ba333b5ceb5a2741f3f719b8382d427c4bce3aeb3051` | 20.5 MB |
| nvda | release-2026.3.2 (attuale) | `nvda_2026.3.2.exe` | `daf2abfe6f94ba4cb842d39f1a65224a6c6954ad1cb965332d554b70169bd13e` | 67 MB |
| nvda | release-2026.3.1 (precedente) | `nvda_2026.3.1.exe` | `6f80a5b0ca720a7d0d314b5be212f37388bbe81a1107ac3298c1821a1cd3f052` | 66.7 MB |
| obs | 33.0.3 (attuale) | `OBS-Studio-33.0.3-Windows-x64-Installer.exe` | `700be33c01468c2a1e43820bbcc49ba914f570f0f82250022bb680fba43b2a67` | 185 MB |
| obs | 33.0.2 (precedente) | `OBS-Studio-33.0.2-Windows-x64-Installer.exe` | `45bdacae241b3773bbf546cea11ebab219deb8c58f8b0ccd5b9fdae2e35966bc` | 185 MB |
| ollama | v0.40.21 (attuale) | `OllamaSetup.exe` | `613c3d713a2b2e40a24782a96a36748260e147c847d7be2d38a1666752db5cd2` | 1.89 GB |
| ollama | v0.40.20 (precedente) | `OllamaSetup.exe` | `9bad5bb70e724b74c084e924fc4e89e99aafca0f90b6dee95c39b05dd58edd26` | 1.84 GB |
| openboard | v1.7.7 (attuale) | `OpenBoard_Installer_1.7.7.exe` | `0b3e703f5d2971ca2ce68bf7203428d74426d4eb7c1447c728f590b4efaafac9` | 197 MB |
| openboard | v1.7.6 (precedente) | `OpenBoard_Installer_1.7.6.exe` | `3d0e3f2c60c9b8c0b9adcaab1cae0e622880e7e04382f61fd952f2ce4beec99c` | 196 MB |
| openchamber | v2.9.0 (attuale) | `OpenChamber-2.9.0-win-x64.exe` | `08bc590cd24d829376490a15d2066371576186bf25dcee41a78e58d96dc39220` | 163 MB |
| openchamber | v2.8.2 (precedente) | `OpenChamber-2.8.2-win-x64.exe` | `65894499bcf8867e2fd895eb54d8a0a49272335d0f1ad10e3fc87e412819bbb1` | 151 MB |
| openclaw | v2026.12.4 (attuale) | `OpenClaw-2026.12.4-x86_64.dSYM.zip` | `07cec13d8426eccbde78bf9d86693c9cf84a3fe5f918c962c9184b4cb29c757b` | 47.8 MB |
| openclaw | v2026.12.4 (attuale) | `OpenClaw-2026.12.4-x86_64.zip` | `910ce62eb15535cd90f0bf33e55302cdf7a7fe86a67b8dcf5b6de8c888f8edf2` | 337 MB |
| openclaw | v2026.12.3 (precedente) | `OpenClaw-2026.12.3-x86_64.dSYM.zip` | `5053e57b977c4d06ea034f77d0fb7e9e65ad5f9c1d05c8234539a90ecd56a841` | 47.8 MB |
| openclaw | v2026.12.3 (precedente) | `OpenClaw-2026.12.3-x86_64.zip` | `3e138b1d250b401bbd91ed2264a47e560e676f542c8388c68f133e81d9e7d1d9` | 336 MB |
| opencode | v2.4.5 (attuale) | `opencode-windows-x64-baseline.zip` | `ed2ae9dc00d7f268bc96f456eb4d61297a0001a12d3eeaf87dd115bffc9bb0a8` | 129 MB |
| opencode | v2.4.5 (attuale) | `opencode-windows-x64.zip` | `81c16317fe4edc8cdc550219b059cf57baa585bbf63c0233700add9eefe04c20` | 129 MB |
| opencode | v2.4.4 (precedente) | `opencode-windows-x64-baseline.zip` | `d4bfb040fc558f7fa7ebd77319e2aa2fdea9f847cce765a77b852b25d70b12ae` | 127 MB |
| opencode | v2.4.4 (precedente) | `opencode-windows-x64.zip` | `17b890858f5d13a1adca08bacaf866d15baa63c46cf68ff9309493989a7ffa2d` | 127 MB |
| openhands-canvas | v1.50.0 (attuale) | `OpenHands-Agent-Canvas-Setup-1.50.0.exe` | `993d1a91464c2ecaba727f4313e8e971308e649cbc0de152fef7126af1859ceb` | 161 MB |
| openhands-canvas | v1.49.0 (precedente) | `OpenHands-Agent-Canvas-Setup-1.49.0.exe` | `783d13a09662acacc8632ffa62b6961a61887b18fcced58d9728c42c97e0bbd6` | 161 MB |
| openmausbot | v0.1.198 (attuale) | `OpenMausBot-0.1.198-setup.exe` | `a1675d44387cd4767a51c5ee8b598ce9e3187e1ca70ac356496ec7cab9b240bd` | 264 MB |
| openmausbot | v0.1.198 (attuale) | `OpenMausBot-setup.exe` | `a1675d44387cd4767a51c5ee8b598ce9e3187e1ca70ac356496ec7cab9b240bd` | 264 MB |
| openmausbot | v0.1.197 (precedente) | `OpenMausBot-0.1.197-setup.exe` | `dcf6dacdd5460f09e9fdb6991b85d0ec88d7347c0b5f2865df0134102a9ddb1f` | 263 MB |
| openmausbot | v0.1.197 (precedente) | `OpenMausBot-setup.exe` | `dcf6dacdd5460f09e9fdb6991b85d0ec88d7347c0b5f2865df0134102a9ddb1f` | 263 MB |
| openorienteering-mapper | v0.9.6 (attuale) | `OpenOrienteering-Mapper-0.9.6-Windows-x64.zip` | `c4664586b8e26fa6f9b5c574a1ecbd849209715ec79d2b8163090b2319853dae` | 42.3 MB |
| openorienteering-mapper | v0.9.5 (precedente) | `OpenOrienteering-Mapper-0.9.5-Windows-x64.zip` | `non pubblicato` | 40.5 MB |
| openra | release-20250330 (attuale) | `OpenRA-release-20250330-x64-winportable.zip` | `non pubblicato` | 69.7 MB |
| openra | release-20250303 (precedente) | `OpenRA-release-20250303-x64-winportable.zip` | `non pubblicato` | 69.7 MB |
| openrefine | 3.10.1 (attuale) | `openrefine-win-with-java-installer-3.10.1.exe` | `c987734b79f6b5d22e6cef7e03cebfe9d2d938d7d3812e890b6974232bafa080` | 165 MB |
| openrefine | 3.10.0 (precedente) | `openrefine-win-with-java-installer-3.10.0.exe` | `2e979e4a301d5e4173ff8a5cbf4e24d0d0014a0bc3e42737df703823a42f8c76` | 165 MB |
| openscreen | v2.4.0 (attuale) | `Openscreen.Setup.2.4.0-x64.exe` | `0dd637c78b9d29bfe124ef9bad9adb9f87bf44bc2a65ddac2fc3df3b33c73562` | 171 MB |
| openscreen | v2.3.0 (precedente) | `Openscreen.Setup.2.3.0-x64.exe` | `3a27a687587a509e53c25fddb4fc67ce28ad8c8a48d65479f7c27d24cfc3becc` | 171 MB |
| openshot-video-editor | v4.3.0 (attuale) | `OpenShot-v4.3.0-x86_64.exe` | `c46c422db99de8332f05530746f9986e4776f5a08c979c1738cfa232e765c6e7` | 238 MB |
| openshot-video-editor | v4.1.1 (precedente) | `OpenShot-v4.1.1-x86_64.exe` | `6c18abf951a798b536b07aa88f78d62eb55345903699b429b08322323c049690` | 237 MB |
| opentabletdriver | v0.6.8.1 (attuale) | `OpenTabletDriver-0.6.8.1_win-x64.zip` | `a41d719621cc05f5987c251a5d35099a5d751f1ba2f454652b1aa2b87376f8bd` | 10.5 MB |
| opentabletdriver | v0.6.8 (precedente) | `OpenTabletDriver-0.6.8_win-x64.zip` | `316334c2ac2071dbe26fde61a583d21f4f71a8437a42aa03b2337b5a97e5d1bc` | 10.5 MB |
| opentoonz | v1.8.0 (attuale) | `OpenToonzSetup.exe` | `bd678a03d2725522346bf5a055a7bc44ded6537957efb0026bfd875d3ac061d0` | 57 MB |
| opentoonz | v1.8.0rc (precedente) | `OpenToonzSetup.exe` | `80084739d1dd12e639629d2eb1bdd70d779b42ea716367f6897d50b4514ada31` | 57 MB |
| openwhispr | v1.12.5 (attuale) | `OpenWhispr-Setup-1.12.5.exe` | `6867dd707d24d960be383db2487166bfdfada5e6893c8555b635517f84bc8a89` | 269 MB |
| openwhispr | v1.12.2 (precedente) | `OpenWhispr-Setup-1.12.2.exe` | `f21ddbacbdfed618d9982b6c98bd849195711ad8f2d25336ec8aa3a7f3f33f6e` | 268 MB |
| openwork-desktop | v0.18.76 (attuale) | `openwork-cloud-win-x64-0.18.76.exe` | `3ce9ea212bdd611f6edadde30964869f282ebc38dbbb78544ab525bd0d643bd4` | 334 MB |
| openwork-desktop | v0.18.76 (attuale) | `openwork-enterprise-win-x64-0.18.76.exe` | `c1e9b6a9a3ce477928c686839f7d1eebeb48a11546159a0bf5a8a59d216cad02` | 334 MB |
| openwork-desktop | v0.18.76 (attuale) | `openwork-win-x64-0.18.76.exe` | `0035996ee89a70f1ab81db5b34a8bd5d2785c1cd615b0ee58ece283bf36991cb` | 334 MB |
| openwork-desktop | v0.18.75 (precedente) | `openwork-cloud-win-x64-0.18.75.exe` | `7cad5b83b5212b035056109ae58e3ba954d89b35f6993829f16966475f9a2062` | 321 MB |
| openwork-desktop | v0.18.75 (precedente) | `openwork-enterprise-win-x64-0.18.75.exe` | `39bd111e6fa19f53c69ad382a570846dae57d061f441d018a69503dd286e7d76` | 321 MB |
| openwork-desktop | v0.18.75 (precedente) | `openwork-win-x64-0.18.75.exe` | `297c38b9cd0c325a29ace0e0f3fc0ab610c4c88e134fb750db879f9c28d5d91b` | 321 MB |
| orca | v1.4.297 (attuale) | `orca-windows-setup.exe` | `b6b8459472aef6c32e4f28f42998cb9c22134f5fe044d52133ff5dcb7eb395f0` | 216 MB |
| orca | v1.4.296 (precedente) | `orca-windows-setup.exe` | `41258ca16a26ef832a4d00b09d791facb202bf424bc49d537aa994a868130fd9` | 216 MB |
| orca-slicer | v2.5.3 (attuale) | `OrcaSlicer_Windows_Installer_V2.5.3_x64.exe` | `ea19b629da6b115e71ad2c0fc100dfe8ae3839207dadb596834cd9daa945be8b` | 152 MB |
| orca-slicer | v2.5.2 (precedente) | `OrcaSlicer_Windows_Installer_V2.5.2_x64.exe` | `e4f9bcd30e23c35d51ff6895a2df54be2050350e8a03d4b2450b823aa940241e` | 152 MB |
| outline-vpn | v1.10.1 (attuale) | `Outline-Client.exe` | `non pubblicato` | 77.4 MB |
| outline-vpn | v1.10.0-2 (precedente) | `Outline-Client.exe` | `non pubblicato` | 77.4 MB |
| parabolic | 2026.5.0 (attuale) | `NickvisionParabolicSetup.exe` | `6e87c1e811ad9b6dcb72dfe7acb4f8487312f9064695f3da031d358c11055225` | 224 MB |
| parabolic | 2026.4.1 (precedente) | `NickvisionParabolicSetup.exe` | `7b81cd9ddcc347697ba5deb0bdb3ca7173b190a14a82b15d7b5029e5e2af6f15` | 228 MB |
| paseo | v0.20.2 (attuale) | `Paseo-Setup-0.20.2-x64.exe` | `3d18b9c3d56dda1d2f7c7cb119468d19bdd2356559563c04390294ef1e178c28` | 158 MB |
| paseo | v0.20.2 (attuale) | `Paseo-Setup-0.20.2.exe` | `46d9e53d794ebf1bb20e634416c51d412aad89ece3cc7222d851c95a7191fc05` | 309 MB |
| paseo | v0.20.1 (precedente) | `Paseo-Setup-0.20.1-x64.exe` | `d052c0c3007be35f327c8647cb8b54f0781168df126f8b500ca2be3c3cf8e5ed` | 158 MB |
| paseo | v0.20.1 (precedente) | `Paseo-Setup-0.20.1.exe` | `c115988171e417ff6e8859b14055b2a06b67a200b055807d645ee14b1705ee40` | 309 MB |
| pinta | 3.1.2 (attuale) | `Pinta-x86_64.exe` | `6c5c9252716a0a6860a25b3184a171045e8d4fca7b15ff3beb635bbe48bb16f6` | 57.9 MB |
| pinta | 3.1.1 (precedente) | `Pinta-x86_64.exe` | `8d742eba09e6755c46a17d58c08e3bbabe6f25e7fb1e27491374baa914559c18` | 57.3 MB |
| powertoys | v0.102.3290 (attuale) | `PowerToysSetup-0.102.3290.0-x64.exe` | `7ec1e8a10b32f663cb665eee0ecacebefad06e45ec332ad77846e67dd298ac28` | 290 MB |
| powertoys | v0.102.3290 (attuale) | `PowerToysUserSetup-0.102.3290.0-x64.exe` | `5b65a6711d21b3ad6b44d84fe7944e1b9cd605d95f4c1533049465d31431884f` | 290 MB |
| powertoys | v0.102.3101 (precedente) | `PowerToysSetup-0.102.3101.0-x64.exe` | `f1d24a49346167322eb64a2458bd82810519920d1da4c0aeb1788e54c345d142` | 309 MB |
| powertoys | v0.102.3101 (precedente) | `PowerToysUserSetup-0.102.3101.0-x64.exe` | `4b4c49a31e8b7e6a36647ccd3033acb0ad56c306595a9409e59865c3c27d1cf2` | 309 MB |
| qbittorrent | release-5.3.1 (attuale) | `qbittorrent_5.3.1_lt12_x64_setup.exe` | `d346156630550bb8eabd6a587302a7aca2811d1927c5b554293f3c48704b191e` | 41.7 MB |
| qbittorrent | release-5.3.1 (attuale) | `qbittorrent_5.3.1_x64_setup.exe` | `836d0f415fdf195cb861a3bc88ac603d2bf4480f78a334d512ad0e458e7c8db5` | 48.2 MB |
| qbittorrent | release-5.3.0 (precedente) | `qbittorrent_5.3.0_lt12_x64_setup.exe` | `10876b7113a6d6bd7f5cef401e4bc6d8893adbc0bcd693eb396c6fb9f93a8e58` | 41.4 MB |
| qbittorrent | release-5.3.0 (precedente) | `qbittorrent_5.3.0_x64_setup.exe` | `aff5b3bdc00d6e5773d6099ba30f9696dd3dfd1669ab0f64ce5c4e7168486436` | 47.7 MB |
| raspberry-pi-imager | v2.0.12 (attuale) | `imager-v2.0.12.exe` | `98bff90afe23339d0768915f6f68d35ac254740ec1eac2082ebeaa9ba41bc8e3` | 21.3 MB |
| raspberry-pi-imager | v2.0.11.1 (precedente) | `imager-v2.0.11.1.exe` | `94ffded522f3e2a38bdb9505440229e1411b80992a616ba16b2d7e73bd794130` | 21.5 MB |
| rawtherapee | 5.13 (attuale) | `RawTherapee_5.13_win64_x86_64_debug.zip` | `2d2889bdf2d173073a7afc9a0a743b268100d61bb731b28d2f13c5447209ec98` | 173 MB |
| rawtherapee | 5.13 (attuale) | `RawTherapee_5.13_win64_x86_64_release.zip` | `ba29d23f3f12097c925bdab6d80e831a84ed3a88a81ce94606e4dcc796fa87ee` | 116 MB |
| rawtherapee | 5.12 (precedente) | `RawTherapee_5.12_win64_debug.zip` | `non pubblicato` | 170 MB |
| rawtherapee | 5.12 (precedente) | `RawTherapee_5.12_win64_release.zip` | `non pubblicato` | 113 MB |
| restic-browser | v0.3.3 (attuale) | `Restic-Browser-v0.3.3-windows.zip` | `1a5315992e58cef937278482ed9363c95d72154c908ed53f0fc94b50635989ef` | 3.95 MB |
| restic-browser | v0.3.2 (precedente) | `Restic-Browser-v0.3.2-windows.zip` | `non pubblicato` | 2.5 MB |
| rizzo-pii | v2.2.0 (attuale) | `Rizzo-PII-2.2.0-Windows-Setup-offline.exe` | `abfbad209607538c285d3dabd9a16edd9296734c80803dc10e50f0ed9193a13f` | 1.21 GB |
| rizzo-pii | v2.2.0 (attuale) | `Rizzo-PII-2.2.0-Windows-Setup.exe` | `f8459401fcf2a32007e0b934b41b6897776fcd0ab627c3cc13b536f4bd4c0f8a` | 154 MB |
| rizzo-pii | v2.1.0 (precedente) | `Rizzo-PII-2.1.0-Windows-Setup-offline.exe` | `53f180b8d9d4ceb4f1198bff253273b6e7a6bc2651d566c7b8c72972373b9ebe` | 1.15 GB |
| rizzo-pii | v2.1.0 (precedente) | `Rizzo-PII-2.1.0-Windows-Setup.exe` | `7852463870d01b21d99374f15c1419d12d9dc584c658dcfbf92909d0e6b36ac9` | 93.1 MB |
| rnote | v0.14.2 (attuale) | `rnote-win-installer-0.14.2-x86_64.exe` | `fc91a686a7cd1f85040b0d7b06343386bbda0101bcf6bec15a22bc8c31fd26cd` | 72.4 MB |
| rnote | v0.14.1 (precedente) | `rnote-win-installer-0.14.1-x86_64.exe` | `72203721dc791e00f6dec402fbac937d7421dabb243b23b6d91219f595108349` | 73 MB |
| rssguard | 5.3.0 (attuale) | `rssguard-5.3.0-text-qt5-win7.exe` | `e1882d7fc2d253aa3320f19a17a0f5d9d666a6843a25a21a6c5eb34bf2b816b5` | 25.2 MB |
| rssguard | 5.3.0 (attuale) | `rssguard-5.3.0-text-qt6-win10.exe` | `f364d5db05dce6769d46c3f69ffa4069fc50751876999c6871435c1464850c38` | 114 MB |
| rssguard | 5.3.0 (attuale) | `rssguard-5.3.0-web-qt5-win7.exe` | `bc63db02593a6ea988e0454766c43fbcec7512264769ec4a4e876d0b29b72cad` | 70.6 MB |
| rssguard | 5.3.0 (attuale) | `rssguard-5.3.0-web-qt6-win10.exe` | `4a004b05b61dcc3353384ef80f042d9787654121d78fdb5262fd5519560230c2` | 195 MB |
| rssguard | 5.2.5 (precedente) | `rssguard-5.2.5-text-qt5-win7.exe` | `db38b0a03bc13c710fe516392bfb811485f93b3e743171df03716c9590f70d7c` | 41.3 MB |
| rssguard | 5.2.5 (precedente) | `rssguard-5.2.5-text-qt6-win10.exe` | `c5e205240492bbee7a1ed8bb36ce5b60b5b1e8b21426c4ef80aa072195c02920` | 133 MB |
| rssguard | 5.2.5 (precedente) | `rssguard-5.2.5-web-qt5-win7.exe` | `5f9dd0483fdd27f73e1075bfe415d2a54eb8843d6cbb7c3c90a9cbaa91de524e` | 86.9 MB |
| rssguard | 5.2.5 (precedente) | `rssguard-5.2.5-web-qt6-win10.exe` | `d5bac25b3520077c5266285139e20f59762c38c54be0a973bb6638a58084d7b3` | 213 MB |
| saber | v1.38.0 (attuale) | `SaberInstaller_v1.38.0.exe` | `d15000d040f585c967821deaea4701879923edae191bd0a9a8e6a18ed753492a` | 39.5 MB |
| saber | v1.37.2 (precedente) | `SaberInstaller_v1.37.2.exe` | `37cb3c8aa8f2d56f2be6ea6feae8d104eaf0cc5efd1c1c3f845ebd217372126c` | 39.5 MB |
| seamly | v2026.12.7.131 (attuale) | `Seamly2D-windows.zip` | `b81c72c026ef8386d66dfac9864ceb7973f5a4c54dd4f5323f614c0347fa10c5` | 77.6 MB |
| seamly | v2026.11.30.131 (precedente) | `Seamly2D-windows.zip` | `cb64bedc9ebdc9e31e32a9f9bc5c2417567ee71e23ccc20bfa2b30e9cc0d152d` | 77.6 MB |
| sharex | v22.5.0 (attuale) | `ShareX-22.5.0-setup-x64.exe` | `0ac699fde6d29c53ec135864509a7b802fa2e9004484f34165095e5a744d4c0f` | 160 MB |
| sharex | v22.4.0 (precedente) | `ShareX-22.4.0-setup-x64.exe` | `5fac6ee58600976586d706f164b0f8a992fff7679bf2724a1f678c4a63894a8e` | 139 MB |
| sigil | 2.8.6 (attuale) | `Sigil-2.8.6-Windows-x64-Setup.exe` | `95cf12e2611f5cbf38ba079281f7806f696c6e7c81ba5c52112508be2a482d6b` | 143 MB |
| sigil | 2.8.1 (precedente) | `Sigil-2.8.1-Windows-x64-Setup.exe` | `9370ffd21c2c650201019ab6b8b8bc2c28e142689cb62cfe77344d82e62a03d7` | 140 MB |
| simplewall | v.3.8.7 (attuale) | `simplewall-3.8.7-setup.exe` | `1864b3e2830c5ffadefb01a25d0aedba36a9acbdb8f257a722718b0b1d1aa144` | 1.14 MB |
| simplewall | v.3.8.6.1 (precedente) | `simplewall-3.8.6.1-setup.exe` | `non pubblicato` | 746 KB |
| sioyek | v2.0.0 (attuale) | `sioyek-release-windows-portable.zip` | `non pubblicato` | 73.6 MB |
| sioyek | v2.0.0 (attuale) | `sioyek-release-windows.zip` | `non pubblicato` | 73.6 MB |
| sioyek | v1.5.0 (precedente) | `sioyek-release-windows-portable.zip` | `non pubblicato` | 73.4 MB |
| sioyek | v1.5.0 (precedente) | `sioyek-release-windows.zip` | `non pubblicato` | 73.4 MB |
| softether-vpn-client | v4.44-9807-rtm (attuale) | `softether-vpnclient-v4.44-9807-rtm-2025.04.16-windows-x86_x64-intel.exe` | `non pubblicato` | 53.6 MB |
| softether-vpn-client | v4.44-9807-rtm (attuale) | `softether-vpnserver_vpnbridge-v4.44-9807-rtm-2025.04.16-windows-x86_x64-intel.exe` | `non pubblicato` | 56.2 MB |
| softether-vpn-client | v4.43-9799-beta (precedente) | `softether-vpnclient-v4.43-9799-beta-2023.08.31-windows-x86_x64-intel.exe` | `non pubblicato` | 53.6 MB |
| softether-vpn-client | v4.43-9799-beta (precedente) | `softether-vpnserver_vpnbridge-v4.43-9799-beta-2023.08.31-windows-x86_x64-intel.exe` | `non pubblicato` | 56.2 MB |
| solvespace | v3.3 (attuale) | `solvespace_single_core_x64.exe` | `0aed82fd842d651a22f7c1a26136bb4c89046961e750fae114fd224f0d5136fc` | 9.1 MB |
| solvespace | v3.3 (attuale) | `solvespace_x64.exe` | `b41fbc1d68ee289ae5ba6f064890ac9becca67bb42a1360aa2d6cda9d82befad` | 9.1 MB |
| solvespace | v3.2 (precedente) | `solvespace_single_core_x64.exe` | `f43095288cdf8aa6353b71ca2a0d1b1ed944627a7d50e789a6530babb1a288b8` | 9.02 MB |
| solvespace | v3.2 (precedente) | `solvespace_x64.exe` | `74b6fddce308c78f01cea6a0c6f4812a1b4a550a0a0a488c9fd0e1b2d0ef7584` | 9.02 MB |
| sonobus | 1.7.2 (attuale) | `sonobus-1.7.2-win.exe` | `non pubblicato` | 77.4 MB |
| sonobus | 1.7.1 (precedente) | `sonobus-1.7.1-win.exe` | `non pubblicato` | 74.9 MB |
| stellarium | v26.3 (attuale) | `Stellarium-26.3-qt5-x86_64.zip` | `cdaddc9c277713cb55e7362c4d9027a1c802a1c022301ef7a32c549a4c509fda` | 453 MB |
| stellarium | v26.2 (precedente) | `Stellarium-26.2-qt5-x86_64.zip` | `06a56a1f7bb53a13dc7e4a36d969b4c821641af8ddfd24634dbf9f3fb1a8766c` | 442 MB |
| super-productivity | v20.3.2 (attuale) | `Super-Productivity-Setup-x64.exe` | `e79cef55e563a16479b5c38b92e5e61d1a354b083ef5d4d8407567cdb63d0fc9` | 250 MB |
| super-productivity | v20.3.2 (attuale) | `Super-Productivity-Setup.exe` | `e79cef55e563a16479b5c38b92e5e61d1a354b083ef5d4d8407567cdb63d0fc9` | 250 MB |
| super-productivity | v20.2.0 (precedente) | `Super-Productivity-Setup-x64.exe` | `bc6e4dda0aa10be93ad7014f49beb5673a29a2b42ad25e2341ec6c08e6c2b123` | 250 MB |
| super-productivity | v20.2.0 (precedente) | `Super-Productivity-Setup.exe` | `bc6e4dda0aa10be93ad7014f49beb5673a29a2b42ad25e2341ec6c08e6c2b123` | 250 MB |
| surge-xt | 1.3.4 (attuale) | `surge-xt-win64-1.3.4-setup.exe` | `non pubblicato` | 175 MB |
| surge-xt | 1.3.3 (precedente) | `surge-xt-win64-1.3.3-setup.exe` | `non pubblicato` | 175 MB |
| synfig-studio | v1.5.5 (attuale) | `SynfigStudio-1.5.5-2026.03.15-win64-79bf7.zip` | `f8e62c860216ed733be092147779df2aa5afdeee34ad9da5736f99ed96550fe0` | 113 MB |
| synfig-studio | v1.5.4 (precedente) | `SynfigStudio-1.5.4-2026.01.18-win64-79417.zip` | `809532efbf3ea42e1add94155d6820fc5ea09b231faf9fc8f2b0e5945febcb31` | 113 MB |
| system-informer | v4.0.26241.138 (attuale) | `systeminformer-4.0.26241.138-release-setup.exe` | `ceb46bc42cd9993a3a8e9e7002d1f1715e3d2a077d5226d72612e2b8578e51eb` | 28.9 MB |
| system-informer | v3.2.25011.2103 (precedente) | `systeminformer-3.2.25011-release-setup.exe` | `non pubblicato` | 22.6 MB |
| taskexplorer | v2.1.1 (attuale) | `TaskExplorer-v2.1.1.exe` | `01c5fafaa6cbc677bf31090fdfc19aa6ed0720c8c4748098f34fd49315847b9c` | 17.8 MB |
| taskexplorer | v2.1.0 (precedente) | `TaskExplorer-v2.1.0.exe` | `da9f5ff2b2df616942399b27f5534754e976441bde616ac3cad2701a0130e5b6` | 17.8 MB |
| text-grab | v4.17.1 (attuale) | `Text-Grab-x64-Self-Contained.zip` | `7ea933cfad5ee5ccc95d02f2eb42fafd3cba16423af9d6d742289705a7812bf5` | 176 MB |
| text-grab | v4.16.0 (precedente) | `Text-Grab-x64-Self-Contained.zip` | `7472c0d8c496e6c898ffc3bd8f450b084dd4e83e261fb85176e0a4584c395802` | 146 MB |
| textgen | v4.9 (attuale) | `textgen-portable-4.9-windows-cpu.zip` | `736da6403d4d54f6ee4836b1789c6c2e35f7ceef840d341c921643f262f3dcdc` | 319 MB |
| textgen | v4.9 (attuale) | `textgen-portable-4.9-windows-cuda12.4.zip` | `67441597c868c5fcaeba0a8a948a3aac7e65e40f085b2d0ca0308dc6bb0ca2a7` | 936 MB |
| textgen | v4.9 (attuale) | `textgen-portable-4.9-windows-cuda13.1.zip` | `9f55bebf458776b2d8c10af457d60dfd1a772f8ed724bcfa3905137452a8847e` | 840 MB |
| textgen | v4.9 (attuale) | `textgen-portable-4.9-windows-rocm7.2.zip` | `12289a71f8fcb8b7f1fc7b5f81414cca936288c8017e46abf40a130c2d2f8460` | 617 MB |
| textgen | v4.9 (attuale) | `textgen-portable-4.9-windows-vulkan.zip` | `91c9ed2302e574be698021b4153e48a32a5cb9a6297db8d949bf8639585844af` | 336 MB |
| textgen | v4.9 (attuale) | `textgen-portable-ik-4.9-windows-cpu.zip` | `4abaa4054f5c6529ea2b767fc7e7b7e23b4a8bdc9ccea589779b9cda6fcd41cd` | 335 MB |
| textgen | v4.9 (attuale) | `textgen-portable-ik-4.9-windows-cuda12.4.zip` | `3f6464ebcf5cd4c9dbc720211459911c695157fddaabbfa5c3ca490747f7374a` | 1.24 GB |
| textgen | v4.9 (attuale) | `textgen-portable-ik-4.9-windows-cuda13.1.zip` | `63ea9393594c2d46a06225d22c0c7ba360e9b3278313b7c03e36fc4a5226583e` | 1.33 GB |
| textgen | v4.8 (precedente) | `textgen-portable-4.8-windows-cpu.zip` | `115bea226c20cc493c84cc53e56a2b9af2989fa7098fbf0563f45418adff490d` | 319 MB |
| textgen | v4.8 (precedente) | `textgen-portable-4.8-windows-cuda12.4.zip` | `753049bff2dc30a7515c9eec6a50ee81ddc550599646b5d3cf263c039c372deb` | 891 MB |
| textgen | v4.8 (precedente) | `textgen-portable-4.8-windows-cuda13.1.zip` | `20185ef73266f0e0215626df24f46b2be0971518e832b1648348fc334668e855` | 817 MB |
| textgen | v4.8 (precedente) | `textgen-portable-4.8-windows-rocm7.2.zip` | `564c2d17b014253c530f7f04475373125969fdb3b62894aabcee8cf920cd6f72` | 604 MB |
| textgen | v4.8 (precedente) | `textgen-portable-4.8-windows-vulkan.zip` | `16013c3d336db474dba4d3bb95873071b0947d04a1da48a43b8b30d66eedc3b0` | 336 MB |
| textgen | v4.8 (precedente) | `textgen-portable-ik-4.8-windows-cpu.zip` | `44400cd94e857966d07fce83c86df0cd895a474d1cc2c270c8f1e1f23fb8e325` | 334 MB |
| textgen | v4.8 (precedente) | `textgen-portable-ik-4.8-windows-cuda12.4.zip` | `82bd89860931ac4cfa3a5c597f76c171fc38cb9ed464b48992c581161a406072` | 1.23 GB |
| textgen | v4.8 (precedente) | `textgen-portable-ik-4.8-windows-cuda13.1.zip` | `639e3b9a3a893a0d053cc24334949573240ac9d733205fa2e82fb875d355bb4d` | 1.33 GB |
| umi-ocr | v2.1.5 (attuale) | `Umi-OCR_Paddle_v2.1.5.7z.exe` | `non pubblicato` | 128 MB |
| umi-ocr | v2.1.5 (attuale) | `Umi-OCR_Rapid_v2.1.5.7z.exe` | `non pubblicato` | 98.6 MB |
| umi-ocr | v2.1.4 (precedente) | `Umi-OCR_Paddle_v2.1.4.7z.exe` | `non pubblicato` | 127 MB |
| umi-ocr | v2.1.4 (precedente) | `Umi-OCR_Rapid_v2.1.4.7z.exe` | `non pubblicato` | 97 MB |
| upscayl | v2.15.0 (attuale) | `upscayl-2.15.0-win.zip` | `non pubblicato` | 290 MB |
| upscayl | v2.11.5 (precedente) | `upscayl-2.11.5-win.zip` | `non pubblicato` | 254 MB |
| vibe-transcribe | v3.4.0 (attuale) | `vibe_3.4.0_x64-setup.exe` | `f8930c332a27b7d5fcb159b0795462861915f931b68b99f5dc218550fd2bfd27` | 42.9 MB |
| vibe-transcribe | v3.3.8 (precedente) | `vibe_3.3.8_x64-setup.exe` | `0dc1d82390fa2dc51d5a25cbcebc96ba7818f5711e3dc4ec0e727f0d91bcabdd` | 42.8 MB |
| wxmaxima | Version-26.12.0 (attuale) | `wxMaxima-26.12.0-win64.zip` | `c6ff027f5367e82f3a8058d633f2eb5331dc4f5646e94a3702a47b5174cf31b0` | 19.2 MB |
| wxmaxima | Version-26.10.0 (precedente) | `wxMaxima-26.10.0-win64.zip` | `45eb6d3305a69401bb572043ffe4618056accc10d75bae65e42a589dc4b61cb3` | 13.2 MB |
| xournal | v1.3.8 (attuale) | `xournalpp-1.3.8-windows-setup-AMD64.exe` | `0524a354a2c2c680e9c4b3817a3fc9284b1e60760bac1a74c562701a4e355637` | 92.4 MB |
| xournal | v1.3.7 (precedente) | `xournalpp-1.3.7-windows-setup-AMD64.exe` | `603dd64187ff6f0029c4acc3eea175a67aa9cc202ca0e749ad12fa70e5b3262a` | 92.5 MB |
| zed | v1.31.0 (attuale) | `zed-remote-server-windows-x86_64.zip` | `e6e6aa1117a6537b395d99a5ea18412314b8391b92d831913a73ba4c94c03660` | 35.2 MB |
| zed | v1.30.2 (precedente) | `zed-remote-server-windows-x86_64.zip` | `52084183aa38d4ea0f0ec3fb60acb994fee9a6e4e7706fd7c96f1a1596fc3efd` | 33.4 MB |
| zen | 1.25.1b (attuale) | `zen.installer.exe` | `ac226b7cf93a8bd4fe428b478a30ef3bdf0885c441fe70f46a3641d3e490476a` | 114 MB |
| zen | 1.25b (precedente) | `zen.installer.exe` | `0807cb6f59860b8f827d49848b406e5b874116fa95985848bef8a4e8ad948732` | 114 MB |
| zettlr | v4.11.0 (attuale) | `Zettlr-4.11.0-x64.exe` | `c2a1cdac2d8b80e188470ff7fbd9f51626cab3fa602d3b297b20110a561fb984` | 158 MB |
| zettlr | v4.10.0 (precedente) | `Zettlr-4.10.0-x64.exe` | `80fe5a7ce88ce6b47bd71a669ac7a3cb63b2c0a868daddcfcd29e052056eb423` | 158 MB |
| bespoke-synth | v1.3.0 (attuale) | `BespokeSynth-Windows-1_3_0.msi` | `non pubblicato` | 67.7 MB |
| bespoke-synth | v1.2.1 (precedente) | `Bespoke-Windows-1_2_1.msi` | `non pubblicato` | 71.3 MB |
| qview | 7.1 (attuale) | `qView-7.1-win64.zip` | `dce9dc09be15c003d5bf4a73971b7e66790c66692db163813b9f266341bcaa25` | 36.2 MB |
| qview | 7.0 (precedente) | `qView-7.0-win64.zip` | `1a2897a54a9798ecdc8b1497d4862e3c09734ec2f2f44a333abee626371867ce` | 36.2 MB |
| sniffnet | v1.6.0 (attuale) | `Sniffnet_Windows_x64.msi` | `37da7e813f75a9881a3a7133d60b7e634ac0c97edf7df66e9fc94022ad4f2f00` | 17.4 MB |
| sniffnet | v1.5.1 (precedente) | `Sniffnet_Windows_x64.msi` | `3f4dacf273b0e5270d4055a6561c5b0e1e0747ef6530f984cc42389ebc401700` | 20.3 MB |
| sunshine | v2026.914.233613 (attuale) | `Sunshine-Windows-AMD64-installer.msi` | `1d7fed8beecd5889dc7ff14cf9f42d6d38f37c3066c13c6c2a5f4e91847e0ccf` | 32.1 MB |
| sunshine | v2026.906.222525 (precedente) | `Sunshine-Windows-AMD64-installer.msi` | `59ed473a5bd77c6886f74674d9424336e829bae40494c76f9d69b3d5bd2bc89d` | 32 MB |
| trilium | v0.108.0 (attuale) | `TriliumNotes-v0.108.0-windows-x64.zip` | `81bd42b3413f6a5c54fd1a39aa12af72e73d6ca08cdd8826c43ac5cc6a3b87ea` | 218 MB |
| trilium | v0.107.0 (precedente) | `TriliumNotes-v0.107.0-windows-x64.zip` | `f79d9e063a68c783206132e7845d9b2801c9e1da7c9fba78ea9cdcf57477613c` | 215 MB |
| ultimaker-cura | 5.14.0 (attuale) | `UltiMaker-Cura-5.14.0-win64-X64.msi` | `5e80c3590b1c706afce3fe8bcaf6d8b4fbfacd5bacfe5011a6ad994157866de8` | 185 MB |
| ultimaker-cura | 5.13.0 (precedente) | `UltiMaker-Cura-5.13.0-win64-X64.msi` | `d049b1e9bd80adb2defbb76fcd8e5bfc395e297bd0141b4f2894e37d09d1c33c` | 171 MB |
| adguard-home | v1.0.2 (attuale) | `AdGuardHome_windows_386.zip` | `6c2525c05c40a588d97144ab82e520b214efc0eb8cc96ea418e36ba0b5586bd4` | 11.3 MB |
| adguard-home | v1.0.2 (attuale) | `AdGuardHome_windows_amd64.zip` | `3ebb7126f159271870586c591a5506225f9e3aeea933b3b9a21f0a00cf13c04a` | 11.5 MB |
| adguard-home | v1.0.1 (precedente) | `AdGuardHome_windows_386.zip` | `954c2e8e4b417f4cc4ad4ea91bcc45f1444b4382a8b25d4bd7ac3faa1998e843` | 11.3 MB |
| adguard-home | v1.0.1 (precedente) | `AdGuardHome_windows_amd64.zip` | `2a83212fb5216a4f8f3bd9a635bf73f8a7b78608fee5fa00194a2c28a7ba6221` | 11.5 MB |
| backrest | v1.14.1 (attuale) | `BackrestSetup-x86_64.exe` | `c8e6669546bda08b06f6a6ee6803544975b33413bc0b268beb9e6263c778cc50` | 17.6 MB |
| backrest | v1.14.0 (precedente) | `BackrestSetup-x86_64.exe` | `055519f6da5def3a7d849e0bc10673a14116f807b3d5c2fb16e61a7b7f5f4d39` | 17.6 MB |
| beszel | v0.21.2 (attuale) | `beszel-agent_windows_amd64.zip` | `34fd3ee015009fb511eb32c155082b03f76c50da71ca9a7daed161925894e0e0` | 6.05 MB |
| beszel | v0.21.2 (attuale) | `beszel_windows_amd64.zip` | `13ab66d24179dd1096140e5528923ee473a59897c90f59342aae55fa8c2e6b79` | 12.9 MB |
| beszel | v0.21.1 (precedente) | `beszel-agent_windows_amd64.zip` | `21bf63f3777244bb2532aa69d673c0c423dc2bb43402fc7ec93f2036abb99698` | 6.02 MB |
| beszel | v0.21.1 (precedente) | `beszel_windows_amd64.zip` | `ea8ae9bf52a2161be7fefd29d25d108980ae9db97d5fb7a439a1bcffcdafdd10` | 12.8 MB |
| casdoor | v4.34.0 (attuale) | `casdoor_Windows_x86_64.zip` | `51d47f99bd61f6ce79f8f60af9940330eb119844eaaf2c33116a0df10860f126` | 42.1 MB |
| casdoor | v4.33.0 (precedente) | `casdoor_Windows_x86_64.zip` | `cf2e159dadd72552447252a9cffd6e487c3804bbba70d6e631b0e02c3750ef11` | 42.1 MB |
| certimate | v0.4.39 (attuale) | `certimate_v0.4.39_windows_386.zip` | `79862f4ca246acdf6717b1965faa164c2c1fe4e93207ccd48ff370eb91928daf` | 33.3 MB |
| certimate | v0.4.39 (attuale) | `certimate_v0.4.39_windows_amd64.zip` | `b2503841996d5247da5289ac565e9b4369c29c31bd242b6b152f320b06193381` | 35.2 MB |
| certimate | v0.4.38 (precedente) | `certimate_v0.4.38_windows_386.zip` | `985d25b3dda1496a3fcfacf10a9847435c126ed188f1ba14ea51f1e03502979e` | 33.3 MB |
| certimate | v0.4.38 (precedente) | `certimate_v0.4.38_windows_amd64.zip` | `b554e701e20fdcca76e050ffae42f38a66cb21599af3253155eeb1031c68bdb4` | 35.2 MB |
| ezbookkeeping | v2.2.0 (attuale) | `ezbookkeeping-v2.2.0-windows-x64.zip` | `09854f774061a9bce815ef2c9eac70301f1b2cbec747e088d2ec8d3d2c26754e` | 22.8 MB |
| ezbookkeeping | v2.1.1 (precedente) | `ezbookkeeping-v2.1.1-windows-x64.zip` | `a5a65b9967c1d105c241c63e43afe987c8d3c5ca2cce341b34711496e4f7e8ca` | 22.4 MB |
| fleetdm | fleet-v4.96.0 (attuale) | `fleetctl_v4.96.0_windows_amd64.msi` | `a2dda395cc75bfd2bbe3ad2de595a9178eef436285ca8c412184b3144842dc06` | 15.6 MB |
| fleetdm | fleet-v4.95.0 (precedente) | `fleetctl_v4.95.0_windows_amd64.msi` | `bbdfff4e48cdc042bf8df70147f0572bb8eb3adb93a83ecf9744faa02682175b` | 15.6 MB |
| memos | 26.11.3 (attuale) | `memos_26.11.3_windows_amd64.zip` | `e888cedcaa5460f02f9c5c829ca39a7fdac38459a487360f0c0293bdd64150b1` | 25.3 MB |
| memos | 26.11.2 (precedente) | `memos_26.11.2_windows_amd64.zip` | `b7c8267e637db74c75f7caa00f60083c53d1f660a8c088e6f09eac1aa62eeb4f` | 20.8 MB |
| navidrome | v0.65.0 (attuale) | `navidrome_0.65.0_windows_386_installer.msi` | `5f2e9114ca44f7fccb542454f7eea7d50bab55ec1ec5c9787745f171685a208c` | 98.2 MB |
| navidrome | v0.65.0 (attuale) | `navidrome_0.65.0_windows_amd64_installer.msi` | `06936edfd69ab0cf9f2d806678d1dffcdebc111fa75ba8716003f889bc8aa31a` | 127 MB |
| navidrome | v0.64.2 (precedente) | `navidrome_0.64.2_windows_386_installer.msi` | `0cadc96c7a510aeda9bbf01988d0d3783bae2a735edcb8bdb3ce5c4903dbd34b` | 96.4 MB |
| navidrome | v0.64.2 (precedente) | `navidrome_0.64.2_windows_amd64_installer.msi` | `e5eb032ef37ffe62100bd5e374e3d044321e05d36bab65d9785b3598d6a04bd4` | 126 MB |
| netbird | v0.85.0 (attuale) | `netbird_installer_0.85.0_windows_amd64.msi` | `c42e765c1f7531a0087a64be2238fd63274b8781dc6dc42166f2b1f3060bd1b3` | 23.1 MB |
| netbird | v0.84.1 (precedente) | `netbird_installer_0.84.1_windows_amd64.msi` | `907ffe976c2be350b814de1df9f5aea5039d97aeaed1ce3a7c6e2786c2cce7e8` | 23.1 MB |
| pocket-id | v2.19.3 (attuale) | `pocket-id_windows_amd64.exe` | `714e2d66cd483b2c643784b3a3c2dfee2d26bfdb8fd8bbc75b1d61d4e29a43e1` | 77.5 MB |
| pocket-id | v2.19.2 (precedente) | `pocket-id_windows_amd64.exe` | `b3dc5e064ddcd308a9e21365c7e67f0de124f90e3603d829353136fa148a4a58` | 77.5 MB |
| ragflow | v1.1.0 (attuale) | `ragflow-cli-v1.1.0-windows-amd64.exe` | `ce525e15b53c2e24b1711cd0e5672439b457efd45aa4ab3551bbbd5cf034a0fe` | 33.2 MB |
| ragflow | v1.0.0 (precedente) | `ragflow-cli-v1.0.0-windows-amd64.exe` | `7d0a91c7d6f244d66baa1e3571898eb99b671d1d1992152dec5a945a7f0f3c7c` | 40.2 MB |
| sftpgo | v2.7.6 (attuale) | `sftpgo_v2.7.6_windows_portable.zip` | `af3994bb690962c7575858aee368a4c1d6fd4748b35770bb0773eb06408d504d` | 57.5 MB |
| sftpgo | v2.7.5 (precedente) | `sftpgo_v2.7.5_windows_portable.zip` | `75d803598d2c714e3262847ee87a1ea48e4dcddbbd5690b0ef88adea84478838` | 52.1 MB |
| silverbullet | 3.0.1 (attuale) | `sb-freebsd-x86_64.zip` | `a49acb8285a879047e6607e680a977ff539c9a630b18738f3b236207cd372a09` | 3.65 MB |
| silverbullet | 3.0.1 (attuale) | `sb-windows-x86_64.zip` | `1423d3becfa00600fd5cbd703b8262abb7588b2a22b297094c5c8c6a5934226b` | 6.28 MB |
| silverbullet | 3.0.1 (attuale) | `silverbullet-server-freebsd-x86_64.zip` | `6b463e80a0dd7bb0e20ef498ff0b93e3dcece941d644ce52d670b1f24e3b3bd3` | 19 MB |
| silverbullet | 3.0.1 (attuale) | `silverbullet-server-windows-x86_64.zip` | `d34ffbfcc9e11e53ca559491b3fa44de8604420911c5342f0804a0aa051ff458` | 26.7 MB |
| silverbullet | 3.0.0 (precedente) | `sb-freebsd-x86_64.zip` | `afdd6c89639f9194ff959611a498e2ebbbe8963ff12388bb23896b2220092b77` | 3.65 MB |
| silverbullet | 3.0.0 (precedente) | `sb-windows-x86_64.zip` | `3b703eb61759ccfe76072ca22d468b9ea93abd6c299d8827389fc7c3dd690de4` | 6.28 MB |
| silverbullet | 3.0.0 (precedente) | `silverbullet-server-freebsd-x86_64.zip` | `9c854757ad68e2ab4a99280cf6c678830e72d3ac3a97894db4e11d978478dd77` | 18.9 MB |
| silverbullet | 3.0.0 (precedente) | `silverbullet-server-windows-x86_64.zip` | `5935d257de6786b0b710d294eaaa4c6fd7a643a41d00a3067ef261192ab125a6` | 26.7 MB |
| v2raya | v2.5.17 (attuale) | `installer_windows_inno_x64_2.5.17.exe` | `e3b9537a730f1e9324691b53886cc0bdcac6f77d41652760e02911f31773f0ca` | 25.4 MB |
| v2raya | v2.5.16 (precedente) | `installer_windows_inno_x64_2.5.16.exe` | `18b8def8d3de6a06b915936d67f43a8ab308a85c66281c8cc40d79f6b314de39` | 25.2 MB |
| velociraptor | v0.77.4 (attuale) | `velociraptor-v0.77.4-windows-amd64.msi` | `c8d5705157a752c9b9ed8bf08769a30030e30766b998cedb7436a2be2b5bf76f` | 27.8 MB |
| velociraptor | v0.77.3 (precedente) | `velociraptor-v0.77.3-windows-amd64.msi` | `097dbfa7b0c15d90c051b4f58852cfbe427130d5a8387210833ccaaf86652ddc` | 27.3 MB |
| vibe-kanban | v0.1.48.1796459290 (attuale) | `windows-x64-vibe-kanban-mcp.zip` | `6aa66d697be8408413986830f747efc13466d7e024870acfb32886fb303ba3a1` | 6.24 MB |
| vibe-kanban | v0.1.48.1796459290 (attuale) | `windows-x64-vibe-kanban-review.zip` | `2b9449dee95681ae5ee18210989fe6d530f2d8e3e87af15dfd8cbcaba86798f1` | 3.52 MB |
| vibe-kanban | v0.1.48.1796459290 (attuale) | `windows-x64-vibe-kanban.zip` | `c6354a20e4f09b9b1d39fdf5028092d226bad18f67fbb281954ed7c6e7fcc974` | 48.5 MB |
| vibe-kanban | v0.1.47.1795936102 (precedente) | `windows-x64-vibe-kanban-mcp.zip` | `9a078b5cf2be0c0e8fcac7e31673076cacb8d75e1d993205f94386b260fc033d` | 6.24 MB |
| vibe-kanban | v0.1.47.1795936102 (precedente) | `windows-x64-vibe-kanban-review.zip` | `0dd8c20eb185725289076ae7d6ef080fbe5638fb54ce68d6d61ecf0b53fc1b56` | 3.52 MB |
| vibe-kanban | v0.1.47.1795936102 (precedente) | `windows-x64-vibe-kanban.zip` | `5bfcc94be3fe3a2a5fdb89f3deb43e67d5cfd6595a01083990c5b78614689add` | 48.5 MB |
| vikunja | v2.8.0 (attuale) | `Vikunja.Desktop-v2.8.0.msi` | `799544a17624f130eb8892405ad4dbd7c49fe60a01826367a867e3798c968ca6` | 123 MB |
| vikunja | v2.7.1 (precedente) | `Vikunja.Desktop-v2.7.1.msi` | `d437ed661c1cc3ababe9f1714e6d211c67e63a1323864dc7eb18322b4d90be09` | 116 MB |
| webodm | v4.1.1 (attuale) | `WebODM_Setup.exe` | `0767d49cfd5456cb9bb8ee6f2bfe17fc9d9cae2ce3c7ecacf5a2eadd420b549c` | 460 MB |
| webodm | v4.1.0 (precedente) | `WebODM_Setup.exe` | `160ea3eb2368fa6673d342543d38b4ec6b93db555ceb3f083044cb197190e70a` | 459 MB |
| wekan | v13.49 (attuale) | `wekan-13.49-amd64.zip` | `3bff7a261628f675031dae3b3b01e083381eb6ae8f51b4a3f3bed572d2eab9b7` | 239 MB |
| wekan | v13.49 (attuale) | `wekan-13.49-freebsd-x64.zip` | `1bb69b01d9b24125e2d43feb28a9fea0c9d9b8d2e9dd3b2f1d0d4e578b8e6c89` | 241 MB |
| wekan | v13.49 (attuale) | `wekan-13.49-netbsd-x64.zip` | `97238d9098279f54bdaec5290536f36c1873adebffca362b4187b0eb0ecb198d` | 243 MB |
| wekan | v13.49 (attuale) | `wekan-13.49-openbsd-x64.zip` | `3f2bee37808ebaa27d7036dd93e00560c599c88be4a663b489c4004bad8b21d4` | 245 MB |
| wekan | v13.49 (attuale) | `wekan-13.49-win64.zip` | `3d7ca695b42a45af1ee51f8724391d5d2e1710916fb993b3058db025e2d15b1d` | 231 MB |
| wekan | v13.48 (precedente) | `wekan-13.48-amd64.zip` | `39f40051aed6cc16909a7dae4921e69c6795c7ad6c8c5961a14de0c204454c0d` | 239 MB |
| wekan | v13.48 (precedente) | `wekan-13.48-freebsd-x64.zip` | `6d5147c4b8e85098caac8d45b4ae37f422ee1ce30be71c6667712517a086e6e8` | 241 MB |
| wekan | v13.48 (precedente) | `wekan-13.48-netbsd-x64.zip` | `af2e4e1339d1f4c9e378c756a570e9c66b4d5fd11cc7b08105d372c55c2b53ab` | 243 MB |
| wekan | v13.48 (precedente) | `wekan-13.48-openbsd-x64.zip` | `1f5b6a40a8e4e62d9235cc6e83360f819768a00329f9b100ed70887528e2b0b0` | 245 MB |
| wekan | v13.48 (precedente) | `wekan-13.48-win64.zip` | `473be483254e208b13050b2e3b987244039a01245a9428207c10e69b05048e16` | 231 MB |
| wgdashboard | v4.3.3 (attuale) | `WGDashboard.Desktop.Setup.4.3.3.exe` | `bdc13725e4c7a4060e924acea036fb4c5b8ca2de6bff4ad31b0073a08391ae8d` | 160 MB |
| wgdashboard | v4.3.2 (precedente) | `WGDashboard.Desktop.Setup.4.3.2.exe` | `45da3f6b4f2f3ad284129b616fcaccb8dec2b4845eed5f558a3d3add72ed86cb` | 160 MB |
| zoraxy | v3.3.5 (attuale) | `zoraxy_windows_amd64.exe` | `38eb6ec4c4bfa046de07e19874dbd39503b72431048aab9b83974b3ec123f34d` | 98.5 MB |
| zoraxy | v3.3.5-rc5 (precedente) | `zoraxy_windows_amd64.exe` | `d444d3c73e086aa1a2cf8d23fda08c227bbc7ce66b5af7833157a90ac1584ba3` | 98.5 MB |
