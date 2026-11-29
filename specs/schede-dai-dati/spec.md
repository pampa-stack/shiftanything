# Schede dai dati, senza una nuova versione (#81)

Mandato di Pampa (via SHIFTANYTHING - MAIN, 29 nov 2026): le schede nuove arrivano nello stesso
canale firmato dell'elenco delle app verificate (#10, PR #80) e le pagine le disegnano dai dati.
Identità di installazione, repo, distribuzione e link ammessi restano incorporati. Chiave di
produzione: non si usa qui (firma e pubblicazione le fa Pampa dopo l'unione).

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Firma Ed25519, verifica, tetti, `sequence` | `crates/core/src/shift_catalog.rs` (usa `ed25519-dalek`, dalek-cryptography/curve25519-dalek) | 1.218 · 29 nov 2026 · BSD-3-Clause | nostro codice (#80) + dipendenza già nel `Cargo.lock` |
| JSON tipizzato, JSON canonico | `serde`, `serde_json` (serde-rs) | 11.046 / 5.708 · nov 2026 · Apache-2.0/MIT | già in `crates/core` |
| Date | `jiff` (BurntSushi/jiff) | 3.319 · 29 nov 2026 · Unlicense/MIT | già in `crates/core` |
| Download con tetto, un salto, solo CDN GitHub | `Http::get_release_asset` (usa `ureq`, algesten/ureq) | 2.239 · 24 nov 2026 · Apache-2.0 | già in `crates/native` |
| Regole di un `https` breve | `valid_url` in `crates/core/src/agent_control.rs` | codice nostro | stessa funzione, resa pubblica |
| Iniettare dati nella pagina prima degli script | `WebviewWindowBuilder::initialization_script` (tauri-apps/tauri) | 113.250 · 28 nov 2026 · Apache-2.0/MIT | già dipendenza `=2.12.5` |
| Firma nello script | `cryptography` (pyca/cryptography) | 7.865 · 29 nov 2026 · Apache-2.0/BSD | già usata da `tools/catalogo_remoto.py` |
| Modelli HTML che si riempiono con i dati | lit-html (lit/lit) | 21.901 · 5 nov 2026 · BSD-3-Clause | **scartato**: scrive nodi DOM con commenti-segnaposto e vuole un modulo ES; le nostre pagine sono HTML semplice e il confronto con le 591 schede già scritte si fa sulle stringhe. L'escape sono 8 righe (`h`...``) con prova. |

Nostro codice nuovo = solo colla: l'elenco dei campi modificabili, le regole sui link, la fusione,
il disegno delle tre viste (scheda, riga, pagina di dettaglio). Nessuna repo nuova.

## Misure di partenza (commit 96b299f)

- `crates/core/curated.json`: 591 schede, 1.286.019 byte. Solo con i campi della scheda (senza
  `functions`, i dati di SH*FTER/Kit/Trova app, che restano incorporati): 1.018.127 byte, circa 1,7 KB
  a scheda. Tetto del file 4 MiB: stanno circa 2.400 schede; il tetto di sistema è 2.000.
- Le pagine (`it.html`, `en.html`, `index.html`, 5,8 MB l'una) hanno ogni scheda scritta tre volte:
  la scheda in griglia, la riga della vista elenco e il modello `<template id="app-detail-…">`
  del dettaglio. Forme diverse: 27 (scheda), 4 (riga), 62 (dettaglio).
- Chi legge `curated::apps()`: SH*FTER, Kit, Trova app, Flathub, link, immagini, preferiti.
  L'insieme è un `OnceLock`.
- 0.22.0 legge solo `shift-catalog-v1.signed` (formato 1, tetto 4 MiB).

## Cosa fa

1. **Un file nuovo accanto al v1**: `shift-catalog-v2.signed`, stessa busta (riga di firma
   Ed25519 + JSON), `format` 2. Porta quello che porta il v1 (`verified_platforms`, `counts`) più
   `cards` (le schede) e `card_count`. Il v1 resta com'è e si pubblica sempre: 0.22.0 non si
   accorge di niente e non scarica schede che non può leggere. L'app nuova scarica solo il v2
   (una richiesta, 3 secondi), con la sua copia salvata `shift-catalog-v2.signed`.
2. **Campi modificabili da remoto, su una scheda già incorporata** (elenco scritto, nel codice e
   in `docs/catalogo-remoto.md`):
   `description.it`, `description.en`, `alternatives`, `stars` (`count`, `date`, e `source` solo
   dentro la repo della scheda), `release` (`version`, `date`, `packages`, e `source` solo dentro
   la repo della scheda), `popularity` (`count`, `date`; `kind`, `source`, `page` restano uguali).
   Un conteggio o una data più vecchia di quella incorporata non la sostituisce.
3. **Tutto il resto è bloccato**: `id`, `name`, `author`, `repo`, `distribution`, `delivery`,
   `level`, `category`, `license`, `license_url`, `website`, `logo`, `screenshots`, `media_source`,
   `review`, `agent`, `platform_support`, `platform_scope_complete`, `releases`, `edition`,
   `screenshot_credits`. Una scheda incorporata con un solo campo bloccato diverso viene
   **scartata per intero, col motivo** (la versione incorporata resta in uso).
4. **Scheda nuova** (id che questa versione non ha): deve avere tutti i campi obbligatori e passare
   le regole di forma, testo e link (sotto). Non può essere installata: nessuna ricetta, e il file
   non porta ricette. Compare con testi, link, cuore e «Vedi scheda»; «Installa» resta spento.
   Immagini: l'app le chiede solo alle origini già approvate nel codice; se non sono approvate si
   vede la sigla al posto del logo e «Anteprima non disponibile».
5. **Regole sui link**:
   - Ogni URL: `https`, al massimo 300 byte, solo i caratteri di `valid_url`, host fatto di
     lettere, cifre, `-` e `.`, senza utente, senza porta, senza indirizzo numerico.
   - Scheda incorporata: un link modificabile (`stars.source`, `release.source`) o è uguale
     all'incorporato o sta dentro la repo della scheda (`<repo>/…`, al confine di `/`).
   - Scheda nuova: `repo` è esattamente `https://github.com/<proprietario>/<repo>` e non è già di
     un'altra scheda; `website` è un host libero; gli altri link (licenza, release, stelle,
     distribuzione, piattaforme, agente, media) stanno dentro la repo, sull'host del `website`, o su
     `flathub.org`, `formulae.brew.sh`, `api.github.com`.
6. **Testo da remoto mai interpretato come HTML**: il file non contiene HTML; ogni testo è
   controllato (niente caratteri di controllo né di inversione del testo, tetti di lunghezza) e la
   pagina scrive ogni valore passando da una funzione di escape: testo e attributi. Prova con testi
   ostili (`<img onerror>`, `"><script>`, `javascript:`, `&lt;`).
7. **Insieme unico**: l'app sceglie l'elenco una volta, prima della finestra, fonde le schede e le
   installa in `curated::apps()` prima del primo uso. Se `apps()` fosse già stata letta, le schede
   nuove non si applicano e l'interfaccia lo dice (non succede nell'avvio normale: lo prova un test).
   Le schede nuove si aggiungono in fondo, nell'ordine del file.
8. **Pagine**: `frontend/cards.js` (script sincrono, prima di `catalog.js`) riceve le schede
   cambiate o nuove da Rust (`initialization_script`) e le disegna nelle tre viste, sostituendo
   la scheda scritta o aggiungendo quella nuova. Le schede non toccate restano quelle scritte nelle
   pagine. Un test confronta il disegno dai dati con le 591 schede già scritte, in italiano e in
   inglese, nelle tre viste: se la pagina e il disegno divergono, il test fallisce.
9. **Interfaccia**: la riga dell'elenco dice anche quante schede nuove, quante cambiate e quante
   scartate (con il motivo del primo scarto nel suggerimento).
10. **Script** `tools/catalogo_remoto.py`: `build` produce anche `shift-catalog-v2.json` (le schede
    di `curated.json` con i soli campi della scheda); `sign` firma anche il v2 con gli stessi
    controlli; `check` controlla le schede (forma, doppioni, tetti) senza chiedere una nuova
    edizione ogni volta che `curated.json` cambia (altrimenti ogni PR sul catalogo e il
    flusso giornaliero delle uscite litigherebbero sul file dell'edizione). La `sequence` del v2 sale
    solo a `build`, se le schede o le piattaforme sono cambiate dall'ultima edizione registrata.

## Cosa il file può e non può fare (da leggere con attenzione)

- **Può** cambiare testi, alternative, stelle, ultima uscita e popolarità di una scheda esistente;
  aggiungere schede nuove (solo da vedere e aprire i loro link ammessi); togliere o mettere app
  nell'elenco verificate, come il v1.
- **Non può** installare niente di nuovo: nessuna ricetta, nessuna identità Flathub, nessun
  pacchetto, nessun checksum vengono dal file. Una scheda nuova non passa mai `Request::validate`.
- **Non può** cambiare dove punta un link di una scheda esistente fuori dalla sua repo, né il suo
  nome, autore, categoria, immagini.
- **Rischio che resta**: chi ha la chiave privata può scrivere testi falsi (per esempio una
  descrizione ingannevole) e aggiungere una scheda nuova con un link a un sito a sua scelta
  (`website`). Il clic apre il browser di sistema, non scarica né installa. Rotazione della chiave =
  nuova uscita dell'app (come nel v1). La firma non prova la freschezza: l'avviso «vecchio di N
  giorni» c'è già.
- Una nuova uscita dell'app serve ancora per: ricette, tipi di installazione, campi nuovi della
  scheda, nuove categorie, nuove traduzioni di etichette.

## Criteri di finito (ognuno ha un test che fallisce senza il controllo)

1. Una scheda nuova nel v2 firmato compare nell'insieme (`apps()`), nello snapshot e nelle tre
   viste, senza una nuova versione. Non è installabile.
2. Una scheda incorporata che cambia `id`, `name`, `repo` o `distribution` (e ogni altro campo
   bloccato, uno per uno) viene scartata col motivo; la incorporata resta in uso; le altre schede
   del file si applicano.
3. Un campo modificabile cambiato si vede; una data o un conteggio più vecchi non sostituiscono.
4. Link fuori regola (altro schema, utente, porta, indirizzo numerico, fuori repo, host non
   ammesso) → scheda scartata. Un link nuovo non rompe quelli delle schede non toccate:
   `catalog_links::open` apre ancora tutti i link incorporati e solo quelli della scheda.
5. Testo ostile: nel file → scartato (caratteri di controllo/inversione, oltre il tetto);
   nelle viste → mai un elemento o un attributo in più (prova con parser, non con la lettura).
6. Il v2 resta sotto 4 MiB: lo script rifiuta di scrivere oltre, l'app rifiuta oltre, più di 2.000
   schede → file rifiutato. Misura con le 591 schede: ≈ 1,0 MB.
7. Le regole del v1 valgono ancora per il v2 (firma, troncato, `sequence`, `counts`, formato) e
   `card_count` diverso dal numero reale → file rifiutato. Un file di formato 1 con `cards` non
   porta schede (si ignorano) e un v2 non si accetta come v1.
8. Un v2 con una chiave diversa o rotto: l'app usa la copia salvata o l'elenco incorporato (con
   motivo); la 0.22.0 non scarica né legge il v2 (test: nome fisso del file).
9. Un download che finisce dopo i 3 secondi di attesa viene salvato per l'avvio dopo.
10. `cargo xtask wasm` verde (`core` resta senza rete); `ui-egui` e le sue schede non cambiano.
11. Le pagine disegnate dai dati sono uguali alle 591 scritte (3 viste × 2 lingue); i generatori
    (`export_tauri_proof.py` sul `--catalog-only`, `funzioni_catalogo.py`, `catalogo_remoto.py
    check`) e tutti i test sono verdi sul ramo unito alla base.
12. Prova dal vivo (Xvfb, build di prova con `catalog-test-endpoint`, chiave di prova): file
    firmato di prova con una scheda nuova, una cambiata, una scartata e una con testo ostile;
    l'app le mostra / non le mostra come detto; con firma rotta torna all'incorporato. Catture
    lette.

## Fuori da questo lavoro

- Firma e pubblicazione con la chiave di produzione (Pampa, dopo l'unione).
- Togliere dalle pagine le schede scritte a mano (il disegno dai dati le sostituisce già una a
  una; levarle del tutto richiede il generatore Doop, che sta solo sul Mac di Pampa, e un passo
  nel generatore). Resta scelto da Pampa («Veloce o completo?»).
- Ricette, tipi di installazione nuovi, nuove categorie, traduzioni di etichette nuove.
- Il launcher egui (usa getartcraft.com e `curated.json` incorporato).
- Immagini nuove per schede nuove oltre le origini già approvate.
