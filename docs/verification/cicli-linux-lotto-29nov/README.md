# Lotto Linux del 29 novembre: 11 app verificate su Linux x64

Ramo `f/cicli-linux-lotto-29nov`, base `f/pro-371-next-verification`. Ogni app qui sotto ha avuto un ciclo vero del motore nativo (`NativeBackend`): installa la versione precedente, apri, aggiorna, apri, rimuovi. Ogni PNG è stato aperto e letto prima del commit. Le catture sono solo di Linux (Xvfb), e ritagliano la sola finestra dell'app.

## Esito per app

| App | Versioni | Byte | SHA-256 (primi 12) | Cosa mostra la finestra |
|---|---|---|---|---|
| LocalAI Desktop | v5.0.1 → v5.1.0 | 137.495.923 → 137.541.102 | `5c6f906900cc…` → `e27af109575d…` | Pagina d'errore dell'app («l'ultima installazione non è finita»: senza rete non scarica il suo server). Catture identiche; la versione è nel log dell'app: «launcher 5.0.1 starting». poi «launcher 5.1.0 starting». |
| Karing | v1.2.26.2933 → v1.2.26.2934 | 73.628.152 → 73.660.920 | `7195074ce2dc…` → `f7202cbd77de…` | Schermata della privacy al primo avvio. uguale nelle due versioni. Il log dell'app dice `launch 1.2.26.2933`. poi `1.2.26.2934`. |
| Locally Uncensored | v3.1.2 → v3.1.3 | 131.381.752 → 133.315.064 | `16bc7d7fa673…` → `cac43d46a06e…` | Schermata di benvenuto «LU by LU Labs». uguale. Il log dell'app dice `LU starting version="3.1.2"`. poi `"3.1.3"`. |
| OpenClaw | v2026.11.11 → v2026.11.12 | 498.674.168 → 498.907.640 | `8e01c145da75…` → `bee1c8ae8895…` | La finestra dice a schermo «Bundled with app v2026.11.11» e poi «v2026.11.12». |
| Rizzo PII | v2.1.0 → v2.2.0 | 240.437.752 → 306.035.192 | `8162bc99082c…` → `13e24b5e6a22…` | La finestra mostra in basso «v2.1.0» e poi «v2.2.0» (e l'errore del download del modello. che senza rete non può partire). |
| OpenHands Agent Canvas | v1.45.0 → v1.46.0 | 200.550.258 → 200.698.136 | `0f546613342a…` → `a4ce407b5311…` | Pagina di caricamento dell'app («agent-server: exited with code 2»: senza rete non scarica Python). Le due catture differiscono solo per il giro dello spinner; la versione è provata dal record e dall'hash. |
| AiderDesk | v0.92.0 → v0.93.0 | 355.730.213 → 346.755.649 | `fb50e2385449…` → `26f1e49b19c5…` | Schermata «Welcome to AiderDesk» del primo avvio. identica nelle due versioni; la versione è provata dal record e dall'hash del file. |
| Atomic Chat | v2.4.7 → v2.5.2 | 354.716.152 → 355.269.112 | `43edcef54d12…` → `8876acb234f3…` | Vecchia: «Meet Atomic Chat». Nuova: solo il logo di caricamento (senza rete resta lì anche dopo 60 secondi). |
| OpenMausBot | v0.1.186 → v0.1.187 | 332.858.372 → 333.075.149 | `7000e6cbec89…` → `d6a0271dedc8…` | «Opening your workspace…» con lo spinner. uguale nelle due versioni; la versione è provata dal record e dall'hash. |
| Whispering | v7.9.0 → v7.10.0 | 104.409.592 → 107.215.352 | `75b529a56ac3…` → `035c80919006…` | Interfaccia principale in tutte e due; la nuova mostra l'avviso «Failed to check for updates» (senza rete). |
| bolt.diy | v1.0.2 → v1.0.3 | 263.971.761 → 263.971.763 | `087ac6ac94ac…` → `0531f7ad1a6e…` | Vecchia: schermata «Where ideas begin». Nuova: «Welcome to Bolt. Step 1 of 4» (stato di primo avvio). Il file della v1.0.2 si chiama ancora `bolt-1.0.0-…`. |

Tutte le catture sono state fatte con la rete spenta (`--network none`): le app mostrano quello che mostrano senza rete. Il launcher ha scaricato i pacchetti da GitHub fuori dal contenitore; le aperture sono dentro.

## Non verificate (5 app), con il motivo

Le prove stanno in [non-verificate/](non-verificate): log del ciclo, albero delle finestre e processi al momento del fallimento.

| App | Perché |
|---|---|
| Doop (0.15.0 → 0.15.1) | Il programma esce subito con un errore di Tauri nel setup (`No such file or directory`), anche lanciato a mano con le cartelle della home create. Causa non trovata. |
| Sonic Visualiser (5.0.1 → 5.2.1) | Il suo AppImage usa il vecchio runtime (`a01f60b`), che non sa `--appimage-extract-and-run` e vuole FUSE; il contenitore non ha FUSE. |
| eSearch (15.7.1 → 15.8.0) | Parte solo nella barra di sistema: la finestra «eSearch» esiste (800×600) ma non risulta mai visibile, quindi non c'è nulla da catturare. |
| Nimbalyst (0.83.0 → 0.84.5) | Nessuna finestra visibile in 7 minuti e mezzo, senza rete. Una prima prova è anche scaduta nel download di 840 MB (limite alzato da 10 a 30 minuti). |
| AnythingLLM (1.19.0 → 1.20.0) | La finestra «AnythingLLM» (800×600) viene creata ma non mostrata in 7 minuti e mezzo, senza rete. |

Il codice di queste cinque non è nel ramo: niente ricetta accesa senza prova.

## Whispering: perché la 7.9.0 → 7.10.0 e non la 7.11.0

La 7.11.0 (`Whispering_7.11.0_amd64.AppImage`, 102.181.368 byte, `c08916d1…`) contiene 36.109 istruzioni AVX-512 ([avx512.txt](non-verificate/whispering-7.11.0/avx512.txt)) e la CPU di questa macchina (Intel Haswell, solo AVX2) la ferma con «istruzione illegale» (uscita 132, `exit code 127` nel messaggio del launcher). Non è un difetto del launcher né del pacchetto. La 7.10.0 e la 7.9.0 girano. Il ciclo registrato è quindi 7.9.0 → 7.10.0; la ricevuta della 7.11.0 non c'è, così la 7.11.0 non viene offerta su Linux finché qualcuno non la prova su una CPU con AVX-512.

## Cosa cambia nel codice

- `release.rs`: `LINUX_LOT_APPIMAGES` (11 app) entra nel cancello `qualified_linux_appimage_recipe`; le ricevute (nome, byte, SHA-256 calcolato con `sha256sum` sul file scaricato, uguale al digest di GitHub) stanno in `reviewed_assets`, nello stesso braccio `(repo, tag)` di quelle Mac e Windows già presenti. Il cancello accetta il tag di Karing con il quarto numero (`1.2.26.2933`, metadato di build) solo per Karing.
- `platform.rs`: le app del lotto sono verificate solo su Linux x64 e la scelta del file Linux è solo x64; gli altri sistemi tengono le regole di prima. [Matrice prima](matrice-prima.txt) e [dopo](matrice-dopo.txt): `recipe_platform_verified` per 591 schede × 6 sistemi (esempio `strumento/matrice_piattaforme.rs`). Cambiano 17 celle su 3.546: 7 di Linux x64 da 0 a 1 (LocalAI, Karing, OpenClaw, Rizzo PII, AiderDesk, OpenMausBot, Whispering) e 10 da 1 a 0, cinque per bolt.diy e cinque per OpenHands (Mac arm64 e x64, Windows arm64 e x64, Linux arm64: avevano un'identità senza ricetta, ora la ricetta c'è solo per Linux x64). Atomic Chat e Locally Uncensored non cambiano in nessuna cella.
- `detect.rs`: il record di Karing (`1.2.26.2933`) si rilegge come versione, solo per Karing (un test controlla che DBeaver, che ha anch'esso quattro numeri, non cambi). Senza questa riga il launcher, dopo l'installazione, vedeva «installata, versione sconosciuta»: il ciclo lo ha trovato. Test: `a_launcher_record_with_karing_four_numbers_reads_back_as_that_version`.
- `curated.rs`: `BOLT_DIY` e `OPENHANDS_CANVAS` (nuove identità: nome, editore, sito dalla scheda); test del numero di AppImage verificate. Le due nuove identità valgono solo per Linux x64 (`recipe_platform_verified` risponde no altrove), così nessun altro sistema le raggiunge dal percorso generico dei pacchetti; nella matrice le loro celle diverse da Linux x64 passano da 1 a 0 perché prima non avevano nessuna ricetta e ora ne hanno una solo per Linux x64. Due test lo tengono fermo: `recipe_platform_verified` è falso sugli altri cinque sistemi, e nessuno di loro riceve l'AppImage.
- `desktop_entry.rs`: categorie del menu e `StartupWMClass` (la classe che la finestra dichiara, misurata con `xprop`) per ogni app; un test controlla le 11 classi. **I cicli di OpenClaw, Rizzo PII, OpenHands e bolt.diy sono stati registrati prima di questa correzione**: nei loro `desktop-entry.txt` la classe è ancora quella di ripiego (l'identificativo del pacchetto: `ai.openclaw.mac`, `com.rizzoai.pii-anonymizer`, `openhands-canvas`, `bolt-diy`), mentre il codice ora scrive `Openclaw-desktop`, `App`, `openhands-agent-canvas`, `bolt`. Il resto del ciclo non dipende da quel campo; la voce di menu corretta non è stata rigirata. Il menu di OpenClaw ha ancora la descrizione «Connect to the OpenClaw gateway from macOS» (la scheda è unica per tutti i sistemi).
- Nessuna icona: le voci di menu non hanno icona (niente file di terzi aggiunti senza provenienza, regola 24).
- `verified-platforms.json`: 11 id aggiunti a Linux x64 (283 → 294 con il ramo base); `catalog-edition.json`: edizione 4.

## Come sono stati fatti i cicli

Ambiente: contenitore Docker Ubuntu 24.04 ([Dockerfile](ambiente/Dockerfile)) con Xvfb, xfwm4 e le librerie di Electron, GTK e WebKit, utente senza privilegi e senza capability, rete spenta durante le aperture. Il profilo è una cartella dentro il worktree (`target/lotto/<app>/profile`), montata nel contenitore allo stesso percorso: un solo filesystem per tutto il ciclo. Installa, aggiorna e rimuovi girano sull'host con lo stesso profilo, perché devono scaricare.

Strumenti in [strumento/](strumento): `prepara.sh` (JSON della release e SHA-256 con `sha256sum` su un download separato), `aggiungi_ricevuta.py` e `aggiungi_app.py` (ricevute e ricetta), `lotto-appimage.rs` (il ciclo, copia di `nuovo-ciclo-89/linux/shift89-appimage.rs`), `run-ciclo.sh` e `mostra.sh` (il ciclo e la cattura), `salva_prova.py`, `aggiungi_verificata.py`, `rimuovi_app.py`.

Il ciclo controlla che tre cose coincidano: il digest che usa il launcher (ricevuta), l'hash di `sha256sum` sul file scaricato e il digest di GitHub. Dopo ogni passo legge la versione dal rilevamento del launcher. Prima e dopo l'aggiornamento e la rimozione confronta l'hash di un file dell'utente e di una impostazione sintetica; alla fine la voce di menu del launcher non c'è più e le cartelle dei dati dell'app sono rimaste.

Aperture con `--no-sandbox` (come in `pro-371-beta-021-lot/termix/verify.rs`: Chromium nel contenitore non ha i namespace utente) e `APPIMAGE_EXTRACT_AND_RUN=1` (il contenitore non ha FUSE; stessa scelta del processo Tauri Linux). La cattura aspetta che la finestra più grande resti uguale e non vuota per 24 secondi; per le app con animazioni che non si ripetono (OpenHands, OpenMausBot, Whispering, Atomic Chat, bolt.diy) prende la prima cattura non vuota dopo l'attesa (`LOTTO_STABLE=0`).

## Limiti

- Le catture sono senza rete: mostrano il primo avvio o l'errore di rete dell'app. Nessuna funzione delle app è stata provata (chat, VPN, voce, modelli).
- Su 4 app su 11 le due catture sono identiche byte per byte (LocalAI, Karing, Locally Uncensored, AiderDesk), e su OpenMausBot e OpenHands differiscono solo per il fotogramma dello spinner: la versione la prova il record del launcher, l'hash del file e, dove c'è, il log dell'app. Solo OpenClaw e Rizzo PII la mostrano a schermo.
- Un utente Ubuntu 24.04 senza `libfuse2` apre questi AppImage dal menu solo se l'app supporta `--appimage-extract-and-run` (`appimage_runtime_flag`): per queste 11 non è stato aggiunto, come per Termix e RawTherapee.
- Il ciclo è su una sola CPU (Haswell) e una sola versione di Ubuntu (24.04); le app sono ricompilate dagli autori, non da noi.
- Codex non era utilizzabile (limite d'uso fino al 3 dicembre): la critica del piano l'ha fatta un agente Claude, `specs/cicli-linux-lotto-29nov/critica.md`.

## Riproduzione

1. `docker build --network host -t shift-lotto-29nov-qa docs/verification/cicli-linux-lotto-29nov/ambiente`.
2. `strumento/prepara.sh <id> <repo> <tag vecchio> <file vecchio> <tag nuovo> <file nuovo>`.
3. `strumento/aggiungi_app.py <id> <COSTANTE> <repo> <categorie> <classe finestra o -> <tag prossimo>` (copia `lotto-appimage.rs` in `crates/native/src/bin/` e `cargo build --locked -p artcraft-launcher-native --bin lotto-appimage`).
4. `strumento/run-ciclo.sh <id> <secondi di attesa>` (con `LOTTO_STABLE=0` o `LOTTO_SPREAD=0.05` per le app animate).
5. Leggere i PNG, poi `strumento/salva_prova.py <id>` e `strumento/aggiungi_verificata.py <id>=<versione provata>`.

## Hash

| App | SHA-256 versione vecchia | SHA-256 versione nuova |
|---|---|---|
| LocalAI Desktop | `5c6f906900ccf6e646891480447aa6273f39739259e57da07ec4aed51401af8c` | `e27af109575d6aa1333a043cc9e95b160268c6fc747d7f1de4cc5e3bc29f112e` |
| Karing | `7195074ce2dcc979fc07d33b685a30403f4e3b6a801680b873ff06dd65b8cca0` | `f7202cbd77de6a8e9cda77ae194f158e8e8426262513581cb0cfef785ecc5f37` |
| Locally Uncensored | `16bc7d7fa67385a1104e62ad3e62e04c388baf24ec322db053ac2a2869252efd` | `cac43d46a06ef96aab1519a2244e3b3f6902389f41020094447d438069527cdb` |
| OpenClaw | `8e01c145da75c3cc0e4a108380a4acbad235ab69b65c0876d58dd677683b2f2e` | `bee1c8ae889519ea55ff2dd5285f32bdfdd07aeb81b841dbe4e053533836b10e` |
| Rizzo PII | `8162bc99082c0f742022e92eb2c9bd1b494319304f165efd2b56a9b83d0ff73e` | `13e24b5e6a221b7044e801c5558002305319bce1dff95356dbc906446cc752ed` |
| OpenHands Agent Canvas | `0f546613342aaf18db213065207cb234cc1672278993e3b0e01a99c17ad3f3f6` | `a4ce407b5311fea6ba478f66bd0d50c826e565960e665b3c28ce7773337e3e12` |
| AiderDesk | `fb50e2385449c702dae571837ec50cec500e56c92af9112f8f0a8fa6c66da587` | `26f1e49b19c5d1eac8a4c8979e8ab79d140d2e34e48895c9bd58ae38829d31b7` |
| Atomic Chat | `43edcef54d129cebead5e4e530485fe8ac794ccb96cbe9d5df31a2a0979f0182` | `8876acb234f34d112cd5b3dd706c7969a370e5a833dd6376200b1e699f016aa4` |
| OpenMausBot | `7000e6cbec895cdea34d62b0f327f7a2b9c44d33b109fe688b4079d99852eaee` | `d6a0271dedc8ae66865c63085f9de41a58f02484c07188541300df9697f476cd` |
| Whispering | `75b529a56ac3ecac5a6bfe773658654dbe260dda6463a6c0414e506396aca1ef` | `035c80919006a9575e25574951ca9830d665677ca2a3a39a38043e2040c46038` |
| bolt.diy | `087ac6ac94accc635e49dadae9251d501153c2b45decfccd4bee45af3987f99c` | `0531f7ad1a6ed2d04f2d7975a9a4ae0ee8ae9c5b2d13c2272f740c30602b03bb` |
