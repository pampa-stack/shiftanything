# Archivi `.tar.gz` con disposizione per app su Linux x64

Lavoro figlio di SHIFTANYTHING - MAIN, ramo `f/cicli-linux-archivi`, base `f/pro-371-next-verification`.
Spec, piano e critica del piano: `specs/cicli-linux-archivi/`. Il launcher installava solo i `.tar.gz` nel formato
`bin/<app>` (le app Craft) e, dalla #88, l'archivio `.tar.xz` di Umi-OCR. Qui si aggiunge il `.tar.gz` di terzi con una
**disposizione dichiarata per app** (programma che parte, cartelle dei dati dell'utente, librerie e programmi che servono
dal sistema, limiti di estrazione), una **ricevuta per versione** (regola di #104, `docs/install-sources.md`) e un ciclo
vero del motore nativo (`NativeBackend`): installa la versione precedente, apri, aggiorna, apri, rimuovi.

## App verificate

| App | Versioni | Byte | SHA-256 (primi 12) | Cosa mostra la finestra |
|---|---|---|---|---|
| Filee | v2.4.1 → v2.5.0 | 132.047.012 → 146.489.623 | `2d4fd69e9227…` → `ada7ee9cbb00…` | In basso a sinistra «Version 2.4.1» e poi «Version 2.5.0» ([prima](filee/previous.png), [dopo](filee/current.png)); sopra le due versioni la domanda di primo avvio dell'app. |
| Task Explorer | v2.0.1 → v2.1.0 | 33.871.448 → 33.317.086 | `68b20f34395f…` → `56da2dc1a360…` | La finestra principale con i grafici e l'albero dei processi del guest ([prima](taskexplorer/previous.png), [dopo](taskexplorer/current.png)); la versione sta nel titolo della finestra, non nell'immagine ([prima](taskexplorer/previous-window.txt), [dopo](taskexplorer/current-window.txt): «TaskExplorer v2.0.1», «TaskExplorer v2.1»). |

### Filee

- **Dove tiene i dati.** La 2.4.1 li tiene in `~/.config/Filee` (fuori dalla cartella). La 2.5.0 spedisce nell'archivio il file
  vuoto `filee.portable` e li tiene in `data/` accanto al programma: impostazioni, log, motori scaricati. La disposizione
  dichiara `data/` come cartella dell'utente (`user_folders`, nessuna voce «spedita»): l'aggiornamento la porta nella copia
  nuova e la rimozione la lascia dov'è. Misura delle scritture: [scritture.txt](filee/scritture.txt).
- **Provato.** Un file sintetico in `data/` (messo a mano dopo l'apertura della 2.4.1, come lo avrebbe un utente che ha già
  usato la versione portabile) ha lo stesso SHA-256 prima e dopo l'aggiornamento e dopo la rimozione; lo stesso vale per un file
  sintetico e per un'impostazione fuori dalla cartella ([prima](filee/user-data-before.txt), [prima della rimozione](filee/user-data-before-remove.txt),
  [cosa resta](filee/left-after-remove.txt)). Dopo la seconda apertura i file che la 2.5.0 ha scritto da sola in `data/`
  (`settings.json`, log, due marcatori `.portable-*decided`) sono rimasti dopo la rimozione.
- **NON provato: l'aggiornamento dalla 2.5.0 in poi.** La 2.5.0 è la prima release che ha `filee.portable` e oggi è anche l'ultima:
  non esiste una release successiva con cui provare che i file che l'app scrive da sola in `data/` attraversano un aggiornamento.
  Il ciclo prova il passaggio 2.4.1 → 2.5.0 (dove `data/` contiene un file sintetico) e i test di `archive_tree` provano la copia
  delle cartelle dell'utente; quando uscirà una release dopo la 2.5.0 serve un ciclo 2.5.0 → successiva.
  Il launcher rifiuta il ritorno a una versione più vecchia di un'app di questo tipo («Going back to an older version … isn't available
  for this kind of install yet»), quindi non si poteva provare nemmeno con un aggiornamento all'indietro.
- **Primo avvio della 2.5.0.** Chiede se importare il profilo della versione precedente («Import existing data» / «Start fresh») e,
  poiché la 2.4.1 aveva scritto voci di avvio automatico e del gestore di file, se rimuoverle. Il ciclo risponde con la tastiera
  («Start fresh», poi «OK»: il mouse non arriva alla finestra su Xvfb) con [filee-dopo.sh](strumento/filee-dopo.sh); la domanda è nella cattura [current-first.png](filee/current-first.png).
  Quelle voci le scrive Filee, non il launcher: dopo la rimozione restano quelle che Filee non ha ripulito.
- **Librerie.** Nessuna oltre a quelle di un Ubuntu 24.04 desktop: le librerie che `ldd` non trova su Ubuntu nudo (X11, fontconfig,
  libinput, libxkbcommon…) sono tutte in `ubuntu-desktop-minimal`; `liblttng-ust` (tracciamento di .NET) non è nello stock e l'app parte senza
  (provato nel guest). Le librerie caricate con `dlopen` si sono provate aprendo l'app in un guest che ha solo lo stock.
- **Versione.** Provata dal testo della finestra e dall'SHA-256 di `Filee.dll` installato, uguale a quello estratto dall'archivio scaricato a parte
  e diverso tra le due versioni (il programma `Filee` è lo stesso file in tutte e due: non prova nulla).

### Task Explorer

- **Dove tiene i dati.** Fuori dalla cartella: `~/.local/share/Xanasoft/TaskExplorer/TaskExplorer.ini` ([scritture.txt](taskexplorer/scritture.txt)); nella cartella dell'app non scrive niente. La disposizione non ha quindi
  cartelle dell'utente. Un file sintetico e un'impostazione fuori dalla cartella hanno lo stesso SHA-256 dopo l'aggiornamento e la rimozione; il suo `.ini` resta dopo la rimozione ([cosa resta](taskexplorer/left-after-remove.txt)).
- **I nomi dei file.** La v2.0.1 si chiama `TaskExplorer-main-linux-x86_64.tar.gz`, la v2.1.0 `TaskExplorer-master-linux-x86_64.tar.gz` (il nome segue il ramo da cui è compilato): ogni ricevuta lega il nome esatto.
- **Librerie.** Porta le sue (Qt 6 in `lib/`, plugin Qt in `plugins/`). Dal sistema chiede solo librerie dello stock di Ubuntu 24.04 desktop (`libOpenGL`, `libGLX`, X11, xcb, glib, dbus, fontconfig, freetype, gssapi): nessuna dichiarata.
  Nel guest completo mancava `libopengl0`; nell'immagine minima c'è perché è nello stock.
- **Cosa non fa su questa macchina.** Senza privilegi non legge tutto (altri utenti, driver): il guest non li ha. Le funzioni non sono state provate, solo che parte e mostra la finestra.
- **Versione.** Dal titolo della finestra e dall'SHA-256 del programma `TaskExplorer` installato, uguale a quello dell'archivio scaricato a parte e diverso tra le due versioni.
- **Cattura.** La finestra ha grafici che cambiano di continuo: la prova è la prima cattura non vuota dopo 15 secondi (`ARCHIVI_STABLE=0`), non tre uguali di fila. Nell'albero dei processi si vede il guest, non la macchina di prova (un solo contenitore).

## Come sono stati fatti i cicli

Ambiente: contenitore Docker Ubuntu 24.04 ([Dockerfile.min](ambiente/Dockerfile.min)) con Xvfb, xfwm4 e **solo pacchetti dello stock desktop**
(`ambiente/controlla_immagine.sh` confronta la lista con `apt-get install -s ubuntu-desktop-minimal`: 63 pacchetti controllati, 0 fuori stock);
utente senza privilegi, senza capability, rete spenta durante le aperture. Il profilo è una cartella nel worktree montata nel contenitore allo stesso percorso.
Install, update e remove girano sull'host con lo stesso profilo (scaricano). `ambiente/Dockerfile.wide` è l'immagine larga delle prime esplorazioni, non usata per le prove.

Strumenti in [strumento/](strumento): `prepara.sh` (JSON della release, SHA-256 con `sha256sum` su un download separato, SHA-256 del file d'identità
dentro l'archivio), `archivi-ciclo.rs` (il ciclo, copia di `lotto-appimage.rs` del lotto #139; si compila come `crates/native/src/bin/archivi-ciclo.rs`, non committato lì),
`run-ciclo.sh` e `mostra.sh` (il ciclo e la cattura della sola finestra), `salva_prova.py`.

Il ciclo controlla quattro fonti di hash: `sha256sum`, la ricevuta nel codice, il digest di GitHub (dove c'è) e i byte che scarica il launcher; dopo ogni passo
legge la versione dal rilevamento del launcher; il file d'identità installato è quello dell'archivio, byte per byte. Prima e dopo l'aggiornamento e la rimozione
confronta gli hash dei dati dell'utente. La cattura aspetta che la finestra più grande resti uguale e non vuota per 24 secondi.

## Cosa cambia nel codice

- `PackageKind::TarGzFolder` («App folder (.tar.gz)»): un record scritto da questa versione non è leggibile da un launcher più vecchio.
- `crates/core/src/archivi_linux.rs` (nuovo): ricette, ricevute, identità, `asset_matches`, `add_digests`. Ganci minimi: `pending::archive_layout`,
  `platform::{pick_asset, recipe_platform_verified, reviewed_recipe_on, has_package_for}` (solo Linux x64; le altre piattaforme come prima),
  `release::add_reviewed_digests`, `curated::COMMUNITY_RECIPES`.
- `crates/native/src/install/archivi_gz.rs` (nuovo) e `archive_tree.rs`: lettura `.tar.gz` (formato dai primi byte), limiti per ricetta, link relativi che restano
  dentro la cartella (prima rifiutava ogni `..`), archivio senza cartella intorno, controllo dei programmi richiesti dal sistema.
- `install.rs`, `backend.rs`, `desktop_entry.rs`, `session.rs`: cancello, installazione, rimozione, ordine dei formati, ricerca del processo per cartella
  (`java`/`python` non hanno il programma d'avvio nel comando), voce di menu con categorie, classe della finestra e icona dell'archivio.
- La cartella d'installazione scelta dalla persona vale per gli AppImage: non deve impedire l'installazione di un'app che ha solo la cartella
  (`destination`, `planned_asset_on`). Vale oggi per le ricette di questo modulo, non per Umi-OCR.
- `verified-platforms.json`: `filee`, `taskexplorer` (283 → 285).

## Limiti

- La disposizione è per app, non per versione: se una release futura cambia dove l'app salva i dati (come è successo a Filee tra la 2.4.1 e la 2.5.0)
  serve un ciclo che la confermi prima della ricevuta.
- Codex e GLM non erano utilizzabili: la critica del piano l'ha fatta un agente Claude (`specs/cicli-linux-archivi/critica.md`).
- Ho letto 15 righe dello script di avvio di textgen (AGPL-3.0) prima di accorgermi della regola 23 di AGENTS.md; non ho letto altro codice delle app GPL/AGPL.
- Ciclo su una CPU e su Ubuntu 24.04 (guest Docker, `--network none` nelle aperture).
