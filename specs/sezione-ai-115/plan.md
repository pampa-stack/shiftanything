# Piano: sezione AI, passo 1 (#115) · versione 2 dopo la critica

Spec: `spec.md` (stessa cartella). Base: `f/pro-371-next-verification` (ebacb4ac). Ramo `f/sezione-ai-catalogo-115`.

## Come è fatta oggi la pagina (letto il 29 nov, dal codice)

- Le schede sono **scritte nell'HTML** al momento della generazione: `tools/export_tauri_proof.py`
  mette `curated.json` dentro il generatore Doop (`design.APPS`), chiama `design.listing(lingua,
  'all_apps')` e committa `it.html`, `en.html`, `index.html` (5,7 MB ciascuna, 591 card + 591 righe +
  591 modelli di dettaglio). Poi `etichette_tauri.py` sistema i badge del controllo con un agente.
- `catalog.js` è lo script di Doop con 3 correzioni fatte da `native_catalog_script` (asserite, si
  fermano se la forma cambia). Filtri che esistono: ricerca, categoria (barra laterale + select),
  autore (`data-filter="provider"`), livello (`data-catalog-level`), ordinamento (in evidenza,
  nome, stelle, ultima uscita), Preferiti, «Installabili qui». Non esistono: filtro per soglia di
  stelle e per programma.
- `build.rs` ferma la compilazione se gli id delle card/modelli nelle pagine non coincidono con
  `curated.json`; `native.js` (riga 651) lancia un errore se `catalog_snapshot` non coincide con le
  card della griglia.
- `favorites.rs::known`, `catalog_links.rs::allowed` e `main.rs::record_visual_metrics` accettano solo
  id di `curated::apps()`.
- **Mancano su VPS2** `doop_build.py`, `doop_catalogo.py`, `doop_catalogo.js` (hash in
  `media-provenance.json`). Senza, la fase 5 non può rigenerare le pagine. Pampa e la regia li cercano.
- La Classifica è nella vista Kit (`discoveries.js`, dati `classifica.json` del core): una riga per
  software a pagamento con il numero di alternative libere.

## Pezzi, in ordine (ognuno chiude con test verdi)

**A. Dati e script (non servono i file di Doop).**
1. `crates/core/ai-programmi.json`: programmi e pagine ufficiali (verificate il 29 nov, vedi spec).
2. `tools/ai_catalogo.py` + `tools/tests/test_ai_catalogo.py`: `scopri`, `costruisci`, `aggiorna`,
   `check`. Interrogazione GraphQL a lotti di 60 con `gh api graphql`; lettura degli elenchi dal
   blob git (non dall'API «raw», troncata a 512.000 byte); estrazione dei soli link GitHub; tutto ciò
   che arriva da fuori passa da liste di caratteri ammessi. Un'unica funzione `passa_filtro(fatti,
   oggi)` usata da `scopri`, `aggiorna` e `check`, così il test dei confini prova la funzione vera.
3. `crates/core/ai-testi.json`: i testi (4 per voce), scritti da noi sulle voci che passano il
   filtro; per le voci copyleft si parte dalla sola descrizione dell'API.
4. `crates/core/ai.json`: generato da `costruisci`; non si modifica a mano.

**B. Core (Rust).**
5. `crates/core/src/ai_catalog.rs`: struct tipizzate (`serde`), `entries()` con `OnceLock`, `entry(id)`,
   controlli di forma all'avvio nei test (stesse regole di `ai_catalogo.py check`, scritte di nuovo in
   Rust perché il file lo legge anche l'app; il test del core confronta i due esiti sul file vero).
6. (tolto: nessuna Classifica AI in questo passo.) `ai_catalog::entries()` restituisce `Result`; `build.rs`
   ferma la compilazione se `ai.json` non passa i controlli di forma.

**C. App Tauri (Rust).**
7. `favorites::known`, `catalog_links::allowed`, `record_visual_metrics`: accettano anche gli id AI;
   `allowed` per una voce AI ammette solo repo, licenza, pagina delle stelle e pagine ufficiali dei
   programmi di quella voce. Nuovo comando `ai_snapshot` (sola lettura, nessun argomento).
8. `build.rs`: controllo di coincidenza esteso agli id AI (card, riga, modello); le app contano come
   prima.

**D. Pagine e script del frontend (servono i file di Doop). Cancello: i tre file con gli hash di
`media-provenance.json`; se mancano o differiscono si ferma e si chiede alla regia.**
9. `tools/ai_scheda.py`: porta una voce AI nella forma di app che Doop già disegna (`id`, `name`,
   `author`, `level`, `category`, `description{it,en}`, `license`, `repo`, `stars`, `agent`, ...) e
   mette `data-section="ai"` su card, riga, voce della barra laterale e opzioni dei filtri. `export_tauri_proof.py` unisce
   `curated.json` e le voci AI in `design.APPS`; `design.action` per un id AI scrive il tasto
   Installa disattivato con «in arrivo» / «coming soon», senza `data-native-app`.
10. `tools/sezioni_tauri.py` (stile `etichette_tauri.py`, ha anche `--check`): aggiunge i pulsanti
    di sezione nell'intestazione (App · AI, Creator assente), i due select nuovi (stelle, programma) nella barra dei
    filtri esistente, i testi IT/EN. Nessuna regola CSS nuova: solo classi che ci sono (`seg`, `inp`,
    `btn`, `<label><select>` dei filtri).
11. `native_catalog_script` (4 correzioni oggi; questa è la quinta, anche nel ramo `--catalog-only`), asserita come le altre: `matchesScope` considera
    `data-section`, soglia di stelle e programma; le categorie e i conteggi si calcolano nella
    sezione attiva. `native.js`: confronto con `catalog_snapshot` + `ai_snapshot`; `updateCatalogReleases` salta i nodi AI.
12. Dettaglio di una voce AI: due blocchi di testo (principiante / esperto) nello stesso modello di
    scheda; `app-details.js` non cambia (è per le app).
13. (tolto, vedi 6.)

**E. Sentinella e documenti.** La scoperta completa una volta a settimana (data nell'ultima baseline, `tools/ai-baseline.json`), il rinfresco delle voci ogni notte.
14. `aggiorna_release.py`: chiama `ai_catalogo.aggiorna(sola lettura)` e mette in `release-report.json`
    la sezione `ai`; `apri_issue_aggiornamenti.py`: righe AI con campi filtrati. `deploy/` non cambia
    (stesso timer).
15. `docs/sezione-ai.md`: come si rigenera, come si scrivono i testi, dove sono le regole.

**F. Chiusura.** Rigenerare tutto, unire di nuovo la base, rilanciare tutti i test (elenco in spec
criterio 11), prova dal vivo su Xvfb, PR con le catture e le due revisioni.

## Rischi che conosco (da far rompere alla critica)

1. **Le pagine non si possono rigenerare senza i file di Doop.** Se non arrivano, il pezzo D è
   fermo; A, B, C e E si fanno comunque e si provano con test.
2. **I numeri**: misurati, 242 voci (più di 150): tetto a 150 per stelle. Non tutte sono «strumenti
   da installare» (per esempio librerie): la scelta di tipo è editoriale e può escludere una voce,
   con motivo scritto nel rapporto.
3. **Testi**: 4 testi per voce, circa 600 stringhe, scritte da un modello. Rischio di frasi troppo
   vicine alla descrizione di terzi, o di affermazioni non vere sulla voce. Mitigazione: testi
   scritti da descrizione + argomenti dell'API; un controllo automatico che nessuna sequenza di 8
   parole uguale alla descrizione dell'API compaia nel testo; revisione a campione (20 voci) letta
   contro la repo vera.
4. **Peso della pagina**: +25% di card in 3 file da 5,7 MB. Si misura il tempo di caricamento su Xvfb
   prima e dopo.
5. **Il modello «sezione = filtro»** toglie la possibilità di una pagina AI separata più avanti.
   Accettato: Pampa ha chiesto lo stesso design e la stessa logica.
6. **Stelle e commit cambiano ogni giorno**: la sentinella segnala, non aggiorna; `ai.json` può
   restare indietro di giorni. La data `checked_on` è mostrata nella scheda.
7. **Elenchi di terzi che cambiano forma** (README spezzati, link in tabelle): `scopri` fallisce se
   un elenco rende meno del 50% dei link dell'ultima volta (soglia scritta nel rapporto).

## Misura di fattibilità (29 nov, 15:00 UTC, fuori dalla repo)

Vedi `misura.md` (stessa cartella): 242 voci passano il filtro, prime 150 sopra le 3.009 stelle, 21 copyleft.

## Stime (ore di lavoro di un agente, prima della revisione)

A 4 · B 2 · C 2 · D 6 (dopo il cancello) · E 3 · testi: 150 voci × 4 stringhe, scritte a lotti di 25 e
controllate dal test delle 8 parole, 5 · revisione a campione 1 · chiusura e prova dal vivo 3. Totale
circa 26 ore, di cui 6 ferme finché non ci sono i file di Doop.
