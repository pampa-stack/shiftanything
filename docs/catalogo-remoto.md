# L'elenco delle app verificate e le schede nuove si aggiornano da soli (#10, #81)

Le versioni dell'app sono uguali su Mac, Linux e Windows. Quali app sono **verificate** per ogni
sistema (`apps/shiftanything-tauri-proof/verified-platforms.json`) e le **schede** delle app
(`crates/core/curated.json`: testi, numeri, link) sono dati firmati che l'app scarica all'avvio, così
una nuova verifica o una scheda nuova arrivano a tutti senza una nuova uscita.

Ci sono due file, nella release `catalogo` di `pampa-stack/shiftanything`:

| File | Chi lo legge | Cosa porta |
|---|---|---|
| `shift-catalog-v1.signed` | la 0.22.0 | solo l'elenco delle verificate (6 KB) |
| `shift-catalog-v2.signed` | dalla 0.23 | l'elenco delle verificate e le schede (circa 1 MB) |

Il v1 si pubblica sempre, uguale a prima: la 0.22.0 non si accorge del v2. L'app nuova scarica solo il v2.

## Cosa fa l'app

1. All'avvio, prima della finestra e con un tetto di 3 secondi di attesa, legge la copia salvata
   (riverificata) e prova a scaricare `shift-catalog-v2.signed` dalla release `catalogo`. Una richiesta, un solo
   salto verso il CDN delle release GitHub. Se il file arriva dopo i 3 secondi (fino a 20) lo verifica e lo salva
   per l'avvio dopo; senza questo, con una linea sotto circa 3 Mbit/s il file da 1 MB non arriverebbe mai.
2. Usa il file valido più nuovo; altrimenti la copia salvata; altrimenti l'elenco incorporato
   (`verified-platforms.json`, le schede di `curated.json` e `catalog-edition.json`). Lo stato vale per tutto il processo.
3. Fonde le schede del file con quelle incorporate (sotto) **prima** di aprire la finestra e prima che qualunque
   parte dell'app legga `curated::apps()`; la pagina riceve le schede nuove e i campi cambiati con
   `initialization_script`. Se `apps()` fosse già stata letta, le schede nuove non si applicano e la barra lo dice.
4. Due avvii nello stesso istante possono scrivere la copia salvata uno dopo l'altro: l'app rilegge la copia subito
   prima di scrivere e non la fa mai tornare indietro per effetto dell'ultimo scrittore, ma una corsa strettissima
   può lasciare per un'esecuzione una sequenza più bassa; l'avvio dopo la ripara (non c'è un blocco sul file).
5. La barra di stato dice la data dell'elenco, quante app verificate per questo sistema, da dove viene
   («scaricato ora», «copia salvata», «incorporato nell'app» con il motivo), quante schede nuove, aggiornate e
   scartate, e avvisa se l'elenco ha più di 30 giorni.

Il file è una riga con la firma Ed25519 in base64, poi i byte firmati (JSON). Campi comuni: `format`,
`sequence` (solo cresce), `date`, `verified_platforms` (sistema → architettura → id), `counts`.
Il v2 (`format` 2) aggiunge `cards` e `card_count`. Campi nuovi si ignorano; un cambio che rompe la lettura ha
un altro nome di file (`-v3`), pubblicato accanto agli altri.

**`sequence` del v2** = `AAAAMMGGnn` (la data e un numero del giorno, 01-99) e dice lo stesso giorno di `date`.
`date` può essere al massimo domani (UTC): chi avesse la chiave non può bloccare l'elenco con un numero enorme,
il file giusto del giorno dopo vince. Con l'orologio del computer indietro di oltre un giorno il file si rifiuta
(«data nel futuro») e si usa la copia o l'incorporato. Le schede del file si applicano solo se la sua `sequence`
è maggiore di quella dell'edizione incorporata; con la stessa si applica soltanto l'elenco delle verificate.

## Le schede nel file (v2)

Il file porta tutte le schede di `curated.json` con **le sole chiavi della scheda** (non `functions`: i dati di
SH*FTER, Kit e Trova app restano incorporati). L'app le confronta con le sue.

**Una scheda che l'app ha già.** Si parte dalla scheda incorporata e si sovrascrivono **solo** questi campi
(`EDITABLE` in `crates/core/src/shift_cards.rs`):

| Campo | Regola |
|---|---|
| `description.it`, `description.en` | testo, 1–400 byte |
| `alternatives` | fino a 6 voci da 1–60 byte, senza doppioni |
| `stars.count`, `stars.date` | conteggio ≤ 10^10, data valida e ≤ domani |
| `release.version`, `release.date`, `release.packages` | versione di testo 1–40; fino a 6 pacchetti con sistema noto e misure ≤ 2^40 |
| `release.source` | uguale all'incorporato oppure `<repo>/releases` o `<repo>/releases/tag/<x>` della repo della scheda (maiuscole ignorate), mai un download |
| `popularity.count`, `popularity.date` | come le stelle |

Un conteggio senza la sua data non sostituisce uno che ce l'ha. Il pulsante principale e la guida di una scheda
nuova non usano mai il suo `website` (vanno alla repo o a una fonte dentro la repo): `native.js` lo sa dal campo `remote`.

Un campo assente o `null` nell'incorporata **resta bloccato**: il file non può aggiungerlo. Un dato con data più
vecchia di quella incorporata non la sostituisce (decide la data, non il conteggio).

Se cambia `id`, `name`, `repo`, `distribution` o `delivery` la scheda viene **scartata col motivo** (la barra dice
quante, `stderr` dice quali e perché) e resta quella incorporata. Ogni altro campo che il file cambia (sito,
immagini, licenza, agente, link delle stelle…) si ignora: la scheda incorporata vince, senza scartare.

**Una scheda nuova** (un id che questa versione non ha) compare in fondo, senza «Installa»:

- id `^[a-z0-9][a-z0-9-]{1,63}$`, mai `__proto__`/`constructor`/…, mai l'id di una ricetta (native, Flathub,
  `former_ids`, catalogo ospitato, il launcher) né di un'altra scheda del file. Una ricetta senza scheda, come
  `materialcraft`, non può essere rubata da una scheda nuova, e nemmeno il suo nome o la sua repo.
- tutti i campi obbligatori; `category` e `level` già esistenti; `delivery` solo `desktop` o `self-hosted`;
  `repo` esattamente `https://github.com/<proprietario>/<repo>` e diversa da ogni altra (maiuscole ignorate);
  `name` e `author` di soli caratteri latini, e il nome (normalizzato NFKC, minuscolo, solo lettere e cifre)
  diverso da ogni altro; il confronto non si lascia ingannare da accenti, lettere simili (`ı`, `ø`, `ł`) né da cifre
  per lettere (`0` per `o`, `1`/`I` per `l`).
- link: `website` libero (host senza `xn--`); `logo`, `screenshots`, `media_source`, `license_url`, `review`,
  `release.source`, `stars.source`, `distribution`, `platform_support`, `agent` solo dentro la repo
  (`github.com/<repo>/…`, `raw.githubusercontent.com/<repo>/…`, `api.github.com/repos/<repo>`), su `flathub.org`
  (distribuzione, popolarità, licenza, piattaforme, release) o `formulae.brew.sh` (distribuzione). Mai l'host del
  `website`, così il «sito ufficiale» di una scheda nuova non diventa il pulsante di download.
- chiavi sconosciute si scartano, non si conservano; l'`agent` passa da `agent_control::validate` e solo su GitHub.
- la pagina scrive «Aggiunta online, non ancora verificata» sulla scheda e nel dettaglio.

**Regole di ogni link che arriva dal file**: `https`, ≤ 300 byte, solo `A-Z a-z 0-9 - . _ ~ : / ? # = & + %`,
`%` solo come `%XX` e mai `%2e`, `%2f`, `%5c`; niente `\`, spazi, utente, porta, indirizzo numerico, segmenti `.`
e `..`, virgola, `;`, `!`, `$`, `(`, `)`, `*`, `[`, `]`, `'` (su Windows i link passano da `explorer.exe`).
L'ultima etichetta dell'host comincia con una lettera: `127.1`, `0x7f.1` o `1.0x2` il browser li legge come indirizzi
numerici e non passano.
**Regole di ogni testo**: niente caratteri di controllo né di inversione del testo, spazi a larghezza zero, U+2028/9.
Il testo non è HTML: la pagina lo scrive con `textContent` e `setAttribute`, mai come markup (`cards.js` non usa
`innerHTML`; un test lo controlla e una prova in Chromium usa testi ostili).

## La versione su cui un'app è stata provata (#385)

`verified-platforms.json` dice **quali** app hanno un ciclo di pacchetto verificato su un sistema, non **su quale versione**.
Lo dice `apps/shiftanything-tauri-proof/verified-versions.json`: stessa forma (sistema → architettura), ma un id → una versione
(la stessa scritta dalla scheda, con o senza `v`), oppure `sconosciuta` quando i referti non la dicono. Il file è dentro l'app,
come l'elenco; il file firmato scaricato porta solo gli id, quindi un id che solo il file firmato verifica non ha riga ed è
«sconosciuto» (non si inventa una versione).

- **Regola (decisione di Pampa, 8 dic 2026, #387)**: la verifica è una progressione, non si ripete a ogni aggiornamento. Un'app verificata
  una volta su un sistema resta contata come verificata, anche quando la scheda passa a una versione più nuova; la versione provata è
  solo un'informazione («verificata sulla 1.2»), mai un «non verificata». Il confronto con la versione della scheda è in
  `crates/core/src/verified_versions.rs` e in `tools/versioni_provate.py`.
- **Dove si vede**: nell'inventario dell'automazione (`verified_proof`: `state` = `current`, `earlier` o `unknown`, e `proven`), nel
  titolo del segno accanto all'app e, nella pagina di dettaglio, in una riga sotto il bottone («Verificata sulla versione X», solo
  quando la scheda ne mostra un'altra). `packaging/release-notes.py` conta tutte le app dell'elenco e aggiunge una riga informativa
  «di cui N provate sulla versione attuale».
- **Chi la scrive**: chi aggiunge un'app a `verified-platforms.json` scrive nello stesso commit la versione su cui il ciclo è
  passato (quella a cui ha aggiornato): `python3 tools/versioni_provate.py set SISTEMA ARCH ID VERSIONE`; `add-zip-app.py` lo fa da sé.
  Se un'app già verificata ripete il ciclo su una versione nuova, lo stesso comando aggiorna la riga. `python3 tools/versioni_provate.py check`
  (e un test del core) falliscono se le due liste elencano app diverse.
- **Le righe di oggi** vengono da `docs/verification/versione-provata-385/derivazione.py`: la versione che la scheda aveva nel commit
  che ha messo l'app nell'elenco, tenuta solo se un referto la nomina con l'app (`derivazione.tsv` dice per ogni riga se la conferma
  è nello stesso commit o in un referto); le altre sono `sconosciuta`. Un ciclo ripetuto più tardi senza toccare l'elenco non è visto:
  quella riga resta ferma alla prima versione finché qualcuno non la aggiorna con `set`.

## Le app che passano il controllo automatico (#208)

Il v2 porta anche `auto_checked` (`apps/shiftanything-tauri-proof/auto-checked-platforms.json`): per le app non
provate che passano lo standard di `tools/standard_installabile.py` (più di 1.000 stelle, release stabile degli
ultimi 1.095 giorni, pacchetto del programma della scheda per quel sistema e chip, digest pubblicato, file che si
scarica) dice tag, nome del file, SHA-256 e formato. È l'unico dato del file che diventa una ricetta
(`crates/core/src/standard.rs`), così un'app entra con una nuova edizione dell'elenco, senza una nuova uscita:

- solo per una **scheda incorporata** nell'app; repository, nome e autore sono quelli della scheda;
- si scarica solo quel file di quella release di quel repository, e solo con quell'hash;
- solo AppImage su Linux x64; DMG o zip su Mac arm64, con una sola app **Developer ID notarizzata** il cui bundle
  id, nome e team stanno nel dato e vengono ricontrollati all'installazione. La firma, sul Mac, si verifica su una copia privata dell'app da cui si
  tolgono solo `com.apple.FinderInfo`, `com.apple.ResourceFork`, i file `._*` che cominciano con il numero magico AppleDouble (`00 05 16 07`) e le cartelle `__MACOSX` (un link non si segue, un `._*` che non è AppleDouble resta) (che la firma non sigilla e che
  `codesign --strict` rifiuta: PhotoCraft 0.24.4, #503): lo stesso passo del launcher prima della verifica, mai altri attributi.
  Windows non ha tasti dal controllo;
- non sostituisce una ricetta compilata di un altro repository né il team di firma di una ricetta compilata;
- l'esito scade dopo 30 giorni (il tasto sparisce); la voce resta e continua a vincolare l'app: quella installata
  si apre e si rimuove, ma non si aggiorna a un tag, file o hash diverso da quello controllato, e lo dice;
- un pacchetto che chiede una regola che il launcher non ha (`rule`: consenso per la firma o per la licenza,
  archivio nell'archivio…) è registrato e non offre niente.

Si rigenera con `python3 tools/controllo_automatico.py build` (letture Mac da `tools/lettura_statica_mac.py`, su un
Mac e senza aprire le app).

## Da dove arrivano le app (decisioni di Pampa del 13 dicembre 2026)

Obiettivo: almeno 2.000-3.000 app con Installa **per ogni sistema** (Mac, Linux e Windows ciascuno), come minimo
da superare verso 10.000; nella sezione Repo tutte le repository che si trovano, oltre 10.000. Tutto da script.

- **Store senza soglia di stelle.** Per le app che arrivano da Homebrew, winget, Scoop, Chocolatey, Flathub e Snap
  non vale la soglia delle 1.000 stelle; vale solo per le schede Repo prese da GitHub.
- **File dal sito del produttore.** Oltre al file della release GitHub del progetto, si accetta il file sul sito
  ufficiale del produttore quando lo store (winget, Homebrew, Chocolatey, Scoop) ne pubblica l'hash.
- **Solo app gratuite.** Licenza gratuita dichiarata: open source o freeware, scritto chiaro sulla scheda.
- **Ogni fonte gratuita va bene** (13:40): store, release, e anche indici aperti come ecosyste.ms (packages, repos,
  liste awesome) e le altre librerie e indici aperti, purché i loro termini non vietino la lettura automatica.
- **Controlli che restano obbligatori.** Hash verificato scaricando in streaming, architettura giusta, versione non
  indietro rispetto allo store, installazione per utente senza elevazione; sul Mac firma Developer ID e
  notarizzazione controllate al momento di installare.
- **Esclusi.** MacUpdate (nessuna API pubblica, termini contrari alla lettura automatica). Contenuti sessuali
  espliciti (nsfw, porno, hentai); le repository di AI senza censura (per esempio strumenti di abliterazione,
  modelli e frontend locali) entrano nella sezione Repo.
- **Testi delle schede** scritti o tradotti solo con i piani a quota già pagati, mai con API a pagamento, mai
  copiati dai README.
- **Nuova versione** del launcher ogni volta che le app con Installa crescono di almeno 100.

Fonte: decisioni di Pampa passate dalla regia (ORCHESTRATORE) a SHIFTANYTHING - MAIN il 13 dicembre 2026,
alle 13:35 e alle 13:40; il piano con i numeri per fonte è nella issue #580.

## Cosa non può fare

- **Non porta altre ricette.** Oltre a quelle sopra, nessuna ricetta, identità Flathub, pacchetto o checksum vengono
  dal file. Un id verificato senza ricetta in questa versione dell'app si ignora (e conta come «richiede una nuova versione»). Un tipo di
  installazione nuovo (come la ricetta NAPS2) richiede ancora una nuova uscita. Tutto ciò che decide
  un'installazione (`Request::validate`, `approved_catalog_identity`, le ricette) legge solo le schede incorporate
  (`curated::bundled()`): una scheda del file non è mai installabile.
- **Non cambia i controlli di installazione**: asset adatto alla piattaforma, checksum, firma del produttore su Mac
  e Windows valgono come prima.
- **Non va indietro**: un file con `sequence` più bassa di quella già vista è rifiutato; con la stessa `sequence`
  solo se i byte sono identici (per il v2 incorporato i byte non sono noti: vale la copia salvata).
- **Non cambia dove punta un link di una scheda esistente** (salvo la pagina delle uscite della sua repo), né il suo
  nome, l'autore, la categoria o le immagini.
- Se il v2 non è pubblicato, è rifiutato o non arriva, l'app nuova usa la copia salvata o l'incorporato (non ripiega
  sul v1): il v2 si pubblica prima dell'uscita dell'app.

Le schede nuove passano regole più strette di quelle incorporate (logo e catture nella repo, repo su GitHub, link
di licenza e recensione nella repo…): oggi 128 delle 591 schede, mandate come nuove a un'app che non le ha, le
passerebbero. Per le altre l'app mostra «scartate» e aspetta la prossima uscita, che le incorpora. Vale per chi
cura il catalogo: una scheda pensata per arrivare dal file deve avere logo e catture nella sua repo.

Una scheda esistente che cambia `release.packages` può togliere un sistema all'elenco: con `platform_scope_complete` la
pagina mostra «Non supportata» per quel sistema. È dello stesso ordine del rischio qui sotto (chi ha la chiave può
anche togliere l'app dall'elenco delle verificate). Due avvii nello stesso istante: chi trova il file di blocco
(`shift-catalog-v2.lock`, ripreso dopo un minuto se resta orfano) non scrive la copia e non aspetta.

**Rischio che resta**: chi ha la chiave privata può dichiarare «verificata» una ricetta già compilata che non ha avuto
il ciclo di prova completo; può scrivere testi ingannevoli su qualunque scheda e aggiungere una scheda nuova con un
`website` a sua scelta (un link secondario: il clic apre il browser di sistema, non scarica né installa). Non può far
installare niente fuori dalle release GitHub del repository di una scheda incorporata; dentro quelle release può,
con il controllo automatico, scegliere il file (AppImage su Linux; su Mac solo un'app notarizzata). Una firma prova chi ha scritto il file, non quando: un server
può servire a lungo un file vecchio (l'app avvisa oltre 30 giorni; per il v2 il giorno nella `sequence` limita i file
dal futuro). Non c'è scadenza firmata né chiave di ricambio nel file: cambiare chiave richiede una nuova uscita dell'app.

Tetti (`crates/core/src/shift_catalog.rs`, `shift_cards.rs`): file 4 MiB, 2.000 id per piattaforma, 2.500 schede,
8 sistemi, 8 architetture, id di 80 caratteri, firma 128 byte. Con le 2.070 schede il v2 pesa circa 3,1 MB: il tetto dei 4 MiB
finisce a circa 2.700 schede, oltre servono un altro formato (`-v3`) o un altro modo di spezzare il file.
Le app con il tetto vecchio (2.000) rifiutano un file con più schede e restano sull'elenco salvato o incorporato: il tetto nuovo vale dalla prima uscita che lo contiene, e l'edizione con più di 2.000 schede si pubblica solo dopo.

## Chiave

Una chiave Ed25519 nuova, solo di Sh*ftAnything (non quella di getartcraft.com). **La chiave di
produzione esiste dal 29 nov 2026**: la privata sta in 1Password (cassaforte Promptica, voce
«Sh*ftAnything — firma catalogo») e la firma la fa la regia sul Pro con `op`; non entra mai nella
repo, nei log o in argv. La pubblica è in `crates/core/assets/shift-catalog-public-key.pem`. Se quel
file torna a non contenere un blocco `-----BEGIN PUBLIC KEY-----`, l'app non scarica niente e usa
l'elenco incorporato (motivo «aggiornamento online non ancora attivo»). Finché la release
`catalogo` non ha il file, l'app mostra «nessun elenco online ancora» e usa quello incorporato.

Se serve una chiave nuova (rotazione, che richiede una nuova uscita dell'app): una volta, su una macchina fidata: la privata passa da un pipe direttamente in
1Password e non tocca mai il disco.

```sh
openssl genpkey -algorithm ED25519 | op document create - --title "Sh*ftAnything firma catalogo" --vault "<cassaforte>"
op document get "Sh*ftAnything firma catalogo" --vault "<cassaforte>" | openssl pkey -pubout   # la pubblica da mettere nel file .pem
```

## Pubblicare un nuovo elenco

**L'edizione si rigenera solo qui, al rilascio (#344).** Una PR che cambia dati o schede (`verified-platforms.json`, `curated.json`, le pagine) **non tocca** `catalog-edition.json`: prima ogni PR di dati lo riscriveva (sequenza e hash) e due PR qualsiasi andavano in conflitto. Per questo `build` senza `--release` non scrive il file, e `check` senza `--release` accetta un'edizione più vecchia dei dati (controlla soltanto che sia ben fatta e che dati e schede siano validi).

Serve `pip install cryptography` (lo script firma con quella). Dalla radice della repo, **su `main` aggiornato**:

```sh
python3 tools/catalogo_remoto.py release --out /tmp/catalogo       # il punto unico: rigenera l'edizione, la controlla (check --release), scrive v1 e v2
git add apps/shiftanything-tauri-proof/catalog-edition.json        # l'edizione va committata (e unita in main, con una PR) PRIMA di firmare
SHIFT_CATALOG_SIGNING_KEY="$(op document get 'Sh*ftAnything firma catalogo' --vault '<cassaforte>')" sh -c '
  python3 tools/catalogo_remoto.py sign --in /tmp/catalogo/shift-catalog-v1.json --out /tmp/catalogo/shift-catalog-v1.signed
  python3 tools/catalogo_remoto.py sign --in /tmp/catalogo/shift-catalog-v2.json --out /tmp/catalogo/shift-catalog-v2.signed'
for f in v1 v2; do python3 tools/catalogo_remoto.py verify --in /tmp/catalogo/shift-catalog-$f.signed --public-key crates/core/assets/shift-catalog-public-key.pem; done
# Si carica solo così: prima controlla che nei file firmati non ci siano percorsi locali né nomi di persona (SHIFT_NOMI_PERSONE obbligatoria), poi chiama gh.
packaging/pubblica-release.sh catalogo /tmp/catalogo/shift-catalog-v1.signed /tmp/catalogo/shift-catalog-v2.signed
```

- `release` fa `build --release` (che scrive `catalog-edition.json`) e subito `check --release`; se l'edizione è cambiata dice di committarla.
  La firma resta qui, al rilascio, e `sign` **non firma** se l'edizione è vecchia rispetto ai dati e alle schede (`check --release`), se
  `catalog-edition.json` ha modifiche non committate, o se non è uguale a quello di `origin/main` (fai `git fetch`: l'edizione si unisce
  prima in main con una PR, poi si firma). Fuori da una repo git i due controlli su git non si possono fare e tacciono.
  Non è solo un comando da ricordare: `packaging/RELEASE.md` ha il passo 1, e `packaging/release-notes.py` (passo 2) e
  `packaging/package-tauri-updater.sh` (passo 4) fermano la release se l'edizione è vecchia.
- `build` rilegge `verified-platforms.json` e le schede, rifiuta id senza scheda, doppioni, chiavi doppie nei JSON e
  oltre i tetti. Se i dati non sono cambiati non alza le `sequence` e produce gli stessi file. Il v1 cambia solo
  quando cambia l'elenco delle verificate: le schede non lo toccano (la 0.22.0 non scarica niente di più). La
  `sequence` del v2 (`AAAAMMGGnn`) sale se cambiano le schede o le piattaforme. **Il file dell'edizione
  (`catalog-edition.json`) va committato prima di firmare**: due file diversi con la stessa `sequence` sarebbero
  rifiutati da chi ha già visto il primo. Poiché la sequenza sale **una volta per rilascio** e non una per PR, i numeri
  saltano: non è un problema, conta solo che crescano.
- `sign` non firma se i conteggi non tornano, se il file non è quello dell'edizione, se le schede non sono quelle di
  `curated.json`, se la data del v2 è dopo domani, se la chiave pubblica nel repo non è ancora configurata o se la
  privata non le corrisponde (tutte le app rifiuterebbero il file).
- Se GitHub cambiasse il dominio del CDN delle release, l'app non scaricherebbe più (motivo mostrato: rete; il log dice «outside GitHub's release CDN»): servirebbe una nuova uscita. Durante `--clobber` il file può rispondere 404 per qualche secondo: l'app usa la copia salvata.
- La release `catalogo` va creata con `--latest=false`: altrimenti diventerebbe la «latest» che
  l'aggiornamento dell'app legge (`latest.json`).
- Il controllo di ogni PR (`python3 tools/catalogo_remoto.py check`, il test `RealDataTests`, il test Rust
  `the_embedded_edition_matches_the_embedded_verified_list`, il passo `vps/edizione`) **non** chiede un'edizione
  nuova a ogni modifica di `verified-platforms.json` o di `curated.json` (le stelle e le uscite cambiano ogni giorno):
  chiede che i dati siano validi e che il file dell'edizione sia ben fatto (sequenza, date, hash di forma giusta).
  Una PR di dati che riscrive `catalog-edition.json` fa solo un conflitto in più.

**All'uscita dell'app** (prima di pubblicare la versione) c'è un controllo che fallisce se l'edizione è vecchia, **solo qui**:

```sh
python3 tools/catalogo_remoto.py check --release
SHIFT_CATALOG_RELEASE=1 python3 -m unittest discover -s tools/tests -p test_catalogo_remoto.py
SHIFT_CATALOG_RELEASE=1 cargo test -p artcraft-launcher-core shift_catalog
```

Il primo dice se l'edizione v1 e v2 coincide con i dati e le schede di adesso; gli altri due rifanno la stessa prova con i test Python e Rust,
che senza `SHIFT_CATALOG_RELEASE=1` controllano solo la forma. Poi pubblicare il v1 e il v2 come sopra **prima** dell'uscita, così chi
aggiorna trova subito il v2. L'app che esce porta l'edizione incorporata di questo momento: per questo dev'essere fresca qui.

## Il feed delle release (#661)

`shift-releases-v1.signed`, nella stessa release `catalogo`, porta le ultime release di tutti i repo che il launcher chiede all'API di GitHub,
così non le chiede uno per uno. Lo scrive `tools/feed_rilasci.py` con lo schema FISSO del commento 7676465600 dell'issue #661
(`schema`, `sequence`, `generated`, `expires`, `latest`, `releases`: owner/repo → release con gli stessi campi dell'API) e con l'aggiunta del MAIN
(stesso issue, 13 dic 18:40 UTC: il campo `latest` e la regola delle release da tenere). Il v1 e il v2 del catalogo non cambiano.

- **Quali repo** (`python3 tools/feed_rilasci.py repos`): le app di `crates/core/catalog.toml`, le ricette `COMMUNITY_RECIPES` di `curated.rs`
  e le schede di `curated.json` che `auto-checked-platforms.json` trasforma in ricetta; il repo chiesto è `release_repository()`
  (godot-builds, nextcloud-releases) e, quando non ha release, il `former_repo`. Fuori:
  le costanti che `crates/native/src/source.rs` importa da `curated` (Blender, Firefox, VLC...: pubblicano altrove) e ogni repo non GitHub. Fuori, con il motivo
  (decisione della Regia, 13 dic 2026): **Termix** e **Magpie**, il cui pacchetto Mac si completa con la misura letta dalla CDN (`complete_termix_package`,
  `complete_magpie_package`) e con filtri propri su tag e asset; **OpenCode**, la cui versione desktop viene dal suo manifest e da un filtro sul tag
  (`opencode_desktop_manifest`, `opencode_desktop_version`); **Ente Auth**, il cui repo è condiviso con altre app e la cui ultima versione si legge da ente.com;
  **`LAUNCHER_REPO`**, che non è un'app dell'elenco: l'auto-aggiornamento del launcher ha il suo percorso (`self_update.rs`). Questi restano chiesti all'API come oggi.
  Se un pezzo non si legge, lo script si ferma (`RIFIUTATO`) invece di indovinare. `per_page` è quello del launcher: 100 per le app con il canale
  Nightly a parte (`SEPARATE_NIGHTLY_CHANNELS`), 30 per le altre.
- **Cosa entra**: senza bozze, con tutti gli asset il cui `browser_download_url` è nella forma che accetta il core, cioè esattamente
  `https://github.com/<repo>/releases/download/<tag>/<nome>` (`%20` per gli spazi del nome; maiuscole del repo comprese), con tag e nome validi
  (`release::valid_tag`, `valid_file_name`) e senza `?`, `#`, `\`, `..`, `%2f` o `%5c`. Gli altri si scartano e si contano (repo rinominati,
  `%2B` al posto di `+`...): il core li scarterebbe comunque. `digest` è quello di GitHub (`sha256:<64 esadecimali>`), altrimenti `null`.
  Il controllo (`check`, `sign`) rifiuta lo stesso un URL non canonico.
- **`latest`** (in cima al file): `{"owner/repo": "<tag>"}` con il tag che risponde `GET /repos/<repo>/releases/latest` (una richiesta in più per repo;
  404: il repo non c'è in `latest`, e il lettore va all'API). La release con quel tag sta sempre nella lista del repo, anche se è vecchia o fuori
  dalla pagina chiesta (si usa la risposta di `releases/latest`).
- **Quali release per repo**: dalla più nuova fino alla terza release «ordinaria» compresa, più la `latest` se è fuori da quell'intervallo, al massimo
  `--max-releases` (predefinito **15**, `latest` compresa). «Ordinaria» è la regola del core, `ordinary_release_allowed` in `crates/core/src/release.rs`:
  non bozza, non prerelease e non una nightly di canale separato (`separate_channel_nightly`: la versione del tag ha una parte `nightly` anche senza il flag).
  Lo script controlla che il testo di quelle funzioni sia ancora quello che riproduce; se è cambiato scrive le prime 15 release invece di indovinare.
  Misure e tetto: il file è sotto i 24 MiB (`MAX_BYTES`), e sopra il generatore non scrive niente: se succede si avvisa il MAIN prima di tagliare.
- **Asset che restano fuori (#671, strada 1)**: quelli che il core non sceglie mai e non legge, cioè i nomi che finiscono per `DROPPED_SUFFIXES`
  in `tools/feed_rilasci.py` (`.sig`, `.blockmap`, `.yml`, `.yaml`, `.zsync`, `.delta`, `.minisig`). Restano i checksum (`SHA256SUMS`, `SHA256SUMS.txt`,
  `checksums.txt`) e le firme `.asc`. La lista non si copia a mano: il test `the_assets_the_feed_drops_are_never_picked_or_read`
  (`crates/core/src/shift_releases.rs`) la legge dal generatore e prova contro il core che nessun suffisso sia un pacchetto, un nome rivisto,
  un checksum o un `.asc`. Il generatore stampa i byte prima e dopo. Il tetto di 24 MiB resta quello della 0.29, scritto nel codice dei client già
  pubblicati: v1 non si alza.
- **`sequence`** = quella del file già pubblicato + 1, dopo aver verificato la firma del precedente con la chiave pubblica del catalogo (letto dall'URL
  pubblico, o da `--previous FILE|URL`). Un 404 sul precedente è un errore: solo la prima pubblicazione, con **`--prima`**, parte da 1 (e `--prima` con un feed
  già online è un errore). Una sequenza precedente che porterebbe la nuova a 2^40 o più ferma tutto. `build` e `pubblica` prendono un `flock`
  (`--lock`, predefinito `feed.lock` in `$XDG_DATA_HOME/shift-feed-rilasci/`, cartella 0700, non in /tmp).
  **`expires`** = `generated` + 7 giorni: dopo, il launcher torna all'API.
- **Non si scrive e non si firma** se le release sono 0 o le richieste fallite superano il 2%: il file precedente resta com'è. Ogni errore di
  sistema (file, lock, programma che non parte) è un `RIFIUTATO` con l'esito, non un'eccezione.
- **`pubblica`** (build, firma, ricontrollo della sequenza online, `pubblica-release.sh`): il programma che carica parte con l'ambiente SENZA la chiave di firma,
  il token del feed e ogni variabile il cui nome contiene `KEY`, `TOKEN`, `SECRET`, `PASSW`, `AUTH`, `CHIAV`, `SEGRET`... (come `fetch_main` con `hidden`);
  restano solo `GH_TOKEN` e `GITHUB_TOKEN`, che `gh` usa per caricare. Un test lo controlla.
- **Login**: `gh api` (predefinito) oppure un token nella variabile d'ambiente `SHIFT_FEED_TOKEN` (`--token-env NOME`), che va solo nell'intestazione
  HTTP: mai in argv, mai in un messaggio o in un log (un test lo controlla).

```sh
python3 tools/feed_rilasci.py build --out /tmp/feed/shift-releases-v1.json     # (--prima solo la prima volta) stampa repo, latest, release, asset, asset senza digest, byte
python3 tools/feed_rilasci.py check --in /tmp/feed/shift-releases-v1.json
# Firma e pubblicazione (le fa il MAIN con op-regia). `sign` non chiede l'edizione del catalogo: il feed ha il suo ciclo.
SHIFT_CATALOG_SIGNING_KEY="$(op document get 'Sh*ftAnything firma catalogo' --vault '<cassaforte>')" \
  python3 tools/catalogo_remoto.py sign --in /tmp/feed/shift-releases-v1.json --out /tmp/feed/shift-releases-v1.signed
python3 tools/catalogo_remoto.py verify --in /tmp/feed/shift-releases-v1.signed --public-key crates/core/assets/shift-catalog-public-key.pem
GH_REPO=pampa-stack/shiftanything packaging/pubblica-release.sh catalogo /tmp/feed/shift-releases-v1.signed
```

`sign` e `verify` ricontrollano lo schema (`feed_rilasci.check_parsed`) e accettano il tetto di 24 MiB solo per questo file (gli altri restano a 16 MiB o 4 MiB).
Per provare con una chiave di prova: `SHIFT_CATALOG_SIGNING_KEY` con una chiave generata e `PUBLIC_KEY` cambiata nei test (vedi `tools/tests/test_feed_rilasci.py`).

## Prova in locale (build di prova)

La feature `catalog-test-endpoint` (solo build di debug: in rilascio il codice non compila, e `build.rs` la rifiuta nel profilo release)
permette un server su 127.0.0.1 e una chiave pubblica da file di prova:

```sh
python3 tools/catalogo_prova_locale.py --out /tmp/prova --serve buono &      # file v2 firmati con una chiave di prova che esiste solo in quell'esecuzione
SHIFT_CATALOG_TEST_BASE=http://127.0.0.1:8099/ SHIFT_CATALOG_TEST_PUBLIC_KEY_FILE=/tmp/prova/prova.pub.pem \
  cargo run -p shiftanything-tauri-proof --features catalog-test-endpoint
```

In un profilo di verifica isolato l'app usa sempre l'elenco incorporato (la barra dice «profilo di prova: nessun download»), tranne con questa feature e con entrambe le variabili impostate (cartella dati del profilo). Il server serve `shift-catalog-v2.signed` firmato con la chiave di prova: tutte le schede vere più una cambiata, una con un campo di identità cambiato (da scartare), una nuova e una nuova con testo ostile. Con una firma rotta
l'app mostra l'elenco incorporato e il motivo. `--stress` cambia le stelle di tutte le schede (misura del tempo di disegno nel caso peggiore).

Il catalogo del launcher egui (getartcraft.com) è un altro file: vedi [hosted-catalog.md](hosted-catalog.md).
