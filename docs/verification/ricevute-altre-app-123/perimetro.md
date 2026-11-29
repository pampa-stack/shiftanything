# Chi accetta ancora una versione mai provata (#123)

Misurato il 29 novembre 2026 (rifatto dopo l’unione con il ramo base d3785a14: stessi numeri) con la sonda [sonda/probe123.rs](sonda/probe123.rs). Per ogni app del catalogo verificata sul sistema (`apps/shiftanything-tauri-proof/verified-platforms.json`) la sonda prende l'ultima release stabile vera (`gh api repos/<repo>/releases/latest`), poi la stessa release con l'ultimo numero del tag aumentato di uno (nel tag, nei nomi dei file e negli URL; digest e dimensioni invariati): una versione che nessuno ha mai provato. Se `pick_asset` sceglie un pacchetto anche per quella, l'app accetta una versione senza ciclo. Una riga per app e sistema: [sonda-perimetro.tsv](sonda-perimetro.tsv) (misurata sul ramo con le ricevute Linux: le 18 app nuove vi compaiono col solo `.deb`, vedi sotto).

**Numeri.** Una prima misura (patch +1 sul numero a tre cifre) contava 39 su Linux e 63 su macOS; era sbagliata per le versioni a due numeri (`5.13`, `0.15`, `3.3`): la release «nuova» era uguale alla vera e risultava accettata. Corretta, per le app elencate nelle verificate:

| Sistema | Accettano una versione mai provata | Entrano con questa PR | Restano fuori |
|---|---|---|---|
| Linux x64, AppImage | 38 (18 + 20) | 18 con ricevuta e ciclo (solo per l'AppImage: i loro `.deb`, `.rpm`, Flatpak e tarball restano sulla regola generica) | 20 (+ MaterialCraft, vedi sotto) |
| macOS arm64 | 51 (15 + 36) | 0 | 51: i cicli si fanno sull'Air |

Non misurabili (l'ultima release vera non ha un pacchetto per il sistema, quindi non c'è nulla da aumentare): su Linux 14 app (tra cui Ghost Downloader, che ha un cancello senza ricevute, `ghost_downloader_linux_asset`: accetta ogni versione con nome, URL e digest giusti; resta fuori come le altre del gruppo).

## Linux: le 18 che entrano

Le app che pubblicano `<app>-<versione>-linux-x86_64.AppImage` e lo accettano solo per la regola generica `<app>-<versione>-<sistema>-<arch>` con il digest dell'editore: AniCraft, CadCraft, Craft Anything, DeckCraft, DesignCraft, EffectCraft, FigCraft, FilmCraft, GridCraft, LightCraft, MailCraft, PDFCraft, PhotoCraft, SolidCraft, SoundCraft, TextureCraft, VectorCraft, WordCraft. Per ognuna le ricevute delle due ultime release stabili e il ciclo dalla penultima all'ultima: [linux/](linux/).

**MaterialCraft** (ciclo 0.4.0 → 0.4.1 passato, [linux/materialcraft](linux/materialcraft)) non è nell'elenco delle verificate su Linux e non ha le ricevute: è l'app d'esempio senza ricevute dei test del motore e dell'interfaccia (come `windows_materialcraft` per Windows); sta in `EXEMPT` con questo motivo e le sue ricevute entrano quando quei test usano un'altra app d'esempio.

**Il formato.** La ricevuta è per l'AppImage, che è il pacchetto del ciclo. Le stesse app pubblicano `.deb`, `.rpm`, Arch, Flatpak e tarball, e su una Debian con `pkexec` il launcher sceglie prima il `.deb`: quei formati **restano sulla regola generica** (la sonda li vede ancora, `bumped=Deb:…`) finché un ciclo col gestore di pacchetti non li registra. Non sono coperti da questo lavoro.

## Linux: le 20 che restano fuori, col cancello che hanno e la ricevuta che manca

Ognuna ha un cancello suo in `pick_asset`, diverso dalla regola generica; nessuna ha una ricevuta per versione. Manca a tutte la stessa cosa: un ciclo sull'ultima versione e la ricevuta del suo AppImage. Per non fare un passo indietro a chi oggi riceve l'ultima, le ricevute si possono dare solo dopo quel ciclo; sono 20 cicli di app di terzi, alcune da centinaia di MB, con un guest a 2 CPU: più del perimetro di questa PR. La guardia di catalogo vede soltanto la regola generica, quindi per queste 20 l'elenco sta qui e non in `EXEMPT`.

| App | Cancello oggi (`crates/core/src/platform.rs`, `release.rs`) |
|---|---|
| Audacity, draw.io, Nextcloud Desktop, Cryptomator, Joplin, NotepadNext, RapidRAW, RustDesk, ActivityWatch | primo blocco AppImage di `pick_asset`: nome costruito dalla versione, tag con prefisso fisso, URL del repository, dimensione > 0, digest di 64 cifre |
| Pencil2D, OpenShot, MuseScore, OrcaSlicer, LosslessCut, Zettlr, OnlyOffice | secondo blocco AppImage: tag `v<versione>`, nome esatto per app, URL, dimensione > 0, digest |
| Termix, Orca | `qualified_linux_appimage_asset`: nome fisso, tag `v<versione>`, URL, digest |
| Handy | `handy_linux_asset`: nome, tag, digest |
| LocalSend | `parse_asset_name` con il suo nome a trattino (`linux-x86-64`) e il digest dell'editore |

## macOS: nessun cambio di codice, 51 da fare sull'Air

Mettere le app in `mac_receipt_repo` senza ricevute bloccherebbe l'installazione su Mac di ognuna finché l'Air non ha fatto i cicli; un'app entra in `mac_receipt_repo` nel cambio che porta il suo log Mac e le sue ricevute, come GridCraft in #104. I cicli Mac si fanno sull'Air a solo testo e **non sono stati fatti da questo lavoro**.

- **15 sulla regola generica, partenza pronta**: AniCraft, CadCraft, DeckCraft, DesignCraft, EffectCraft, FigCraft, FilmCraft, LightCraft, PDFCraft, PhotoCraft, SoundCraft, TextureCraft, VectorCraft, WordCraft e SolidCraft. Per ognuna il DMG di partenza e di arrivo con nome, dimensione e digest di GitHub: [mac-da-fare-sull-air.tsv](mac-da-fare-sull-air.tsv). Strumento: quello di [mac-testo-105-104](../mac-testo-105-104/) (`shift105-cycle.rs`, `run.sh`). Dopo il ciclo, in un solo cambio: le righe del DMG in `reviewed_assets`, l'app in `mac_receipt_repo`, il log. PhotoCraft ha già due DMG in `reviewed_assets`, ma il suo cancello Mac è quello generico. MaterialCraft ha un DMG `materialcraft-<versione>-macos-universal.dmg` e non è nelle verificate su Mac: non ha cicli e non è in questo elenco.
- **Già coperte da ricevute Mac**: GridCraft (#104) e Craft Anything (`qualified_mac_dmg_recipe`).
- **36 di terzi, ciascuna col suo cancello di nome e digest**: Handy, LocalSend, OBS, Kopia, Transmission, IINA, HandBrake, Meetily, Rizzo PII, Audacity, KeePassXC, Joplin, Shotcut, Pinta, Zed, draw.io, Stats, Whispering, Cryptomator, ActivityWatch, Godot, Termix, Neovide, KeyCastr, MusicBrainz Picard, Lapce, Vorta, Vibe, OpenScreen, SolveSpace, Actual, AppFlowy, Blockbench, DOSBox Staging, Super Productivity e Magpie. Il ciclo sull'Air è un lavoro per app e per versione. Magpie dichiara un'altra garanzia (firma Apple dell'autore, #59), non una ricevuta.

## Come rifare la misura

`sonda/probe123.rs` va copiato in `crates/core/examples/`. `cargo run -p artcraft-launcher-core --example probe123 -- list` stampa id e repository; per ogni riga `gh api repos/<repo>/releases/latest > latest/<id>.json`; poi `-- run latest`. Limiti: misura le app dell'elenco delle verificate, non vede un'app che non vi sta (MaterialCraft l'ha trovata la revisione) e non misura i 14 casi senza pacchetto nell'ultima release.
