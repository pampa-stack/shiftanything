# Issue #123: ricevuta per versione per le altre app

Prove del 29 novembre 2026. Solo Linux x64: i cicli Mac non sono stati fatti da questo lavoro, si fanno sull'Air a solo testo (vedi [perimetro.md](perimetro.md)). Nessuna immagine fatta sui Mac è nel repository: le catture qui sotto sono dell'unico schermo di un guest Linux, la sola finestra dell'app (il resto è nero).

## Cosa cambia

La regola di `docs/install-sources.md` (#104) — una versione si installa su un sistema solo con una ricevuta del suo pacchetto, aggiunta nel cambio che porta il log del suo ciclo — vale ora anche per **l'AppImage su Linux x64** di 18 app: AniCraft, CadCraft, Craft Anything, DeckCraft, DesignCraft, EffectCraft, FigCraft, FilmCraft, GridCraft, LightCraft, MailCraft, PDFCraft, PhotoCraft, SolidCraft, SoundCraft, TextureCraft, VectorCraft, WordCraft. **MaterialCraft ha il ciclo (19° log) ma non le ricevute**: è l'app d'esempio senza ricevute che i test del motore e dell'interfaccia usano per le release mai provate (come `windows_materialcraft` per Windows) e non è nell'elenco delle verificate su Linux; le sue ricevute entrano con test che usino un'altra app d'esempio. Sta in `EXEMPT` con questo motivo. Le ricevute (nome, dimensione, SHA-256 di due release stabili per app: quella da cui parte il ciclo e quella a cui arriva) sono in `crates/core/src/linux_receipts.rs`; `pick_asset` ammette un AppImage di queste app solo se coincide con una ricevuta (`reviewed_linux_receipt_asset`). Un AppImage di una release nuova senza ricevuta non si installa; il controllo degli aggiornamenti offre la più recente che ce l'ha e dice quale versione più nuova non ha ancora il pacchetto (#105).

Non cambia: `.deb`, `.rpm`, Arch, Flatpak e tarball delle stesse release (restano sulla regola generica: il ciclo qui è dell'AppImage), Linux arm64, macOS, Windows.

## Cicli

Guest Ubuntu 24.04.5 x64 (KVM, 2 vCPU, 4 GiB, immagine con firma GPG controllata, `/var/tmp/shift-ax-123-guest.*` sull'AX42), Xvfb 1440×960 con xfwm4, rendering software, profilo usa e getta per app. Strumento: [linux/shift123-appimage.rs](linux/shift123-appimage.rs) e [linux/run-appimage.sh](linux/run-appimage.sh), copiati da quelli di #89 ([nuovo-ciclo-89/linux](../nuovo-ciclo-89/linux)) con una sola differenza: l'elenco delle app è quello di `linux_receipts::APPS`; la scelta del pacchetto è `pick_asset` del ramo, cioè **ogni release del ciclo passa dalla sua ricevuta**. I metadati delle due release di ogni app vengono da `gh api repos/<repo>/releases/tags/<tag>` sull'host e sono passati al guest. Passi: installa la penultima, apri (cattura), aggiorna all'ultima, apri (cattura), rimuovi; il dato sintetico del profilo resta. Log: `linux/<app>/cycle.log`, finestre `open-old.png` e `open-new.png` (lette una a una prima del commit), titolo e misure della finestra in `open-*-window.txt`.

| App | Da → a | AppImage di partenza (byte) | AppImage di arrivo (byte, SHA-256) | Installa · aggiorna | Finestra (vecchia → nuova) |
|---|---|---:|---|---|---|
| anicraft | 0.2.1 → 0.3.0 | 19.024.376 | 33.978.872 · `2f6ed01e…` | 1.4 s · 2.1 s | AniCraft — Untitled → AniCraft — Untitled |
| cadcraft | 0.20.1 → 0.21.0 | 71.125.496 | 85.723.640 · `ff412347…` | 2.5 s · 4.2 s | CADCraft → CADCraft |
| craft-anything | 0.6.0 → 0.6.1 | 65.829.368 | 66.660.856 · `7eadde1d…` | 2.9 s · 3.1 s | Craft Anything → Craft Anything |
| deckcraft | 0.19.1 → 0.20.0 | 100.628.984 | 104.925.688 · `55343fb3…` | 6.3 s · 3.4 s | DeckCraft → DeckCraft |
| designcraft | 0.21.1 → 0.22.0 | 130.423.288 | 130.800.120 · `f848d467…` | 6.5 s · 6.3 s | DesignCraft → DesignCraft |
| effectcraft | 0.25.1 → 0.26.0 | 82.725.368 | 93.252.088 · `34bb3aa2…` | 3.9 s · 4.5 s | EffectCraft - Untitled Project.ecproj → EffectCraft - Untitled Project.ecproj |
| figcraft | 0.18.0 → 0.18.1 | 95.820.280 | 95.914.488 · `9586942d…` | 4.7 s · 1.8 s | FigCraft → FigCraft |
| filmcraft | 0.20.1 → 0.21.0 | 106.338.808 | 114.694.648 · `3479b541…` | 2.3 s · 4.5 s | FilmCraft → FilmCraft |
| gridcraft | 0.19.1 → 0.20.0 | 50.297.336 | 60.115.448 · `1dbbf8f1…` | 2.0 s · 2.2 s | Book1 → Book1 |
| lightcraft | 0.21.1 → 0.22.0 | 115.673.592 | 125.008.376 · `ffcc2c93…` | 2.6 s · 2.0 s | LightCraft — LightCraft Library → LightCraft — LightCraft Library |
| mailcraft | 0.14.0 → 0.15.0 | 37.480.952 | 38.500.856 · `07b85f9a…` | 1.2 s · 1.1 s | Inbox - Mailbox - MailCraft → Inbox - Mailbox - MailCraft |
| materialcraft | 0.4.0 → 0.4.1 | 21.072.376 | 21.101.048 · `d51fbe40…` | 1.0 s · 1.5 s | MaterialCraft → MaterialCraft |
| pdfcraft | 0.21.1 → 0.22.0 | 115.087.864 | 123.992.568 · `771f61b0…` | 2.8 s · 2.1 s | PdfCraft → PdfCraft |
| photocraft | 0.23.0 → 0.23.1 | 132.078.072 | 132.164.088 · `05747b3e…` | 3.5 s · 2.2 s | PhotoCraft → PhotoCraft |
| solidcraft | 0.51.2 → 0.52.0 | 215.984.632 | 226.462.200 · `8c357a82…` | 10.0 s · 3.9 s | SolidCraft → SolidCraft |
| soundcraft | 0.20.1 → 0.21.0 | 20.916.728 | 27.711.992 · `26844a28…` | 0.8 s · 1.2 s | Untitled — SoundCraft → Untitled — SoundCraft |
| texturecraft | 0.6.0 → 0.6.1 | 41.224.696 | 41.236.984 · `90476001…` | 1.2 s · 1.9 s | TextureCraft → TextureCraft |
| vectorcraft | 0.24.0 → 0.24.1 | 147.462.648 | 148.195.832 · `bdce7e82…` | 4.0 s · 2.3 s | VectorCraft → VectorCraft |
| wordcraft | 0.18.1 → 0.19.1 | 112.032.248 | 122.628.600 · `10176ffa…` | 4.1 s · 2.6 s | WordCraft → WordCraft |

Tutti i 19 cicli (18 app con ricevute e MaterialCraft) finiscono con `PASS NATIVE APPIMAGE CYCLE <app>; DATA PRESERVED`. Cosa mostrano le finestre, oltre a «si apre»: nella versione vecchia le app Craft mostrano l'avviso di aggiornamento («X 0.4.1 is available…»), nella nuova non più (SolidCraft lo mostra come pulsante nella barra, anch'esso sparito). **LightCraft 0.22.0** si apre con un avviso dell'app («This library was upgraded for this version of LightCraft, and earlier versions can't open it»): è un messaggio dell'app sulla sua libreria di prova, non del launcher, e la finestra si apre. La 0.21.1 mostrava invece «Drive almost full» (spazio del disco del guest). **PhotoCraft** mostra «Switched to CPU rendering» in entrambe le versioni: il guest non ha una GPU.

## Hash

I 38 AppImage dei cicli (19 app × 2 release; 36 sono ricevute, 2 sono di MaterialCraft) sono stati scaricati dalle release ufficiali con `curl -fsSL` e misurati sul file con `stat -c %s` e `sha256sum` il 29 novembre: [hashes-computed.tsv](hashes-computed.tsv). Tutti e 38 coincidono, per dimensione e SHA-256, con il digest che GitHub pubblica per l'asset ([github-digests.tsv](github-digests.tsv), letto con `gh api`); i 36 delle 18 app coincidono anche con i valori di `RECEIPTS`. Il motore ricontrolla il file scaricato in ogni ciclo (`FILE … bytes=… sha256=…` nei log).

## Test

- `a_release_without_a_receipt_is_refused_and_one_with_a_receipt_is_taken`: per ognuna delle 18 app, una release con ricevuta si sceglie e una `v99.0.0` con nome giusto, URL del repository e digest valido no. **La richiesta del ticket.**
- `a_receipt_is_exact`: dimensione, digest, URL, nome diversi di un carattere o digest mancante, una prerelease, un tag diverso: rifiutati.
- `only_the_appimage_needs_a_receipt`: il `.deb` della stessa release non cambia (si sceglie ancora), Linux arm64 non cambia.
- `a_newer_release_without_a_receipt_has_no_package_here_and_the_reviewed_one_has`: ripiego #105 per ognuna delle 18.
- `receipts_belong_to_the_apps_they_name` e `every_receipt_has_the_log_of_its_cycle`: ogni ricevuta è nel log del suo ciclo (nome, dimensione, SHA-256) e il log finisce col PASS.
- `no_app_verified_on_linux_takes_a_never_cycled_release_without_a_reason`: la guardia di catalogo, sulla regola generica.
- Con il filtro tolto da `pick_asset` (`return true`) falliscono 5 dei 7 test di `linux_receipts` (gli altri due controllano i dati). Con l'elenco `EXEMPT` svuotato fallisce la guardia (MaterialCraft).
- Tre test esistenti sono cambiati perché il comportamento è cambiato di proposito: `gridcraft_on_macos_installs_only_a_version_with_a_receipt` (diceva «Linux va ancora col manifest dei checksum» per una GridCraft 0.21.0 senza ricevuta; ora dice che su Linux quella 0.21.0 non ha pacchetto e la 0.20.0 sì) `strictly_matches_architecture_for_all_linux_package_formats` (usava il nome PhotoCraft per un AppImage x86_64 inventato 0.5.0, che senza ricevuta non si sceglie più; usa un nome senza ricevute, così la prova dell'architettura resta intera) e `a_linux_version_row_sizes_only_a_certain_package` (ui-egui: usava un AppImage PhotoCraft 0.5.0 inventato, che senza ricevuta non si sceglie più, e la riga della versione non mostrava la dimensione; ora usa l'AppImage 0.23.1 che ha la ricevuta (132.164.088 byte, «126 MB») e controlla la stessa cosa: dimensione certa solo per l'AppImage già installato, nessuna per un'installazione nuova o un pacchetto).

## Cosa non è provato

- **Linux .deb, .rpm, Arch, Flatpak, tarball** delle 19 app: restano sulla regola generica, nessun ciclo.
- **Intel Mac, Linux arm64, Windows**: nessuna modifica.
- **macOS**: nessun ciclo e nessuna ricevuta; elenco e partenza pronta in [mac-da-fare-sull-air.tsv](mac-da-fare-sull-air.tsv).
- **Le 20 app Linux con un cancello proprio** e le 36 app Mac di terzi: restano fuori, col cancello e il motivo in [perimetro.md](perimetro.md).
- **La finestra oltre l'apertura**: le catture mostrano la schermata iniziale di ogni app, non le sue funzioni.
- **Richieste a GitHub**: con le 18 app che ora hanno `reviewed_recipe_on` su Linux, il ripiego di #105 chiede la lista delle versioni di ognuna quando l'ultima release non ha ricevuta; la lista salvata vale un'ora, ma con la quota anonima (60 richieste all'ora) il carico c'è. Non misurato.
- **Un repository rinominato**: la ricevuta fissa l'URL sotto il repository del catalogo; una release servita da `former_repo` (MailCraft) o da uno spostamento del feed (`repo_renames`) non la riconosce, e l'AppImage di quell'app sparisce su Linux finché le ricevute non seguono il nome nuovo. Il comportamento è sicuro (rifiuta).

## Controlli lanciati sul ramo (29 novembre 2026, AX42)

`cargo fmt --all --check`; `cargo clippy -p artcraft-launcher-core --all-targets -- -D warnings`; `cargo test --no-fail-fast` per `artcraft-launcher-core`, `artcraft-launcher-native`, `artcraft-launcher-ui-egui` e `shiftanything-tauri-proof`; `cargo xtask wasm`; `python3 tools/catalogo_remoto.py check` e `python3 tools/funzioni_catalogo.py verifica`; `node --test tools/tests/*.mjs` (25 su 25). I test Python di `tools/tests` (391) hanno 29 errori tutti `ModuleNotFoundError: jsonschema` (il modulo manca sull'AX42 e non c'è pip): sono i test di `agente_schema` e `unisci_controlli`, che questo lavoro non tocca; gli altri passano. Non lanciati: `cargo test` per `artcraft-launcher`, `artcraft-launcher-web`, `artcraft-launcher-mcp` e i test su Windows e macOS; `export_tauri_proof` (le pagine non sono toccate).
