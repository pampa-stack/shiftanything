# Catalogo separato dall'app (#10)

Scelta di Pampa, 28 nov 2026: l'elenco delle app verificate è un dato firmato che l'app scarica da
sola. Le versioni dell'app restano uguali su Mac, Linux e Windows. (Versione 2 della spec, dopo la
critica della fase 4: vedi `critica.md`.)

## Misure di partenza (commit 6b726da)

- `apps/shiftanything-tauri-proof/verified-platforms.json`, incorporato: macOS arm64 169 app, Linux
  x64 282, Windows x64 50 (8.592 byte). Decide `installable` in `session.rs`.
- `crates/core/curated.json`: 591 schede, 1.219.266 byte, incorporato.
- L'app Tauri non scarica niente oggi. Il launcher egui non usa `verified-platforms.json`: fuori da
  questo lavoro.
- Le schede sono scritte nell'HTML a build time (`frontend/*.html`: testi, `href`, catture;
  `build.rs` e `native.js` si fermano se gli id non coincidono). Una scheda nuova o un link cambiato
  in un file remoto non si vedrebbero o romperebbero i link: **le schede restano incorporate**.

## Cosa fa (versione 1 del file)

1. **Un file firmato** `shift-catalog-v1.signed`, asset della release GitHub `catalogo` di
   `pampa-stack/shiftanything` (repo pubblico, controllato). Prima riga: firma Ed25519 in base64,
   sui byte esatti del resto. Resto: JSON con `format` (1), `sequence` (intero che solo cresce),
   `date` (AAAA-MM-GG), `verified_platforms` (sistema → architettura → id) e `counts` (stessa forma,
   il numero di id; è un controllo contro gli errori dello script, non di sicurezza).
   Campi sconosciuti si ignorano: una versione futura può aggiungere campi senza `format` 2, che
   vorrebbe un nuovo nome di file (`-v2`) pubblicato accanto al v1.
2. **Chiave**: nuova, solo di Sh*ftAnything. Nel codice entra solo la pubblica
   (`crates/core/assets/shift-catalog-public-key.pem`). Finché non contiene una chiave valida l'app
   non scarica niente e usa l'elenco incorporato (motivo `key_not_configured`). La privata non è mai
   nel repo, nei log o in argv.
3. **All'avvio**, prima della finestra: legge la copia in cache (riverificata), prova a scaricare il
   file (una richiesta, un solo salto verso il CDN delle release GitHub, 3 secondi in tutto, il
   thread muore col tempo), usa il più nuovo valido. Vale per tutto il processo.
4. **Niente ritorno indietro**: rifiutato un file con `sequence` più bassa di quella in cache **o di
   quella incorporata**; con la stessa `sequence` solo se i byte sono quelli già noti (hash in
   `catalog-edition.json` per l'incorporata, hash della copia per la cache).
5. **Se qualcosa non va** (rete, firma, troncato, oltre il tetto, vecchio, formato nuovo, chiave
   assente) si usa la cache valida, altrimenti l'elenco incorporato, e l'interfaccia lo dice.
6. **Interfaccia**: una riga nella barra di stato: data dell'elenco in uso, quante app verificate
   per questa piattaforma, da dove viene (online, copia salvata, incorporato + motivo it/en), e
   «vecchio di N giorni» oltre 30 giorni.
7. **Tetti** (costanti in core, più un test): file 4 MiB, 2.000 id per piattaforma, 8 sistemi, 8
   architetture per sistema, id di 80 caratteri, firma 128 byte. Lettura in strutture tipizzate.
8. **Script** `tools/catalogo_remoto.py`: dal repo produce il file (e aggiorna
   `catalog-edition.json`), ricontrolla le fonti e **non firma** se qualcosa non torna; firma con la
   chiave letta da una variabile d'ambiente (mai argv). Senza modifiche ai dati non alza la
   `sequence` (ripetibile).

## Cosa il file può e non può fare (da leggere con attenzione)

- **Può** aggiungere o togliere id dall'elenco delle verificate di una piattaforma. L'app lo applica
  solo agli id che hanno una ricetta compilata (stessa regola di `automation::Request::validate`: ricetta nativa, o identità Flathub approvata per la scheda); un id senza ricetta si ignora e
  conta «richiede una nuova versione». Poi valgono ancora, uno per uno, gli stessi controlli di
  oggi: ricetta e asset adatti alla piattaforma (`compatible_asset`), checksum del pacchetto,
  firma del produttore su Mac e Windows.
- **Rischio che resta**: chi ha la chiave privata può dichiarare «verificata» una ricetta compilata
  che non ha mai avuto il ciclo di prova completo. Non può far installare un pacchetto diverso, né
  un'app senza ricetta. La chiave si cambia solo con una nuova uscita dell'app.
- **Non può** cambiare schede, link, identità di installazione, ricette, repository: niente di
  questo è nel file.
- **Non può** provare la freschezza: un server può servire per sempre un file vecchio ma valido
  (la `sequence` protegge solo dai ritorni sotto quella già vista). Per questo l'interfaccia avvisa
  quando l'elenco ha più di 30 giorni.
- Un tipo di installazione nuovo, o una scheda nuova, richiede ancora una nuova uscita.

## Criteri di finito (ognuno ha un test che fallisce senza il controllo)

1. Firma di un'altra chiave, non base64, vuota, o prima riga mancante → rifiutato.
2. File troncato o con un byte cambiato → rifiutato.
3. `sequence` più bassa della cache o dell'incorporata → rifiutato; uguale con byte diversi →
   rifiutato; uguale con gli stessi byte → accettato.
4. Oltre 4 MiB, oltre 2.000 id per piattaforma, troppi sistemi/architetture, id non valido →
   rifiutato (anche letto dalla cache).
5. `counts` diverso dal numero reale di id, `date` non valida, `format` ≠ 1 → rifiutato.
6. Id verificato senza ricetta compilata → ignorato e contato; id con ricetta → aggiunto.
7. Cache manomessa → ignorata; cache valida sopravvive a un file nuovo rotto o più vecchio.
8. Scaricamento: solo l'URL fissato; un solo salto, solo verso `release-assets.githubusercontent.com`;
   oltre il tetto o oltre i 3 secondi → errore.
9. Con più di 3 secondi di rete ferma, l'avvio prosegue con cache/incorporato.
10. Lo script rifiuta di firmare se qualcosa non torna; due esecuzioni senza modifiche danno lo
    stesso file e la stessa `sequence`; `check` fallisce se i dati cambiano senza nuova edizione.
11. `core` resta senza rete e compila per wasm (`cargo xtask wasm`).
12. La feature di prova (`catalog-test-endpoint`) non compila in una build di rilascio.
13. Prova dal vivo (app Tauri su Linux): file firmato di prova servito in locale → l'app mostra data
    e conteggio nuovi; firma rotta → torna all'incorporato e lo dice. Catture lette.

## Fuori da questo lavoro

- Generare la chiave vera e pubblicare il file (Pampa, dopo la 0.22).
- Il launcher egui (usa getartcraft.com).
- Schede (testi, link, catture) aggiornabili da file remoto: richiede un frontend che le disegni da
  dati e un elenco di campi modificabili. Lavoro a parte (da aprire).
