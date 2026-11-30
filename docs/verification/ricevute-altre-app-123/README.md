# Issue #123: ricevuta per versione per le altre app

Prove del 29 novembre 2026: Linux x64 su un guest dell'AX42 e, nella sezione [macOS](#macos), Apple Silicon sul MacBook Pro, a solo testo. Nessuna immagine fatta sui Mac è nel repository: le catture qui sotto sono dell'unico schermo di un guest Linux, la sola finestra dell'app (il resto è nero).

## Cosa cambia

La regola di `docs/install-sources.md` (#104) — una versione si installa su un sistema solo con una ricevuta del suo pacchetto, aggiunta nel cambio che porta il log del suo ciclo — vale ora anche per **l'AppImage su Linux x64** di 18 app: AniCraft, CadCraft, Craft Anything, DeckCraft, DesignCraft, EffectCraft, FigCraft, FilmCraft, GridCraft, LightCraft, MailCraft, PDFCraft, PhotoCraft, SolidCraft, SoundCraft, TextureCraft, VectorCraft, WordCraft. **MaterialCraft ha il ciclo (19° log) ma non le ricevute**: è l'app d'esempio senza ricevute che i test del motore e dell'interfaccia usano per le release mai provate (come `windows_materialcraft` per Windows) e non è nell'elenco delle verificate su Linux; le sue ricevute entrano con test che usino un'altra app d'esempio. Sta in `EXEMPT` con questo motivo. Le ricevute (nome, dimensione, SHA-256 di due release stabili per app: quella da cui parte il ciclo e quella a cui arriva) sono in `crates/core/src/linux_receipts.rs`; `pick_asset` ammette un AppImage di queste app solo se coincide con una ricevuta (`reviewed_linux_receipt_asset`). Un AppImage di una release nuova senza ricevuta non si installa; il controllo degli aggiornamenti offre la più recente che ce l'ha e dice quale versione più nuova non ha ancora il pacchetto (#105).

Non cambia: `.deb`, `.rpm`, Arch, Flatpak e tarball delle stesse release (restano sulla regola generica: il ciclo qui è dell'AppImage), Linux arm64, Windows. macOS ha la sua sezione qui sotto.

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

## macOS

La stessa regola vale ora per **il DMG su macOS** di 11 app: AniCraft, CADCraft, DeckCraft, DesignCraft, EffectCraft, FigCraft, PDFCraft, PhotoCraft, TextureCraft, VectorCraft, WordCraft. Le ricevute (nome, dimensione, SHA-256 del DMG `<app>-<versione>-macos-universal.dmg` delle due release del ciclo) sono in `crates/core/src/mac_receipts.rs`, gemello di `linux_receipts.rs`; `mac_receipt_repo` le legge come quelle di GridCraft (#104), e `pick_asset` ammette il DMG di queste app solo se coincide con una ricevuta. Un DMG di una release nuova senza ricevuta non si installa; il controllo degli aggiornamenti offre la più recente che ce l'ha (#105). Vale anche su Mac Intel, che prende lo stesso DMG universale: lì nessun ciclo. I due DMG di PhotoCraft che erano in `reviewed_assets` passano a `mac_receipts` (stessi valori).

**Restano fuori, con il motivo in `mac_receipts::EXEMPT`** (una guardia fallisce se un'app verificata su macOS prende un DMG mai provato senza ricevute né motivo):
- **SoundCraft e FilmCraft**: l'Info.plist di tutte e due le versioni chiede il microfono (`NSMicrophoneUsageDescription`, entitlement `audio-input`); **LightCraft**: chiede di controllare altre app (`NSAppleEventsUsageDescription`, entitlement `apple-events`). Il Mac dei cicli è il computer personale di una persona: un'app che può chiedere un permesso all'avvio non si apre lì. Lettura degli Info.plist dei 30 DMG, montati senza aprirli: [macos/info-plist.log](macos/info-plist.log) (script [macos/info-plist.sh](macos/info-plist.sh)), SoundCraft fermata prima dell'apertura: [macos/soundcraft/not-opened.log](macos/soundcraft/not-opened.log).
- **SolidCraft**: installata la 0.51.2 (firma `G5QA5U5X2S`, notarizzata, Info.plist senza permessi), alla prima apertura è comparsa una finestra di sistema (CoreServicesUIAgent, 400×70 punti); il ciclo si è fermato senza toccarla e l'app è stata chiusa. Il testo non è stato letto. [macos/solidcraft/stopped.log](macos/solidcraft/stopped.log).
- ~~**Handy e draw.io**~~ (chiuso da #164, non sono più in `EXEMPT`): la regola generica leggeva anche un nome generico (`handy-<versione>-macos-universal.dmg`, `draw.io-<versione>-macos-<arm64|universal>.dmg`, il nome vero `draw.io-arm64-<versione>.dmg` e `Handy_<versione>_aarch64.dmg` di Handy con qualunque digest). Le ricevute vengono da prima di #123: Handy 0.10.2 in `docs/verification/pro-371.md` (`verify_handy`), draw.io 32.6.10 → 32.7.4 in `docs/verification/pro-371-daily-apps-505/drawio-native-cycle.log`. Ora il DMG Mac di queste due app si sceglie solo se nome, dimensione e SHA-256 coincidono con una ricevuta di `reviewed_assets` (`mac_receipt_repo`); un DMG senza ricevuta non si installa e il controllo offre la più recente che ce l'ha (#105).
- **MaterialCraft**: l'app d'esempio senza ricevute dei test, come su Linux.

### Cicli

MacBook Pro (macOS 26.4, Apple Silicon), in background, solo a testo: nessuna cattura, nemmeno temporanea. Strumento: [macos/shift123-mac-cycle.rs](macos/shift123-mac-cycle.rs) e [macos/run.sh](macos/run.sh), copiati da quelli di #105/#104 ([mac-testo-105-104](../mac-testo-105-104/)) con queste differenze: l'elenco delle app è `mac_receipts::APPS`, l'app si apre due volte (dopo l'installazione e dopo l'aggiornamento), e la scelta del pacchetto è `pick_asset` del ramo, cioè **ogni DMG del ciclo passa dalla sua ricevuta**. Profilo usa e getta dentro il worktree (HOME, `CFFIXED_USER_HOME`, dati del launcher, cartella Applicazioni, Cestino); il launcher apre l'app con `open -n -g` e le passa la HOME del profilo. Passi: misura i due DMG ufficiali con `curl`, `stat` e `shasum -a 256` (righe `DMG … bytes=… sha256=…`, confrontate col digest di GitHub di [mac-cicli.tsv](mac-cicli.tsv), letto con `gh api` lo stesso giorno: 30 su 30 uguali); installa la release di partenza (controllo normale della lista, nessuna versione scelta), controlla architettura, firma Developer ID `DJ6XS33FX8` e Gatekeeper (`spctl`: «Notarized Developer ID»), apre, legge la finestra con l'accessibilità (`orca computer get-app-state --no-screenshot`: titolo ed elementi), chiude, aggiorna con un controllo normale (riga `OFFERED`: sempre la release di arrivo, `newer_without_package=None`), apre e legge di nuovo, chiude, rimuove; il dato sintetico del profilo resta. Prima di ogni installazione e apertura lo script aspetta 5 minuti senza input sul Mac e almeno 10 GB liberi; dopo ogni apertura controlla che nessuna finestra di sistema (SecurityAgent, UserNotificationCenter, CoreServicesUIAgent) sia sullo schermo e si ferma senza toccarla se c'è. macOS tiene una cache degli shader per app nella cartella di cache dell'utente, fuori da ogni HOME: lo script la toglie se l'ha creata il ciclo (righe `SYSTEM FOLDER`) e alla fine cerca nella Libreria dell'utente e nelle cartelle temporanee quello che il ciclo ha lasciato (riga `OUTSIDE THE WORKTREE nothing` in tutti gli 11 log, che il test delle ricevute ora richiede). Dopo i cicli, con la revisione, lo script è diventato più severo: non apre un'app con una qualsiasi chiave `…UsageDescription` (prima erano sei: microfono, fotocamera, Apple Events, registrazione dello schermo, estensioni, helper privilegiati) e fallisce se resta qualcosa fuori dal worktree. Le 11 app non ne dichiarano nessuna ([macos/info-plist.log](macos/info-plist.log)), quindi i cicli non cambiano. Quella di PhotoCraft c'era già (27 novembre, da una prova precedente: PhotoCraft non è installata sul Pro) ed è rimasta.

| App | Da → a | DMG di partenza (byte) | DMG di arrivo (byte, SHA-256) | Installa · aggiorna | Finestra (vecchia → nuova) |
|---|---|---:|---|---|---|
| anicraft | 0.2.1 → 0.3.0 | 35.683.097 | 68.429.994 · `4f49f9a2…` | 6.9 s · 9.9 s | AniCraft — Untitled → AniCraft — Untitled |
| cadcraft | 0.20.1 → 0.21.0 | 84.807.713 | 109.605.795 · `e5b64321…` | 12.4 s · 17.8 s | CADCraft → CADCraft |
| deckcraft | 0.19.1 → 0.20.0 | 114.480.941 | 124.264.814 · `e820ee8f…` | 16.5 s · 18.4 s | DeckCraft → DeckCraft |
| designcraft | 0.21.1 → 0.22.0 | 276.940.818 | 277.520.533 · `46ad9c98…` | 51.0 s · 46.3 s | DesignCraft → DesignCraft |
| effectcraft | 0.25.1 → 0.26.0 | 90.485.479 | 102.578.691 · `0e522f52…` | 13.4 s · 15.5 s | EffectCraft - Untitled Project.ecproj → EffectCraft - Untitled Project.ecproj |
| figcraft | 0.18.0 → 0.18.1 | 111.451.767 | 111.559.702 · `de7bc22f…` | 19.6 s · 14.9 s | FigCraft → FigCraft |
| pdfcraft | 0.21.1 → 0.22.0 | 135.468.910 | 145.835.486 · `ad45ca52…` | 17.7 s · 18.7 s | PdfCraft → PdfCraft |
| photocraft | 0.23.0 → 0.23.1 | 274.134.041 | 274.188.048 · `606a5291…` | 42.4 s · 91.3 s | PhotoCraft → PhotoCraft |
| texturecraft | 0.6.0 → 0.6.1 | 64.983.981 | 65.066.767 · `581b5196…` | 10.4 s · 9.9 s | TextureCraft → TextureCraft |
| vectorcraft | 0.24.0 → 0.24.1 | 177.522.295 | 178.405.039 · `8dee5996…` | 31.2 s · 23.4 s | VectorCraft → VectorCraft |
| wordcraft | 0.18.1 → 0.19.1 | 132.189.627 | 144.499.906 · `df13cabf…` | 18.2 s · 18.4 s | WordCraft → WordCraft |

Tutti gli 11 cicli finiscono con `PASS NATIVE CYCLE <app>, private Trash and synthetic data preserved`; la versione del bundle aperto (`VERSION WHILE OPEN`) è la partenza la prima volta e l'arrivo la seconda. Le finestre lette a testo mostrano la schermata iniziale di ogni app (TextureCraft è in italiano: segue la lingua del sistema).

### Test

In `mac_receipts`, gli stessi di `linux_receipts`: una release con ricevuta si sceglie e una `v99.0.0` con nome, URL e digest giusti no (anche su Mac Intel); una ricevuta cambiata in un carattere, senza digest, prerelease o su un altro tag non vale; una release più nuova senza ricevuta non ha pacchetto e c'è una ricetta rivista; ogni ricevuta appartiene alla sua app; ogni ricevuta è nel log del suo ciclo (riga `DMG` con byte e SHA-256 e riga del launcher) e il log finisce col PASS; la guardia sulle app verificate su macOS, che prova i nomi `-macos-universal`, `-macos-arm64` e `-macos-aarch64` sotto ogni nome dell'app (anche quelli vecchi). Con il filtro tolto (`reviewed_mac_receipt_asset` che accetta ogni DMG) falliscono 4 dei 6 test di `mac_receipts`; gli altri due controllano i dati: [log](macos/test-without-filter.log).

Test esistenti cambiati perché il comportamento è cambiato di proposito, ognuno con il commento nel codice:
- core, `texturecraft_selects_published_desktop_assets`: il DMG 0.1.0 della fixture, senza ricevuta, ora non si prende su macOS (Linux invariato); `macos_prefers_the_published_universal_build`, `macos_split_builds_match_the_processor`, `intel_macos_never_selects_an_arm_only_build`, `apple_silicon_rejects_an_intel_only_release`, `picks_the_native_build_first_and_falls_back_to_emulation`: le prove di architettura su Mac usano MaterialCraft al posto di PhotoCraft, così restano intere.
- native, `a_stand_in_is_sought_only_where_it_can_help_and_not_again_after_nothing_was_found`: l'app «senza copia né ricetta rivista» su Mac è MaterialCraft (PhotoCraft ora ce l'ha); `scoped_mcp_egui_approval_executes_native_fixture_lifecycle`: la fixture MCP annuncia le release 0.23.0 e 0.23.1 di PhotoCraft con il DMG della ricevuta.
- ui-egui, 41 test in 12 file: le fixture davano alle app Craft release Mac inventate (0.5.0, 150 MB, senza digest), che ora non si installano. In `ui.rs` le app che aggiornano o si installano hanno le release vere con ricevuta (PhotoCraft 0.23.0 → 0.23.1, EffectCraft 0.25.1 → 0.26.0, VectorCraft 0.24.1, PDFCraft 0.22.0, DesignCraft 0.22.0, WordCraft 0.19.1, come già faceva il test portoghese), il download tenuto passa a SoundCraft e le prove delle versioni a MaterialCraft; nelle lingue le app da aggiornare sono MaterialCraft e LightCraft. Testi e numeri attesi seguono le release vere (per esempio «Update to 0.23.1», «261 MB»). Nessun test tolto o reso più debole.

## Cosa non è provato

- **Linux .deb, .rpm, Arch, Flatpak, tarball** delle 19 app: restano sulla regola generica, nessun ciclo.
- **Intel Mac**: le ricevute valgono anche lì (stesso DMG universale), nessun ciclo. **Linux arm64, Windows**: nessuna modifica.
- **macOS, 4 app**: SoundCraft, FilmCraft, LightCraft e SolidCraft non hanno un ciclo con apertura sul Pro (motivi sopra; SolidCraft ha il ciclo dei pacchetti del 27 nov senza apertura, #171) e restano sulla regola generica. Le altre 11: la finestra oltre la schermata iniziale e un'app aperta in mezzo all'uso normale del Mac non sono provate.
- **Le 20 app Linux con un cancello proprio** e le 36 app Mac di terzi: restano fuori, col cancello e il motivo in [perimetro.md](perimetro.md).
- **La finestra oltre l'apertura**: le catture mostrano la schermata iniziale di ogni app, non le sue funzioni.
- **Richieste a GitHub**: con le 18 app che ora hanno `reviewed_recipe_on` su Linux, il ripiego di #105 chiede la lista delle versioni di ognuna quando l'ultima release non ha ricevuta; la lista salvata vale un'ora, ma con la quota anonima (60 richieste all'ora) il carico c'è. Non misurato.
- **Un repository rinominato**: la ricevuta fissa l'URL sotto il repository del catalogo; una release servita da `former_repo` (MailCraft) o da uno spostamento del feed (`repo_renames`) non la riconosce, e l'AppImage di quell'app sparisce su Linux finché le ricevute non seguono il nome nuovo. Il comportamento è sicuro (rifiuta).

## Controlli lanciati sul ramo (29 novembre 2026, AX42)

`cargo fmt --all --check`; `cargo clippy -p artcraft-launcher-core --all-targets -- -D warnings`; `cargo test --no-fail-fast` per `artcraft-launcher-core`, `artcraft-launcher-native`, `artcraft-launcher-ui-egui` e `shiftanything-tauri-proof`; `cargo xtask wasm`; `python3 tools/catalogo_remoto.py check` e `python3 tools/funzioni_catalogo.py verifica`; `node --test tools/tests/*.mjs` (25 su 25). I test Python di `tools/tests` (391) hanno 29 errori tutti `ModuleNotFoundError: jsonschema` (il modulo manca sull'AX42 e non c'è pip): sono i test di `agente_schema` e `unisci_controlli`, che questo lavoro non tocca; gli altri passano. Non lanciati: `cargo test` per `artcraft-launcher`, `artcraft-launcher-web`, `artcraft-launcher-mcp` e i test su Windows e macOS; `export_tauri_proof` (le pagine non sono toccate).
