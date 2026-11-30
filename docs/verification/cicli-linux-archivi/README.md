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
| OpenRefine | 3.10.0 → 3.10.1 | 148.771.610 → 148.777.227 | `bb6eb316f21f…` → `806e38e41592…` | La pagina di OpenRefine nel browser del guest (Epiphany): «Version 3.10.0 [TRUNK]» e poi «Version 3.10-SNAPSHOT [TRUNK]», l'etichetta che l'app dà alla 3.10.1 ([prima](openrefine/previous.png), [dopo](openrefine/current.png)). |
| textgen | v4.8 → v4.9 | 321.536.231 → 322.350.266 | `668a571315bc…` → `b38b2e09c9d7…` | L'interfaccia di chat nella finestra «TextGen» da 1200×800 ([prima](textgen/previous.png), [dopo](textgen/current.png)); la versione non è scritta nell'immagine: sta nell'SHA-256 di `app/server.py` installato, uguale a quello dell'archivio scaricato a parte e diverso tra le due versioni ([prima](textgen/entry-old.sha256), [dopo](textgen/entry-new.sha256)). |
| Cardinal | 26.01 → 26.02 | 1.112.002.961 → 1.113.893.699 | `7348ca456f41…` → `657df0beeec0…` | Il rack modulare con la patch di partenza; in alto a destra «Cardinal Standalone 26.01» e poi «Cardinal Standalone 26.02» ([prima](cardinal/previous.png), [dopo](cardinal/current.png)). |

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

### OpenRefine

- **Che cos'è qui.** Un server web locale avviato dallo script `refine`: la «finestra» è la pagina che apre nel browser predefinito (`xdg-open`). Nel guest il browser è Epiphany (`Dockerfile.openrefine`,
  strumento di prova, non requisito); la cattura è della finestra del browser, classe `epiphany` ([prima](openrefine/previous-window.txt)), con la pagina di OpenRefine dentro. Nella seconda cattura il browser mostra due schede perché
  il profilo del browser è lo stesso nelle due aperture.
- **Cosa chiede al sistema.** Java 11 o più recente e `curl` o `wget` (lo script controlla che il server risponda: senza, esce con un errore). Né Java né `curl`/`wget` sono nello stock di Ubuntu 24.04 desktop:
  la ricetta li dichiara (`programs`: `java` → `default-jre`, `curl|wget` → `curl`) e l'installazione è **rifiutata prima del download** se mancano. Prova negativa sulla macchina di prova (ha `curl` e `wget`, non ha Java):
  [refusa.log](openrefine/refusa.log) — «OpenRefine needs programs that aren't installed: java. On Ubuntu or Debian install them with: sudo apt install default-jre», nessuna cartella né voce di menu scritte.
  Install, update e remove del ciclo girano nel guest (`ARCHIVI_PROBE_IN_GUEST=1`), che ha `default-jre` e `curl`.
- **Dove tiene i dati.** I progetti e le estensioni in `~/.local/share/openrefine`, fuori dalla cartella ([scritture.txt](openrefine/scritture.txt)). `refine.ini` (porta, memoria, indirizzo) è l'unico file della cartella che
  l'utente modifica: sta in `keep`. Il ciclo lo modifica (una riga di commento) dopo la prima apertura e ha lo stesso SHA-256 dopo l'aggiornamento e la rimozione
  ([prima](openrefine/user-data-before.txt), [prima della rimozione](openrefine/user-data-before-remove.txt), [cosa resta](openrefine/left-after-remove.txt)): al posto del `refine.ini` della versione nuova resta quello dell'utente.
- **Percorso con spazi.** `refine` entra nella propria cartella con `cd` sul risultato di `dirname $0` senza virgolette: se la cartella dei dati del launcher ha uno spazio l'installazione è rifiutata prima del download (`plain_path_only`, come Umi-OCR; coperto da un test, non dal ciclo).
- **Aggiornamento con l'app aperta.** Il processo è un `java` con il percorso relativo (`-cp server/classes:server/target/lib/*`): nella riga di comando non c'è né il programma d'avvio né la cartella. Per queste app il launcher cerca un processo
  il cui programma o la cui cartella di lavoro è dentro la cartella dell'app (`/proc/<pid>/exe` e `cwd`), non il testo nella riga di comando (test con un processo vero). Non è stato provato con OpenRefine aperto nel ciclo.
- **Versione.** Dall'etichetta nella pagina e dall'SHA-256 di `webapp/WEB-INF/lib/openrefine-main.jar` installato, uguale a quello dell'archivio scaricato a parte e diverso tra le due versioni. L'etichetta «3.10-SNAPSHOT» della 3.10.1 è quella che l'app dichiara da sola: il launcher legge la versione dal tag della release (3.10.1) e ha riletto 3.10.1 dopo l'aggiornamento.

### textgen

- **Che cos'è qui.** Un'app a finestra (Electron) con un server di chat locale; il pacchetto «portable» CPU è una cartella con il programma `textgen` e `app/`. La finestra ha classe `textgen` ([prima](textgen/previous-window.txt)).
  Il guest è senza rete: la finestra si apre sulla chat, senza modelli caricati. L'app è AGPL-3.0: per la regola 23 di AGENTS.md non ne abbiamo letto il sorgente; descriviamo solo ciò che si vede e ciò che scrive ([scritture.txt](textgen/scritture.txt)).
  Una nota onesta: prima di accorgercene abbiamo letto 15 righe dello script di avvio, e nient'altro del codice.
- **Dove tiene i dati.** Accanto al programma, in `user_data/` (modelli, preset, personaggi, LoRA, log, `settings.yaml`, cache). Sono 14 cartelle dichiarate in `user_folders` con i nomi che l'archivio contiene già (`shipped`):
  l'aggiornamento le porta nella cartella nuova con collegamenti fisici e non le tocca. `user_data/CMD_FLAGS.txt` sta in `keep`: l'utente lo modifica, e il ciclo ne cambia una riga.
  Il ciclo scrive file sintetici in `models/`, `characters/`, `presets/`, `loras/` ([prima](textgen/user-data-before.txt), [prima della rimozione](textgen/user-data-before-remove.txt)): gli SHA-256 sono uguali prima dell'aggiornamento, dopo, e dopo la rimozione ([cosa resta](textgen/left-after-remove.txt)).
  La rimozione toglie il programma e lascia `user_data/`, perché sono dati dell'utente.
- **Aperture.** Senza argomenti, nel guest senza rete. Le catture sono prese quando 3 immagini di fila, a 4 secondi l'una dall'altra, sono uguali: la prima prova, presa troppo presto, mostrava solo «Loading…».
- **Dimensioni.** 321 MB l'archivio; limiti di scompattamento della ricetta: 26.000 voci e 1.150.000.000 byte.

### Cardinal

- **Che cos'è qui.** Un sintetizzatore modulare. L'archivio non ha una cartella in cima: ha i pacchetti plugin (CLAP, LV2, VST2, VST3), il programma `CardinalNative` e `CardinalJACK`, 57.220 voci e 3,17 GB scompattati, senza collegamenti.
  La ricetta li installa tutti (`flat`) e fa partire `CardinalNative`, che è un eseguibile autoestraente: al primo avvio si scompatta in `/tmp/Cardinal` e parte da lì (processo `/tmp/Cardinal/Cardinal`).
  Il launcher lascia nella cartella dell'app anche i plugin, che l'utente può indicare al suo programma musicale: sono 3,07 GB che `CardinalNative` da solo non usa. L'app è GPL-3.0: per la regola 23 di AGENTS.md non ne abbiamo letto il sorgente.
- **Il tag.** `26.02` ha lo zero davanti al mese e semver lo rifiuta: il launcher lo legge come anno e mese (`26.2.0`), solo se sono due cifre, un punto e due cifre (test `cardinal_tags_read_as_year_and_month_and_order_by_date`). Nei log e nel manifest la versione è `26.1.0` e `26.2.0`.
- **Audio.** Senza una scheda audio `CardinalNative` esce subito («Native audio driver was unable to start»). Un computer vero ce l'ha, un container no: il guest di questa prova (`Dockerfile.audio`, `ARCHIVI_AUDIO=1`) avvia PulseAudio con un'uscita muta
  nel suo `/tmp`. È uno strumento di prova; il launcher non lo controlla e non può dire all'utente che manca l'audio.
- **Dove tiene i dati.** Fuori dalla cartella: `~/Documents/Cardinal` (qui solo `SurgeXTRack/default-skin.json`, scritto dal primo avvio) e le patch che l'utente salva ([scritture.txt](cardinal/scritture.txt), [cosa resta](cardinal/left-after-remove.txt)).
  Niente `keep` né `user_folders`: dentro la cartella l'app non scrive nulla. `config/pulse/cookie` nel profilo è del server audio di prova.
- **Versione.** Dalla scritta in alto a destra della finestra e dall'SHA-256 di `CardinalNative` installato, uguale a quello dell'archivio scaricato a parte e diverso tra le due versioni.
  La finestra ha classe `DISTRHO-Cardinal` ([prima](cardinal/previous-window.txt), [dopo](cardinal/current-window.txt)); la voce di menu la usa come `StartupWMClass`.
- **Cattura.** Il contatore dei fotogrammi in alto cambia a ogni immagine, quindi due catture non sono mai uguali: la cattura è la prima non vuota dopo 20 secondi dall'apertura (`ARCHIVI_STABLE=0`).
- **Aggiornamento con l'app aperta.** Non provato: il processo gira da `/tmp/Cardinal/Cardinal`, non dalla cartella dell'app, e il controllo «app in esecuzione» non lo collegherebbe a questa cartella.
- **Tempi.** Installazione 2,5-3,5 minuti, aggiornamento 3-4,5 minuti (6 giri), sulla macchina di prova (carico medio circa 10).

## Non verificate (4 app), con il motivo

Le tre del lotto #139 che il mandato chiedeva di riprovare, più eSearch. Nessuna ricetta accesa per nessuna delle quattro. Prove in [non-verificate/](non-verificate).

| App | Perché | Cosa è stato provato |
|---|---|---|
| Sonic Visualiser 5.0.1 → 5.2.1 | L'AppImage usa il vecchio runtime (`a01f60b`): non conosce `--appimage-extract-and-run` (già provato nel #139: «not yet implemented») e vuole FUSE 2. Su Ubuntu 24.04 desktop `libfuse2t64` non c'è: `apt-get install -s --no-install-recommends ubuntu-desktop-minimal` porta `fuse3` e `libfuse3-3`, non `libfuse2t64`. Il launcher, per un AppImage, non controlla le librerie di sistema. | Solo il controllo dello stock. Non ho dato FUSE al guest (servirebbero `/dev/fuse`, `SYS_ADMIN` e niente `no-new-privileges`): una prova così non direbbe che l'app parte su un Ubuntu desktop appena installato. |
| Nimbalyst 0.83.0 → 0.84.5 | Il pacchetto ha un difetto: al primo avvio il processo principale esce con «Failed to load native module: pty.node … Cannot find module './prebuilds/linux-x64//pty.node'» (modulo `node-pty` assente nell'AppImage). Il #139 vedeva solo «nessuna finestra in 7 minuti e mezzo»; la causa non era la rete lenta. | v0.84.5, 6 minuti, [riprova.txt](non-verificate/nimbalyst/riprova.txt). Non provata la 0.83.0. |
| AnythingLLM 1.19.0 → 1.20.0 | Al primo avvio l'app lancia `curl` per scaricare dal sito di Prisma il motore del suo database (`binaries.prisma.sh`) e, se non riesce, esce con «FATAL createWindow error … curl: not found» senza aprire la finestra. Nel guest mancano `curl` (non è nello stock di Ubuntu 24.04 desktop) e la rete. | v1.19.0, 6 minuti, [riprova.txt](non-verificate/anythingllm/riprova.txt). Non provato con `curl` e rete accesi: servirebbe un guest con rete e `curl`, e il launcher non controlla `curl` per un AppImage, quindi su un computer senza `curl` l'app non mostrerebbe la finestra. |
| eSearch 15.8.0 | Parte solo nella barra di sistema: nel guest ci sono 7 processi dopo 45 secondi ma nessuna finestra visibile (la finestra 1279×799 esiste per il server grafico, non è mappata). Come nel #139. L'app è GPL-3.0: non ne abbiamo letto il sorgente. | Solo la 15.8.0, `.tar.gz` (cartella `eSearch-15.8.0-linux-x64/`, 372 MB, programma `e-search`, `--no-sandbox`). |

Risultato: 5 app verificate su 6 richieste.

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
- `verified-platforms.json`: `filee`, `taskexplorer`, `openrefine` (283 → 286).

## Limiti

- La disposizione è per app, non per versione: se una release futura cambia dove l'app salva i dati (come è successo a Filee tra la 2.4.1 e la 2.5.0)
  serve un ciclo che la confermi prima della ricevuta.
- Codex e GLM non erano utilizzabili: la critica del piano l'ha fatta un agente Claude (`specs/cicli-linux-archivi/critica.md`).
- Ho letto 15 righe dello script di avvio di textgen (AGPL-3.0) prima di accorgermi della regola 23 di AGENTS.md; non ho letto altro codice delle app GPL/AGPL.
- Ciclo su una CPU e su Ubuntu 24.04 (guest Docker, `--network none` nelle aperture).
