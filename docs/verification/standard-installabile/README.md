# Standard da script: «Installa» senza provare app per app (9 dicembre 2026)

## I criteri

Più di 1.000 stelle; ultima release stabile pubblicata da non più di 1.095 giorni (tre anni, decisione di Pampa del
9 dicembre; la soglia sta solo in `tools/standard_installabile.py`); un pacchetto del programma della scheda per quel
sistema e chip; digest SHA-256 pubblicato da GitHub (e uguale a `SHA256SUMS` quando c'è); file che si scarica.

## Conteggi

Il giro notturno aggiorna `counts.json` e `note-catalogo.md` in questa cartella.
I numeri qui sotto descrivono le prove del 9 dicembre.

App con «Installa» (`python3 tools/controllo_automatico.py counts`):

| Sistema | Prima | Dopo |
|---|---:|---:|
| Mac arm64 | 184 | 195 |
| Linux x64 | 351 | 361 |
| Windows x64 | 124 | 243 |

Passano lo standard, tra le non provate:

| Sistema | Passano (365 giorni) | Passano (1.095) | con tasto | senza tasto |
|---|---:|---:|---:|---:|
| Mac arm64 (su 366) | 94 | 104 | 11 | 93 |
| Linux x64 (su 265) | 31 | 32 | 10 | 22 |
| Windows x64 (su 419) | — | 130 | 126 | 4 |

`esiti.json` riporta il risultato per ogni scheda. Su Windows x64 il tasto offre i setup `.exe`,
gli ZIP portatili e gli MSI di ambito verificato. Restano senza tasto ComfyUI e LosslessCut
(`.7z`), Nuclear (tag incompatibile) e Vikunja (vedi sotto).

Le 105 letture Mac (`lettura-mac.json`): nessuna regola 16 (11 col tasto; le altre per versione interna diversa dalla
release, identità di un'altra scheda o prova fatta nel frattempo), consenso senza Apple 41, programma senza `.app`
12, licenza 7, installatore pkg 6, archivio nell'archivio 2, fuori 21.

`senza-app.json`: 162 schede senza un'app da installare, per chi le segna «repo» nel catalogo.

## Windows: cosa vuol dire il tasto

Il launcher verifica tag, file e SHA-256 prima di avviare un pacchetto. Per gli MSI, il controllo
automatico legge anche le proprietà. I nove MSI dell’autore che dichiarano `ALLUSERS=1` ricevono
`scope: machine` e la scheda avvisa che Windows chiederà il consenso per installare o rimuovere.
Vikunja 2.8.0 resta esclusa per il risultato della [prova 7](../formati-mancanti/log/prova7-source-msi-2byte.log).
Si rigenerano i dati con `python3 tools/controllo_automatico.py windows-da-esiti`.

Il launcher verifica la registrazione MSI del codice prodotto in HKLM dopo l’installazione e
la sua scomparsa dopo la rimozione. Il rifiuto di Windows restituisce `permission declined`.
Se la richiesta o l’installer superano il tempo limite, il launcher segnala che l’esito e i
residui sono incerti e lascia all’utente il controllo in Gestione attività e Impostazioni di Windows.

## Cosa legge il lavoro del consenso

In `auto-checked-platforms.json` ogni voce Mac con `rule` porta tag, file, `sha256`, `size`, formato e in `mac` ciò
che si è letto: `bundle_id`, `bundle_name`, `team` (solo se i controlli di Apple passano), `minimum_macos`, `inner`
(DMG dentro lo zip), `program` (programma nudo).

Dal 9 dicembre il launcher ha due regole, consenso senza Apple e licenza, per DMG e zip: Mac passa da 195 a 232 app
con «Installa». Programmi senza `.app`, `.pkg`, archivi tar e archivi annidati non offrono ancora niente. Cinque voci
con una versione interna diversa dalla release (dust3d, mandelbulber, nomacs, notepadnext, openutau) sono uscite dal
dato, e tre con un numero di versione che il launcher non legge (darktable, librecad, opentabletdriver). Uscita anche deskflow (dentro c'è «1.27.0.0»).

## Prove

- Campione contro le pagine delle release: 30 su 30 (`campione.md`).
- Installazione e rimozione vere con il backend del launcher, in un profilo isolato, senza aprire le app: i 10
  AppImage col tasto (Linux, VPS2) e le 11 app Mac col tasto (MacBook Air; 4 ripetute dopo l'unione della #457).
  La prova ha trovato tre difetti corretti qui: pacchetto assente quando GitHub risponde solo con le pagine,
  versione interna diversa dalla release, identità già di un'altra ricetta.
- Non provato dal vivo: la finestra dell'app con il tasto, e il ripiego sulla versione controllata quando il
  progetto ne pubblica una più nuova.

## Da tenere in conto

Un esito vale 30 giorni: dopo non offre niente e l'app installata non si aggiorna a un pacchetto non controllato. Il [giro notturno](../../giri-automatici.md) rilegge le schede cambiate e la domenica rinnova gli esiti del catalogo. Il dato
arriva agli utenti con l'elenco firmato.

## Archivi Linux dal dato (9 dicembre 2026, `f/linux-archivi-dal-dato`)

Il dato firmato porta, per un archivio Linux, la forma della cartella: `archive: {program, flat, deb_root?}` con formato
`TarGzFolder` (come gli archivi con ricevuta: `.tar.gz`, `.zip`, e `.deb` aperto senza root). All'avvio `standard::activate`
costruisce da ogni voce una ricetta con UNA ricevuta (tag, file, lunghezza, hash dell'esito), il programma e la forma dati;
nessun servizio, nessuna chiave, nessuna libreria di sistema; i limiti dell'estrazione vengono dalla lunghezza del file
(12 volte, tra 200 MB e 3 GB; 30.000 voci). Le regole degli archivi sono quelle di `archive_tree` (niente collegamenti
fuori, niente `..`, niente percorsi assoluti, limiti contati, setuid tolto, copia installata intatta se l'archivio è
ostile); in più, ora, nessuna cartella o file installato è scrivibile da gruppo o altri, qualunque modo dica l'archivio.
Una ricetta compilata per quell'id non viene mai sostituita. Un esito scaduto non offre niente ma tiene legata l'app.

`tools/lettura_archivio_linux.py` legge il pacchetto senza estrarlo (hash e lunghezza del dato, forma, programma ELF);
`controllo_automatico.py linux-merge` lo unisce al dato senza rete; `build --linux` fa lo stesso dentro il giro completo.

Tasto acceso su Linux x64: da 361 a 364 (`python3 tools/controllo_automatico.py counts`, prima = 351 provate + 10 AppImage):

| App | Pacchetto | Forma letta |
|---|---|---|
| gui-for-singbox | `GUI.for.SingBox-linux-amd64.zip` (6 MB) | piatto, `GUI.for.SingBox` |
| open-brush | `OpenBrush_Linux_2.32.0.zip` (283 MB, nessun bit di esecuzione nello zip) | una cartella, `OpenBrush` |
| everywhere | `Everywhere-Linux-x64-v0.9.0.deb` (71 MB) | `deb_root` `opt/Everywhere`, `Everywhere` |

Prova vera (`prova-archivi-linux.log`, `crates/native/examples/verify_archivi_dal_dato.rs`, profilo isolato, download del file
controllato, nessuna app aperta, nessuna richiesta all'API di GitHub): installazione, file di avvio eseguibile, nessun
collegamento fuori dalla cartella, cartella non scrivibile da altri, rimozione, un file fuori dalla cartella intatto: 3 su 3.
La prova ha trovato che gli archivi con una cartella (Open Brush) lasciavano la cartella dell'app `0775`: corretto in
`archive_tree` con un test.

Non provato: l'apertura delle tre app (finestra), l'aggiornamento (nessuna seconda versione controllata), un guest pulito.
Open Brush è un gioco Unity: serve una GPU, qui non si è aperto.

Le altre 19 che passano lo standard con un archivio restano senza tasto, per scelta (`LINUX_ARCHIVE_WINDOWED` in
`controllo_automatico.py`): chiedono root o un servizio di sistema (adguard-home, authelia, netbird, opensnitch,
input-remapper, v2raya, utm, arkime, euro-office, etherpad, plakar, syncthing), un database o una porta oltre il loopback
(casdoor, fleetdm, zitadel), il certificato CA di sistema (vibe-kanban), un archivio nell'archivio o `tar.zst` (ollama),
nessun programma ELF (restic-browser) o sono da terminale. Grafana (`deb_root usr/share/grafana`, servizio su 127.0.0.1)
ha la sua ricetta da provare in `docs/verification/cicli-linux-linux-h/ricette-da-provare.rs.txt`; la rimozione a servizio
acceso è l'issue #448.

## Controllo dei candidati e traguardi

`python3 tools/controllo_automatico.py candidati data/importatore/candidati/*.jsonl --cache CARTELLA --out ESITI.json`
legge il JSONL scritto da `tools/app_nuove_trending.py importa` (#584). Le release pubbliche GitHub sono raggruppate in richieste da massimo 100
repository. La cache conserva il giorno UTC e la release completa. Riavviare con la stessa cache
riprende dalle risposte mancanti o scadute. Il checkpoint riusa gli esiti completi del giorno
corrente o precedente se i metadati e la validità della release coincidono. Gli errori di rete
vengono riprovati. Il referto indica file e numero di ogni riga JSONL scartata. Se contiene righe
scartate il comando termina con codice 1 dopo avere scritto gli esiti delle righe valide. I risultati positivi del controllo sono distinti dai pulsanti «Installa» attivi.
Il referto contiene i positivi per sistema in `passes_by_system`. Prima di valutare i pacchetti,
il controllo registra in `excluded` i candidati con segnali di contenuto per adulti nei topic o
nella descrizione GitHub, oppure con un flag esplicito quando presente nei metadati. Il referto
conserva il motivo dell'esclusione, senza riportare il testo della descrizione.
Per i canali senza evidenza verificabile lo script registra il motivo. Per un candidato da store
con un asset GitHub, l’hash importato si usa solo se coincide con il digest pubblicato per quell’URL. Il referto non pubblica schede.

La soglia di 1.000 stelle riguarda i progetti GitHub destinati a Repo. Una scheda con pacchetto che
supera lo standard su un solo sistema, anche se manca ancora la ricetta per offrirlo, resta nel catalogo.
Su Mac si riusa la lettura statica per hash. Il controllo della firma al momento dell’installazione
non individua in anticipo il bundle, l’architettura o il formato richiesto per una ricetta.

Il giro mensile scrive [counts.json](counts.json) con l’unione dei pulsanti attivi sui diversi sistemi
e le voci uniche di `data/repo.json`. Le classificazioni preliminari sono riportate come
`repo_classificati`. Il giro con PR accoda un messaggio alla Regia per ciascun traguardo
attraversato (Installa 1.000, 2.000, 3.000; Repo 5.000, 10.000). Il comando
`python3 packaging/release-notes.py COMMIT --counts-out counts.json` esporta i conteggi dal commit della release. Nel `counts.json` della release `sistemi/*/dopo` conta le ricette del controllo, non le app: il numero di App di ogni sistema è `install`, letto da `installabili.json` dopo aver controllato formato, data (non oltre 30 giorni) e id del catalogo (#677).
