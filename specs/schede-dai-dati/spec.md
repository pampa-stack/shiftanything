# Schede dai dati, senza una nuova versione (#81)

Mandato di Pampa (via SHIFTANYTHING - MAIN, 29 nov 2026): le schede nuove arrivano nello stesso
canale firmato dell'elenco delle app verificate (#10, PR #80) e le pagine le disegnano dai dati.
Identità di installazione, repo, distribuzione e link ammessi restano incorporati. Chiave di
produzione: non si usa qui (firma e pubblicazione le fa Pampa dopo l'unione).
Versione 2 della spec, dopo la critica della fase 4: vedi `critica.md`.

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Firma Ed25519, verifica, tetti, `sequence` | `crates/core/src/shift_catalog.rs` (usa `ed25519-dalek`, dalek-cryptography/curve25519-dalek) | 1.218 · 29 nov 2026 · BSD-3-Clause | nostro codice (#80) + dipendenza già nel `Cargo.lock` |
| JSON tipizzato e canonico | `serde`, `serde_json` (serde-rs) | 11.046 / 5.708 · nov 2026 · Apache-2.0/MIT | già in `crates/core` |
| Date | `jiff` (BurntSushi/jiff) | 3.319 · 29 nov 2026 · Unlicense/MIT | già in `crates/core` |
| Normalizzazione dei nomi | `unicode-normalization` | già dipendenza di `core` | `crates/core/Cargo.toml` |
| Download con tetto, un salto, solo CDN GitHub | `Http::get_release_asset` (usa `ureq`, algesten/ureq) | 2.239 · 24 nov 2026 · Apache-2.0 | già in `crates/native` |
| Regole di un `https` breve; regole dell'agente | `valid_url`, `validate` in `crates/core/src/agent_control.rs` | codice nostro | rese riusabili |
| Iniettare dati nella pagina prima degli script | `WebviewWindowBuilder::initialization_script` (tauri-apps/tauri) | 113.250 · 28 nov 2026 · Apache-2.0/MIT | già dipendenza `=2.12.5` |
| Firma nello script | `cryptography` (pyca/cryptography) | 7.865 · 29 nov 2026 · Apache-2.0/BSD | già usata da `tools/catalogo_remoto.py` |
| Disegnare nodi in sicurezza | l'API del browser: `createElement`, `textContent`, `setAttribute` | — | niente libreria. lit-html (lit/lit, 21.901 · 5 nov 2026 · BSD-3-Clause) valutato e scartato: serve un modulo ES e un passo di build che le pagine non hanno, per disegnare una sola scheda. |
| Provare la pagina in un motore vero | Chromium headless (`--dump-dom`) già installato su VPS1 | — | `~/.cache/ms-playwright/chromium_headless_shell-1228` |

Nostro codice nuovo = solo colla: l'elenco dei campi modificabili, le regole sui link e sui testi,
la fusione, il disegno di una scheda nuova, l'aggiornamento sul posto dei campi modificabili.

## Misure di partenza (commit 96b299f)

- `crates/core/curated.json`: 591 schede, 1.286.019 byte. Con i soli campi della scheda (senza
  `functions`, dati di SH*FTER, Kit e Trova app, che restano incorporati): 1.018.127 byte, circa
  1,7 KB a scheda. Tetto del file 4 MiB: stanno circa 2.400 schede.
- Le pagine (`it.html`, `en.html`, `index.html`, 5,8 MB l'una) hanno ogni scheda scritta tre volte:
  in griglia, nella riga della vista elenco e nel modello `<template id="app-detail-…">`.
  Il testo di ricerca `data-search` di ogni scheda = nome, autore, alternative, descrizione it,
  descrizione en, unite da spazio (controllato su tutte le 591).
- Chi legge `curated::apps()`: SH*FTER, Kit, Trova app, Flathub, link, immagini, preferiti, e
  `local_api/server.rs` che legge il file incorporato. L'insieme è un `OnceLock`.
- Ricette native senza scheda incorporata: 1 su 19 (`materialcraft`).
- 0.22.0 legge solo `shift-catalog-v1.signed` (formato 1).

## Cosa fa

1. **File nuovo accanto al v1**: `shift-catalog-v2.signed`, stessa busta (riga di firma Ed25519 +
   JSON), `format` 2. Porta quello che porta il v1 (`verified_platforms`, `counts`) più `cards` e
   `card_count`. Il v1 resta com'è e si pubblica sempre: 0.22.0 non si accorge di niente. L'app
   nuova scarica solo il v2 (una richiesta, 3 secondi) e salva `shift-catalog-v2.signed`.
2. **`sequence` del v2 = `AAAAMMGGnn`** (data e numero del giorno, 00-99), coerente con `date`;
   `date` al massimo domani (UTC). Una chiave rubata non può bloccare l'elenco con un numero
   enorme: il file giusto del giorno dopo vince. Orologio indietro di oltre un giorno → file
   rifiutato («data nel futuro»), si usa la copia o l'incorporato.
3. **Le schede del file si applicano solo se la `sequence` è maggiore di quella dell'edizione
   incorporata** (l'edizione v2 sale a `build`, cioè alla pubblicazione o all'uscita, non a ogni
   PR). Con `sequence` uguale si applica solo l'elenco delle verificate, come nel v1.
4. **Scheda già incorporata**: si parte dalla scheda incorporata e si sovrascrivono **solo** questi
   percorsi (l'elenco scritto dei campi modificabili, nel codice `EDITABLE` e in
   `docs/catalogo-remoto.md`):
   - `description.it`, `description.en`, `alternatives`;
   - `stars.count`, `stars.date`;
   - `release.version`, `release.date`, `release.packages`, `release.source`;
   - `popularity.count`, `popularity.date`.
   Un campo assente o `null` nell'incorporata **resta bloccato** (il file non può aggiungerlo).
   `stars.source`, `popularity.kind/source/page` sono bloccati. `release.source` o è uguale
   all'incorporato o è `<repo>/releases` o `<repo>/releases/tag/<x>` (repo senza distinzione di
   maiuscole). Un dato con data più vecchia di quella incorporata non la sostituisce; decide la data,
   non il conteggio.
5. **Tutto il resto è bloccato**: `id`, `name`, `author`, `repo`, `distribution`, `delivery`,
   `level`, `category`, `license`, `license_url`, `website`, `logo`, `screenshots`, `media_source`,
   `review`, `agent`, `platform_support`, `platform_scope_complete`, `releases`, `edition`,
   `screenshot_credits`. Due livelli:
   - **identità** (`id`, `name`, `repo`, `distribution`, `delivery`): se uno è diverso (assente e `null`
     contano uguali) la scheda del file viene **scartata per intero, col motivo**; l'incorporata resta in
     uso e le altre schede del file si applicano. Un `id` cambiato è una scheda che l'app non ha: si
     giudica come scheda nuova.
   - **gli altri campi bloccati**: se il file ne ha uno diverso (una versione più nuova dell'app può
     averlo cambiato nel catalogo) si ignora il valore del file e vale l'incorporato, senza scartare la
     scheda: i suoi campi modificabili si applicano lo stesso. (Scartare per ogni differenza farebbe
     comparire «scartate» a ogni avvio di un'app un po' vecchia.)
6. **Scheda nuova** (id che questa versione non ha), tutte le regole insieme:
   - id `^[a-z0-9][a-z0-9-]{1,63}$`, mai `__proto__`, `constructor`, `prototype`, `toString`…; mai un id
     di `NATIVE_APPS` (anche `former_ids`), di `flathub::IDS`, di `hosted_catalog` o già del file.
   - Solo le chiavi della scheda (le altre chiavi, anche dentro `review`, `stars`… si scartano e non
     arrivano alla pagina, senza scartare la scheda; `functions` non viaggia); tutti i campi obbligatori; `category`, `level`, `delivery` ∈ valori già esistenti, con `delivery` solo
     `desktop` o `self-hosted` (`web` aprirebbe un sito come pulsante principale).
   - `name` e `author`: solo caratteri latini (ASCII, Latin-1, Latin Extended-A/B) e punteggiatura
     comune; `name` normalizzato (NFKC, minuscolo, solo lettere e cifre) diverso da quello di ogni
     altra scheda. `repo` esattamente `https://github.com/<proprietario>/<repo>`, diversa (senza
     maiuscole) da ogni altra.
   - Link: `website` libero (host senza `xn--`); logo, catture, `media_source`, `license_url`,
     `review`, `release.source`, `stars.source`, `distribution`, `platform_support`, `agent`: solo
     dentro la repo (`github.com/<repo>/…`, `raw.githubusercontent.com/<repo>/…`), su `flathub.org`
     (per `distribution`/`popularity`) o `formulae.brew.sh` (per `distribution`), mai sull'host del
     `website`.
   - `agent`: passa da `agent_control::validate`. `agent`, `stars`, `release` possono mancare.
   - Non è installabile: nessuna ricetta, il file non ne porta. Compare con testi, link, cuore e
     «Vedi scheda»; «Installa» resta spento. Si legge «Aggiunta online, non ancora verificata».
     Il pulsante principale e la guida non usano mai `website`.
   - Immagini: solo i prefissi della sua repo sopra; altrimenti scheda scartata.
7. **Regole di link e di testo** (valgono per ogni link e testo che arriva dal file):
   - Link: `https`, ≤ 300 byte, solo `A-Z a-z 0-9 - . _ ~ : / ? # = & + %`, `%` solo come `%XX`
     e mai `%2e`, `%2f`, `%5c`; niente `\`, spazi, utente (`@`), porta, indirizzo numerico;
     host di lettere, cifre, `-`, `.`, almeno un punto; nessun segmento `.` o `..`;
     niente virgola, `;`, `!`, `$`, `(`, `)`, `*`, `[`, `]`, `'` (su Windows i link passano da `explorer.exe`).
   - Testi: niente caratteri di controllo, niente U+200B–U+200F, U+2028–U+202E, U+2060–U+2069,
     U+FEFF; nessun HTML da interpretare (si scrive come testo).
   - Tetti: `description.*` 1–400 byte; `alternatives` ≤ 6 voci da 1–60; `author` 1–80;
     `name` 1–60; `license` 1–40 (regola di `agent_control`); `screenshots` ≤ 8; `distribution` ≤ 6;
     `platform_support` ≤ 6 chiavi; `review.sources` ≤ 8; `release.packages` ≤ 6; `release.version`
     1–40 caratteri `[A-Za-z0-9._+-]`; `count` ≤ 10^10; dimensioni ≤ 2^40; date valide e ≤ domani;
     schede nel file ≤ 2.000; file ≤ 4 MiB.
8. **Insieme unico**: l'app sceglie l'elenco una volta, prima della finestra, fonde le schede e le
   installa in `curated::apps()` prima del primo uso. Tutto ciò che decide un'installazione
   (`Request::validate`, `approved_catalog_identity`, `has_recipe`, le ricette) legge solo
   `curated::bundled()`, cioè l'incorporato. Se `apps()` fosse già stata letta, le schede nuove non
   si applicano e la barra lo dice. Le schede nuove si aggiungono in fondo, nell'ordine del file.
   `catalog_snapshot` e l'interfaccia automatica (`local_api`) usano lo stesso insieme.
9. **Pagine** (`frontend/cards.js`, sincrono, prima di `catalog.js`): riceve da Rust, con
   `initialization_script`, le schede nuove (complete) e, per le schede già scritte, solo i
   campi modificabili cambiati. Le nuove si disegnano nelle tre viste (scheda, riga, dettaglio)
   con `createElement`/`textContent`/`setAttribute`: niente `innerHTML`, niente dati in `class` o
   `style`, ogni `href` già controllato. Le già scritte si aggiornano sul posto (testo, alternative,
   stelle, ultima uscita, e il `data-search`). Ogni scheda è in un suo `try`: se una fallisce, le
   altre restano e `native.js` toglie dal confronto degli id quelle non disegnate (lo dice nella
   barra), così le installazioni non si fermano. Dopo il disegno `cards.js` passa i nodi nuovi da
   `shiftFormat.localizeCatalog`. È JS scritto a mano come tutto il frontend Tauri: deroga alla
   regola 11 di AGENTS, dichiarata nella PR.
10. **Interfaccia**: la riga dell'elenco dice anche quante schede nuove, cambiate e scartate (il
    primo motivo nel suggerimento).
11. **Download in ritardo**: il download ha 20 secondi nel suo thread; l'avvio ne aspetta 3. Se il
    file arriva dopo, il thread lo verifica con le stesse regole, rilegge la copia salvata e la
    scrive (riscrittura atomica) solo se la `sequence` è maggiore; mai la stessa `sequence` con byte
    diversi. Serve a chi ha una linea lenta: senza, il file da circa 1 MB non arriverebbe mai.
12. **Preferiti**: gli id validi ma sconosciuti si tengono (una scheda online preferita non sparisce
    se il file manca per un avvio); il tetto del file sale da 16 a 64 KiB.
13. **Script** `tools/catalogo_remoto.py`: `build` scrive v1 e v2 (le schede di `curated.json` con
    le sole chiavi della scheda, chiavi doppie rifiutate) e alza la `sequence` del v2 solo se le
    schede o le piattaforme sono cambiate dall'ultima edizione; `sign` firma i due file con gli stessi
    controlli; `check` controlla la forma delle schede senza chiedere una nuova edizione a ogni
    modifica di `curated.json`; `check --release` chiede anche che l'edizione incorporata coincida
    con i dati (da lanciare all'uscita: `docs/catalogo-remoto.md`).

## Cosa il file può e non può fare (da leggere con attenzione)

- **Può** cambiare testi, alternative, stelle, ultima uscita e popolarità di una scheda esistente;
  aggiungere schede nuove (solo da vedere e aprire i loro link ammessi, con il segno «aggiunta
  online»); mettere o togliere app dall'elenco verificate, come il v1.
- **Non può** installare niente di nuovo: nessuna ricetta, nessuna identità Flathub, nessun
  pacchetto, nessun checksum vengono dal file; un id di ricetta già esistente non si può
  riusare. Non può cambiare nome, repo, link di una scheda esistente (salvo la pagina delle uscite
  della sua repo), né immagini.
- **Rischio che resta**: chi ha la chiave privata può scrivere testi ingannevoli e aggiungere una
  scheda nuova con un `website` a sua scelta (link secondario: il clic apre il browser di sistema,
  non scarica né installa). Rotazione della chiave = nuova uscita dell'app, come nel v1. La firma
  non prova la freschezza dentro il giorno; l'avviso «vecchio di N giorni» c'è già.
- Una nuova uscita dell'app serve ancora per: ricette, tipi di installazione, campi nuovi della
  scheda, nuove categorie, nuove etichette tradotte.
- Con il v2 non pubblicato, rifiutato o non scaricato, l'app nuova usa copia salvata o
  incorporato (non ripiega sul v1): si pubblica il v2 prima dell'uscita.

## Criteri di finito (ognuno ha un test che fallisce senza il controllo)

1. Una scheda nuova nel v2 firmato compare in `apps()`, nello snapshot e nelle tre viste, senza una
   nuova versione, e non è installabile (`validate` la rifiuta, anche con repo uguale a una ricetta).
2. Una scheda incorporata che cambia `id`, `name`, `repo`, `distribution` o `delivery` (uno per uno)
   viene scartata col motivo; l'incorporata resta in uso; le altre schede del file si applicano. Gli
   altri campi bloccati non cambiano mai. Un campo assente nell'incorporata non si può aggiungere.
3. Un campo modificabile cambiato si vede; un dato con data più vecchia non sostituisce.
4. Link ostili (`..`, `%2e%2e`, maiuscole della repo, `releases/download`, utente, porta, indirizzo
   numerico, virgola, altro schema, `xn--`) → scheda scartata. `catalog_links::open` apre ancora
   tutti i link incorporati e solo quelli della scheda.
5. Un id di ricetta esistente (`materialcraft`), `__proto__`, un nome già preso, una repo già
   presa, un nome con caratteri non latini → scheda scartata.
6. Testo ostile: nel file → scartato; nelle viste (motore vero): nessun elemento né attributo in
   più, nessun `onerror` attivo, `cards.js` senza `innerHTML`.
7. v2 sotto 4 MiB (lo script rifiuta di scrivere oltre; l'app rifiuta oltre; più di 2.000
   schede → file rifiutato). Misura con le 591 schede: ≈ 1,0 MB.
8. Le regole del v1 valgono anche per il v2 (firma, troncato, `sequence`, `counts`, formato), più:
   `card_count` diverso dal numero reale, `sequence` incoerente con `date`, `date` oltre domani →
   rifiutato; un file di formato 1 non porta schede; un v2 non vale come v1; chiave diversa o
   file rotto → copia salvata o incorporato, col motivo.
9. La 0.22.0 non cambia: il v1 è byte per byte quello di prima (test sul file prodotto) e il nome
   del v2 è diverso.
10. Un download che finisce dopo i 3 secondi viene salvato per l'avvio dopo; due avvii insieme non
    fanno tornare indietro la copia.
11. Una scheda che il disegno non riesce a fare non ferma `native.js` né le installazioni.
12. `cargo xtask wasm` verde; `ui-egui` non cambia; i generatori (`export_tauri_proof.py`
    `--catalog-only` dove si può, `funzioni_catalogo.py`, `catalogo_remoto.py check`) e tutti i test
    sono verdi sul ramo unito alla base.
13. Prova dal vivo (Xvfb, build di prova con `catalog-test-endpoint`, chiave di prova): file
    firmato di prova con una scheda nuova, una cambiata, una scartata e una con testo ostile;
    l'app mostra / non mostra come detto; tempo di disegno misurato (tetto 300 ms); con firma rotta
    torna all'incorporato. Catture lette. macOS e Windows: non provati (scritto nella PR).

## Fuori da questo lavoro

- Firma e pubblicazione con la chiave di produzione (Pampa, dopo l'unione).
- Togliere dalle pagine le schede scritte a mano e disegnare tutte le 591 dai dati («completo»):
  richiede il generatore Doop (sta solo sul Mac di Pampa) e il confronto con le 591 pagine. Il
  disegno di `cards.js` ne è già la prima metà. Lo decide Pampa («Veloce o completo?»).
- Ripiego sul v1, ricette, tipi di installazione nuovi, nuove categorie, etichette tradotte nuove.
- Il launcher egui (usa getartcraft.com e `curated.json` incorporato).
