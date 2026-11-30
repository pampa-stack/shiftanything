# Pacchetto della distribuzione con lo stesso nome (#161)

Ticket: pampa-stack/shiftanything#161 (decisione di MAIN del 29 novembre 2026). Base: `f/pro-371-next-verification` (6f6ec5c4).

## Problema

Su Linux il launcher riconosce un pacchetto Debian installato per **nome** (`packages::candidate_names`) e lo scambia per l'app del catalogo: lo mostra installato e, con una versione più nuova, offre «Aggiorna», che esegue `apt-get install --allow-downgrades <file>` e **sostituisce il pacchetto della distribuzione con quello di terzi**. Caso vero: Ubuntu 24.04 ha `input-remapper` 2.0.1-1 (`apt-cache madison input-remapper` sull'AX42: `2.0.1-1` da `archive.ubuntu.com … noble/universe`); il DEB di sezanzeb ha lo stesso nome (2.2.0, 2.2.1).

## Come si riconosce l'origine (decisione)

Il fatto che decide è **se un archivio apt configurato offre proprio la versione installata**. È il dato che apt stesso dà come «disponibile da una sorgente»:

- `apt-cache madison <pacchetto>` «displays available versions of a package in a tabular format» (apt-cache(8)): una riga `pacchetto | versione | sorgente` per ogni versione e archivio. La versione installata di un pacchetto uscito da un archivio compare lì (verificato sull'AX42: `bash | 5.2.21-2ubuntu4 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages`); quella di un `.deb` messo a mano o dal launcher no, perché nessun archivio la offre.
- `apt-cache policy` senza argomenti elenca «Package files»: `/var/lib/dpkg/status` (sempre) e un blocco per ogni indice scaricato da `apt update` (apt-cache(8), «policy»; apt_preferences(5) per le priorità: 100 alle versioni installate, 500 a quelle dei repository). Se c'è solo `/var/lib/dpkg/status`, l'indice è assente o vuoto.

Perché non il campo `Maintainer` né `Origin`: il `Maintainer` è l'indirizzo di chi ha impacchettato, non di chi serve il pacchetto (un `.deb` di terzi può averne uno `@debian.org`, un pacchetto di Debian uno personale); `Origin` sta nel file `Release` dell'archivio, non nel database di dpkg. Scartati.

### Come si decide (nell'ordine; dopo la critica e le indicazioni di MAIN)

Una chiamata per il rilevamento: `apt-cache madison dpkg <pacchetti installati che il catalogo conosce>` (se ne aggiunge una per il proprietario del binario, `owned_install`, quando il nome non è nell'elenco, e una nella guardia prima di `apt-get`). Non si legge `apt-cache policy`: la sua intestazione è tradotta (`Paketdateien:`) e non serve.

1. **Registro del launcher per primo.** `Manifest.system_packages[app]` = nome del pacchetto e **versione grezza di dpkg** (epoca e revisione comprese, letta con `dpkg-query` dopo l'installazione). Se nome e versione coincidono con quelli installati, il pacchetto è suo, anche se un archivio offre la stessa versione. → *gestito.*
2. **Un archivio offre la versione installata** (riga di `madison` con quella versione). → *della distribuzione*: `FromSources { origin: "noble/universe · archive.ubuntu.com" }`.
3. **Canarino.** `madison` deve elencare almeno una versione di `dpkg`, che ogni sistema dpkg ha installato e ogni archivio di distribuzione offre. Se `apt-cache` non risponde (`NoAnswer`) o il canarino non c'è (`NoIndex`: `apt update` mai eseguito, o è rimasto solo l'elenco di un terzo), «nessun archivio offre questo» non prova niente: → *origine sconosciuta*, non lo prende in carico, e lo dice.
4. **Elenchi buoni, nessuna versione del nome in nessun archivio.** → *non è di nessuna sorgente*: gestito come oggi (i DEB di terzi con nome proprio — `clash-verge`, `vibe`, `pdfsam-basic` — non cambiano).
5. **Elenchi buoni, il nome c'è ma non la versione installata.** Se una sorgente elenca **lo stesso numero di versione con un'altra revisione** (`2.0.1-1` installato, `2.0.1-1ubuntu0.1` negli elenchi) è con ogni probabilità il pacchetto del sistema già superato (`SameNumber`): *origine sconosciuta*, **mai adottato**, qualunque release esista (la revisione di Ubuntu ha il numero di una release upstream: senza questa regola l'adozione lo scambierebbe per uno del launcher). Altrimenti (`OtherVersion`): un repository che elenca solo l'ultima versione, o un file messo a mano → *origine sconosciuta*, adottabile (caso 6).
6. **Adozione (richiesta di MAIN).** Un pacchetto del caso 5 la cui versione è quella di una release pubblicata dell'app, che ha un `.deb` che il launcher installerebbe su quel sistema (`pick_asset` per `Deb` sulla lista delle release, quella salvata se ha meno di un'ora, altrimenti chiesta; una ricerca senza esito non si ripete per un'ora salvo controllo premuto), è del launcher: si scrive il registro e si rileva di nuovo. Chi aveva installato col launcher prima del registro continua a ricevere aggiornamenti. Il nome del pacchetto non si legge dal `.deb` della release (non è scaricato al rilevamento): vale il nome con cui `candidate_names` l'ha trovato; al momento dell'installazione la guardia (sotto) legge quello vero con `dpkg-deb -f`.

«Non lo prende in carico» vuol dire tre cose, tutte dette all'utente: nessun «Aggiorna» (stato `Installed`, come un Flatpak di repository), nessun «Installa» sopra, nessuna rimozione (non l'ha messo lui; «Disinstalla…» resta nel menu, spento, con il motivo al passaggio). «Apri» resta.

**Guardia prima di `apt-get`.** Comunque vada il rilevamento (può fallire per un timeout e vedere «non installato»), prima di installare un `.deb` il launcher legge il nome vero con `dpkg-deb -f <file> Package` (se non riesce a leggerlo **non installa**); se quel pacchetto è installato, fa la stessa domanda ad apt (risposta fresca) e rifiuta se non è del launcher, **prima** di chiedere la password. Vale anche per i membri di un'installazione in gruppo (il loro posto nel gruppo si libera).

## Dove

- Rilevamento (`crates/native/src/detect.rs`, Linux): `Snapshot` porta anche la vista di apt (`AptView`: una sola chiamata `apt-cache madison`); la decisione (`packages::decide_origin`) è una funzione pura sul testo del comando, testata su ogni piattaforma. Vale per i pacchetti trovati per nome (`packages::find`) **e** per quelli trovati dal proprietario del binario (`owned_install`).
- Registro: `Manifest` ha una mappa nuova, `system_packages` (id app → nome pacchetto e versione grezza), scritta dopo l'installazione di un `.deb` da parte del launcher (nella stessa coda in cui oggi si scrive `releases` per Windows, e salvata anche quando nient'altro cambia), anche per i membri di un gruppo che sono entrati nonostante l'errore (`landed_despite`), e tolta alla rimozione o quando l'app passa a un altro formato.
- Stato: `Installed` ha un campo nuovo con serde `default`, `left_alone: Option<LeftAlone>` (`FromSources { archive }` | `UnknownOrigin(NoIndex | OtherVersion | NoAnswer)`), e per quei casi `externally_managed` è vero, così `status::status` dà `Installed` e `newer_out_of_reach` tace (come per un Flatpak di repository).
- Rifiuto: `install::managed_elsewhere` ha un ramo per `Deb`/`Rpm` con `left_alone`, per installare **e** per rimuovere; `choose_kinds` non dà nessun formato; il messaggio resta inglese nel backend (canale di controllo).
- Interfaccia (regola 15, 16, 21): sulla scheda e sulla pagina dell'app una riga che dice perché, tradotta (English come chiave, righe nei `*.tsv`), con nome accessibile; il testo completo anche nella descrizione al passaggio.
- Automazione (regola 14): `InventoryEntry.left_alone` (codice: `system_sources`, `origin_unknown`) e `can_remove: false`, così `Remove`/`Update` per agenti sono rifiutati con lo stesso motivo.

## Arch e RPM

- **Arch:** già coperto. `pacman -Q` che trova un pacchetto con lo stesso nome ma non l'id di bundle della release (`is_release_arch_package`) lo lascia a pacman (`pacman_update_hint`, nome del repository dato da `pacman -Si`). I test esistenti di `install.rs` (nomi AUR e di repository che non sono quello della release) lo fissano già; questo lavoro non li cambia e non li ha rifatti per Arch.
- **RPM: limite dichiarato, non risolto.** `rpm` non registra da quale repository viene un pacchetto; lo sa `dnf` (storia in `/var/lib/dnf`) ma la documentazione di dnf che ho letto (command_ref) non elenca i tag di `repoquery` che lo danno, e sull'AX42 non c'è un guest Fedora o openSUSE per misurarlo. Non si mette in produzione una supposizione: l'RPM resta com'è, la PR lo dice, il ticket resta aperto per questa parte. Se `left_alone` è presente su un `Rpm` (oggi mai), il rifiuto vale già.

## Non cambia

Flatpak, AppImage, Windows, macOS; i DEB di terzi del lotto AX42 con nome proprio (caso 4a); chi non ha apt (nessun `dpkg-query`: nessun pacchetto Deb viene letto).

## Quante app toccano (misurato, non supposto)

Delle 215 app del catalogo con un `CraftApp`, **39** hanno un nome che `apt-cache madison` trova in Ubuntu 24.04 (alttab, anki, audacity, blender, calibre, firefox, flameshot, freeplane, frescobaldi, geany, gimp, gnucash, handbrake, kdenlive, keepassxc, krita, ksnip, libreoffice, mumble, musescore, nextcloud-desktop, nomacs, onionshare, openboard, openttd, orca, pdfarranger, pencil2d, rawtherapee, scummvm, shotcut, sigil, solvespace, sonic-visualiser, stellarium, transmission, vlc, vorta, zeal). Oggi, per tutte, il rilevamento per nome le prenderebbe per l'app del catalogo; l'installazione di un `.deb` vi arriva solo dove `pick_asset` ne sceglie uno per Linux (la regola generica `<app>-<v>-linux-x86_64.deb`: oggi `flameshot`, `nomacs`, `pdfarranger` tra quelle che collidono; il lotto AX42 ha nomi propri senza collisioni). Input Remapper non è nel catalogo (la ricetta è stata tolta con #160): la correzione è la condizione per rimetterlo.

## Rischio noto

Un `.deb` installato dal launcher prima di questo lavoro non è nel registro: se il suo nome è in un archivio e la sua versione non è un archivio ma è una release pubblicata con un `.deb`, l'adozione (caso 6) lo riconosce al primo controllo (serve la rete, o la lista salvata); se la lista non c'è o non lo riconosce resta «origine sconosciuta» e il motivo lo dice. Con indice assente, un `.deb` installato a mano e non registrato non si aggiorna dal launcher finché non c'è l'indice: è voluto (non presentare una supposizione come certezza). Un PPA che elenca solo l'ultima versione fa cadere una versione più vecchia nel caso 5 (`OtherVersion`), con un testo che non dice «messo a mano».

**Limite noto (caso 4):** con gli elenchi buoni, un pacchetto di distribuzione che nessun archivio elenca più (componente `universe` spento, pacchetto tolto dopo un aggiornamento di release, `apt update` fallito per un solo repository) è preso per «di nessuna sorgente» e gestito come prima; il canarino `dpkg` non lo vede. Chiedere anche lì il registro o una release nota toglierebbe gli aggiornamenti a chi ha installato col launcher prima del registro e non ha una release in lista: non l'ho fatto, lo scrivo.

**Adozione e budget GitHub:** l'adozione chiede prima la lista salvata e poi GitHub; un controllo dell'intero catalogo in una macchina senza il feed consuma il budget del launcher (60 richieste l'ora) prima che arrivi l'app, e allora l'adozione aspetta il controllo dopo.

## Test

1. `packages.rs`: lettura di `madison` (epoca, spazi di apt), decisione sul testo vero di Ubuntu 24.04 (`input-remapper` 2.0.1-1): della distribuzione; registro prima di `madison` (stessa versione → del launcher; versione o pacchetto diversi nel registro → no); indice assente / solo un terzo / `apt-cache` muto → sconosciuta e mai «della distribuzione», ma il registro vince anche senza risposta; elenchi buoni con nome senza versione → preso; con altre versioni → sconosciuta.
2. `detect.rs`: con `flameshot` 12.1.0-2build2 di Ubuntu installato, `detect` dà `FromSources`, `status` con la release 13.0.0 è `Installed` (con il codice di prima, `UpdateAvailable`: il test fallisce, provato), `managed_elsewhere` rifiuta installazione e rimozione, `choose_kinds` non dà formati; con il registro la stessa macchina dà un pacchetto del launcher che si aggiorna; senza elenchi o senza risposta → `UnknownOrigin`.
3. `install.rs`: la guardia rifiuta il file sopra il pacchetto di sistema (con risposta fresca di apt) e lascia passare un pacchetto del launcher e uno che nessuna sorgente conosce.
4. `backend.rs`: adozione (`is_known_release_copy`): versione che è una release con `.deb` → sì; versione che nessuna release ha, release senza `.deb`, prerelease, `FromSources`, `NoIndex`, `NoAnswer`, altro formato → no. `manifest.rs`: il registro si salva e si rilegge.
5. `core/automation.rs`: un pacchetto lasciato stare si può aprire, non installare, aggiornare, rimuovere. `ui-egui`: la nota nomina l'app e l'origine solo quando apt lo dice; mai «software sources» per un'origine sconosciuta; catalogo tradotto in tutte le lingue complete (test `complete_catalogs_cover_every_ui_literal`).
6. Prova dal vivo nel guest Ubuntu 24.04 dell'AX42: vedi `docs/verification/pacchetto-di-sistema-161/`.
