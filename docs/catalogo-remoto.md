# L'elenco delle app verificate si aggiorna da solo (#10)

Le versioni dell'app sono uguali su Mac, Linux e Windows. Quali app sono **verificate** per ogni
sistema (`apps/shiftanything-tauri-proof/verified-platforms.json`) è un dato firmato che l'app
scarica all'avvio, così una nuova verifica arriva a tutti senza una nuova uscita.

## Cosa fa l'app

1. All'avvio, prima della finestra e con un tetto di 3 secondi in tutto, legge la copia salvata
   (riverificata) e prova a scaricare `shift-catalog-v1.signed` dalla release `catalogo` di
   `pampa-stack/shiftanything`. Una richiesta, un solo salto verso il CDN delle release GitHub.
2. Usa il file valido più nuovo; altrimenti la copia salvata; altrimenti l'elenco incorporato
   (`verified-platforms.json` + `catalog-edition.json`). Lo stato vale per tutto il processo.
3. Due avvii nello stesso istante possono scrivere la copia salvata uno dopo l'altro: l'app rilegge la copia subito prima di scrivere e non la fa mai tornare indietro per effetto dell'ultimo scrittore, ma una corsa strettissima può lasciare per un'esecuzione una sequenza più bassa; l'avvio dopo la ripara (non c'è un blocco sul file).
4. La barra di stato dice la data dell'elenco, quante app verificate per questo sistema e da dove
   viene («scaricato ora», «copia salvata», «incorporato nell'app» con il motivo), e avvisa se
   l'elenco ha più di 30 giorni.

Il file è una riga con la firma Ed25519 in base64, poi i byte firmati (JSON):
`format` (1), `sequence` (solo cresce), `date`, `verified_platforms` (sistema → architettura → id),
`counts`. Campi nuovi si ignorano; un cambio che rompe la lettura ha un altro nome di file (`-v2`),
pubblicato accanto al v1.

## Cosa non può fare

- **Non porta schede.** Testi, link, catture e identità di installazione restano incorporati
  (le schede sono scritte nelle pagine al momento della build). Schede aggiornabili da file
  richiedono pagine che le disegnano da dati: lavoro a parte.
- **Non porta ricette.** Un id verificato senza ricetta in questa versione dell'app si ignora (e
  conta come «richiede una nuova versione»). Un tipo di installazione nuovo (come la ricetta NAPS2)
  richiede ancora una nuova uscita.
- **Non cambia i controlli di installazione**: asset adatto alla piattaforma, checksum, firma del
  produttore su Mac e Windows valgono come prima.
- **Non va indietro**: un file con `sequence` più bassa di quella già vista (copia salvata o elenco
  incorporato) è rifiutato; con la stessa `sequence` solo se i byte sono identici.

**Rischio che resta**: chi ha la chiave privata può dichiarare «verificata» una ricetta già
compilata che non ha avuto il ciclo di prova completo. Non può far installare un pacchetto diverso
né un'app senza ricetta. Una firma prova chi ha scritto il file, non quando: un server può servire
a lungo un file vecchio (l'app avvisa oltre 30 giorni). Non c'è scadenza firmata né chiave di
ricambio nel file: cambiare chiave richiede una nuova uscita dell'app.

Tetti (`crates/core/src/shift_catalog.rs`): file 4 MiB, 2.000 id per piattaforma, 8 sistemi, 8
architetture, id di 80 caratteri, firma 128 byte.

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

Serve `pip install cryptography` (lo script firma con quella). Dalla radice della repo:

```sh
python3 tools/catalogo_remoto.py build --out /tmp/catalogo
SHIFT_CATALOG_SIGNING_KEY="$(op document get 'Sh*ftAnything firma catalogo' --vault '<cassaforte>')" \
  python3 tools/catalogo_remoto.py sign --in /tmp/catalogo/shift-catalog-v1.json --out /tmp/catalogo/shift-catalog-v1.signed
python3 tools/catalogo_remoto.py verify --in /tmp/catalogo/shift-catalog-v1.signed --public-key crates/core/assets/shift-catalog-public-key.pem
gh release view catalogo >/dev/null 2>&1 || gh release create catalogo --latest=false --title "Elenco delle app verificate" --notes "File firmato letto dall'app all'avvio. Non è una versione."
gh release upload catalogo /tmp/catalogo/shift-catalog-v1.signed --clobber
```

- `build` rilegge `verified-platforms.json` e le schede, rifiuta id senza scheda, doppioni e
  oltre i tetti. Se i dati non sono cambiati non alza la `sequence` e produce lo stesso file.
  Se sono cambiati scrive la nuova edizione in `catalog-edition.json`: **va committato**, perché
  l'app porta con sé l'ultima edizione e rifiuta file più vecchi.
- `sign` non firma se i conteggi non tornano, se il file non è quello dell'edizione, se la chiave
  pubblica nel repo non è ancora configurata o se la privata non le corrisponde (tutte le app
  rifiuterebbero il file).
- Se GitHub cambiasse il dominio del CDN delle release, l'app non scaricherebbe più (motivo mostrato: rete; il log dice «outside GitHub's release CDN»): servirebbe una nuova uscita. Durante `--clobber` il file può rispondere 404 per qualche secondo: l'app usa la copia salvata.
- La release `catalogo` va creata con `--latest=false`: altrimenti diventerebbe la «latest» che
  l'aggiornamento dell'app legge (`latest.json`).
- `python3 tools/catalogo_remoto.py check` (e il test `RealDataTests`) fallisce se
  `verified-platforms.json` cambia senza `build`.

## Prova in locale (build di prova)

La feature `catalog-test-endpoint` (solo build di debug: in rilascio il codice non compila, e `build.rs` la rifiuta nel profilo release)
permette un server su 127.0.0.1 e una chiave pubblica da file di prova:

```sh
SHIFT_CATALOG_TEST_BASE=http://127.0.0.1:8099/ SHIFT_CATALOG_TEST_PUBLIC_KEY_FILE=/percorso/prova.pub.pem \
  cargo run -p shiftanything-tauri-proof --features catalog-test-endpoint
```

In un profilo di verifica isolato l'app usa sempre l'elenco incorporato (la barra dice «profilo di prova: nessun download»), tranne con questa feature e con entrambe le variabili impostate (cartella dati del profilo). Il server serve `shift-catalog-v1.signed` firmato con la chiave di prova. Con una firma rotta
l'app mostra l'elenco incorporato e il motivo.

Il catalogo del launcher egui (getartcraft.com) è un altro file: vedi [hosted-catalog.md](hosted-catalog.md).
