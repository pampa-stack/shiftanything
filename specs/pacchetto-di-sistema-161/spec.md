# Pacchetto della distribuzione con lo stesso nome (#161)

Ticket: pampa-stack/shiftanything#161 (decisione di MAIN del 29 novembre 2026). Base: `f/pro-371-next-verification` (6f6ec5c4).

## Problema

Su Linux il launcher riconosce un pacchetto Debian installato per **nome** (`packages::candidate_names`) e lo scambia per l'app del catalogo: lo mostra installato e, con una versione più nuova, offre «Aggiorna», che esegue `apt-get install --allow-downgrades <file>` e **sostituisce il pacchetto della distribuzione con quello di terzi**. Caso vero: Ubuntu 24.04 ha `input-remapper` 2.0.1-1 (`apt-cache madison input-remapper` sull'AX42: `2.0.1-1` da `archive.ubuntu.com … noble/universe`); il DEB di sezanzeb ha lo stesso nome (2.2.0, 2.2.1).

## Come si riconosce l'origine (decisione)

Il fatto che decide è **se un archivio apt configurato offre proprio la versione installata**. È il dato che apt stesso dà come «disponibile da una sorgente»:

- `apt-cache madison <pacchetto>` «displays available versions of a package in a tabular format» (apt-cache(8)): una riga `pacchetto | versione | sorgente` per ogni versione e archivio. La versione installata di un pacchetto uscito da un archivio compare lì (verificato sull'AX42: `bash | 5.2.21-2ubuntu4 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages`); quella di un `.deb` messo a mano o dal launcher no, perché nessun archivio la offre.
- `apt-cache policy` senza argomenti elenca «Package files»: `/var/lib/dpkg/status` (sempre) e un blocco per ogni indice scaricato da `apt update` (apt-cache(8), «policy»; apt_preferences(5) per le priorità: 100 alle versioni installate, 500 a quelle dei repository). Se c'è solo `/var/lib/dpkg/status`, l'indice è assente o vuoto.

Perché non il campo `Maintainer` né `Origin`: il `Maintainer` è l'indirizzo di chi ha impacchettato, non di chi serve il pacchetto (un `.deb` di terzi può averne uno `@debian.org`, un pacchetto di Debian uno personale); `Origin` sta nel file `Release` dell'archivio, non nel database di dpkg. Scartati.

### Quattro casi, nell'ordine in cui si decidono

1. **Registro del launcher.** Se il launcher ha installato lui questo pacchetto (nome e versione uguali a quelli che ha scritto nel registro dopo l'installazione), è suo, anche se la stessa versione sta pure in un archivio. Il registro viene prima di `madison`. → *il launcher lo gestisce.*
2. **Un archivio offre la versione installata** (`madison` ha una riga con quella versione). → *della distribuzione (o di un repository apt): il launcher non lo prende in carico.*
3. **Indice apt assente** (nessun blocco oltre a `/var/lib/dpkg/status`), o `apt-cache` non risponde. Non si può sapere, e non si finge: → *origine sconosciuta, non lo prende in carico*, e la finestra dice «apt non ha elenchi di pacchetti qui: esegui `apt update`».
4. **Indice presente, nessun archivio offre la versione installata:**
   a. nessuna versione di quel nome è in nessun archivio → il pacchetto non è di nessuna sorgente: *il launcher lo gestisce come oggi* (così i DEB di terzi con nome proprio — `clash-verge`, `vibe`, `pdfsam-basic` — non cambiano);
   b. gli archivi hanno altre versioni dello stesso nome → o è una versione vecchia del sistema (già superata da un aggiornamento di sicurezza) o un file messo a mano: *origine sconosciuta, non lo prende in carico*, con il suo motivo.

«Non lo prende in carico» vuol dire tre cose, tutte dette all'utente: nessun «Aggiorna» (stato `Installed`, come un Flatpak di FlatPark), nessun «Installa» sopra, nessuna rimozione (non l'ha messo lui). «Apri» resta.

## Dove

- Rilevamento (`crates/native/src/detect.rs`, Linux): `Snapshot` porta anche la vista di apt (una sola chiamata `apt-cache madison` per tutti i nomi installati che il catalogo conosce, una `apt-cache policy`); la decisione sta in `packages.rs` come funzione pura sul testo dei comandi, testata su ogni piattaforma.
- Registro: `Manifest` ha una mappa nuova, `system_packages` (id app → nome pacchetto e versione), scritta dopo l'installazione di un `.deb` da parte del launcher (nella stessa coda in cui oggi si scrive `releases` per Windows) e tolta alla rimozione o quando l'app passa a un altro formato.
- Stato: `Installed` ha un campo nuovo con serde `default`, `left_alone: Option<LeftAlone>` (`FromSources { archive }` | `UnknownOrigin(NoIndex | OtherVersion | NoAnswer)`), e per quei casi `externally_managed` è vero, così `status::status` dà `Installed` e `newer_out_of_reach` tace (come per un Flatpak di repository).
- Rifiuto: `install::managed_elsewhere` ha un ramo per `Deb`/`Rpm` con `left_alone`, per installare **e** per rimuovere; il messaggio resta inglese nel backend (canale di controllo).
- Interfaccia (regola 15, 16, 21): sulla scheda e sulla pagina dell'app una riga che dice perché, tradotta (English come chiave, righe nei `*.tsv`), con nome accessibile; il testo completo anche nella descrizione al passaggio.
- Automazione (regola 14): `InventoryEntry.left_alone` (codice: `system_sources`, `origin_unknown`) e `can_remove: false`, così `Remove`/`Update` per agenti sono rifiutati con lo stesso motivo.

## Arch e RPM

- **Arch:** già coperto. `pacman -Q` che trova un pacchetto con lo stesso nome ma non l'id di bundle della release (`is_release_arch_package`) lo lascia a pacman (`pacman_update_hint`, nome del repository dato da `pacman -Si`). Il lavoro aggiunge solo il test che lo fissa per un pacchetto di repository con lo stesso nome dell'app (`input-remapper`, nome del catalogo): non ho verificato se Arch lo ha nei suoi repository, il test usa il nome come caso di collisione.
- **RPM: limite dichiarato, non risolto.** `rpm` non registra da quale repository viene un pacchetto; lo sa `dnf` (storia in `/var/lib/dnf`) ma la documentazione di dnf che ho letto (command_ref) non elenca i tag di `repoquery` che lo danno, e sull'AX42 non c'è un guest Fedora o openSUSE per misurarlo. Non si mette in produzione una supposizione: l'RPM resta com'è, la PR lo dice, il ticket resta aperto per questa parte. Se `left_alone` è presente su un `Rpm` (oggi mai), il rifiuto vale già.

## Non cambia

Flatpak, AppImage, Windows, macOS; i DEB di terzi del lotto AX42 con nome proprio (caso 4a); chi non ha apt (nessun `dpkg-query`: nessun pacchetto Deb viene letto).

## Rischio noto

Con indice assente (macchina senza rete che non ha mai fatto `apt update`) un `.deb` installato a mano e non registrato dal launcher non si aggiorna più dal launcher finché non c'è l'indice; è la scelta voluta (non presentare una supposizione come certezza). Un `.deb` installato dal launcher prima di questo lavoro non è nel registro: se il suo nome è in un archivio (oggi solo `input-remapper`, fuori dal lotto) cade nel caso 4b.

## Test

1. Funzione di decisione, sul testo vero di `madison`/`policy` di Ubuntu 24.04: i quattro casi, più il registro prima di `madison` (stessa versione in archivio e nel registro → del launcher; stesso nome e versione diversa nel registro → no).
2. Indice assente e `apt-cache` che non risponde → origine sconosciuta, mai «della distribuzione».
3. Con il pacchetto di Ubuntu installato (2.0.1-1) e un DEB di terzi più nuovo (2.2.1): `install_plan` rifiuta installazione, aggiornamento e rimozione; `status` è `Installed`; fallisce senza la correzione (oggi `UpdateAvailable`).
4. `left_alone` nell'inventario per agenti e `Remove`/`Update` rifiutati.
5. UI: la riga col motivo c'è e ha il nome accessibile; scompare per un pacchetto del launcher.
6. Prova dal vivo nel guest Ubuntu 24.04 dell'AX42: vedi `docs/verification/pacchetto-di-sistema-161/`.
