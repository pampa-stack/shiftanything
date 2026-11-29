# Piano: sezione AI, PR 2, le schermate (#115) · versione 2 dopo la critica

Spec: `spec.md`. Base: `f/pro-371-next-verification`; il ramo contiene già i dati (`f/sezione-ai-catalogo-115`) e la bozza delle schermate.

Ogni pezzo chiude con i suoi test verdi e un commit pushato. Rigenerazione: `PYTHONHASHSEED=3 python3 tools/export_tauri_proof.py
/home/ubuntu/doop-design-09dbec27 --catalog-only`.

1. **Base**: rigenerare le pagine e verificare che il generatore con `PYTHONHASHSEED=3` dà le pagine della bozza (fatto: cambia «Funziona con» e l'ordine di un'opzione). Si riparte sempre dalle pagine e da `catalog.js` della base (`git checkout origin/f/pro-371-next-verification -- <file>`), poi `export_tauri_proof.py --catalog-only` e `sezioni_tauri.py`.
2. **Barra delle sezioni** (`sezioni_tauri.py`, `proof.css`, `catalog.js`): `nav` con 5 voci, voci spente con motivo, tastiera, annuncio. Test nodo e Python.
3. **Schede e filtri della sezione AI** (`sezioni_tauri.py`, `catalog.js`): schede spente, segmento per tipo, selezioni Stelle, Livello, Programma
   supportato, Ordina per della sezione, filtro impostato con bordo e fondo d'accento, bordi da 3:1. Test nodo di ogni filtro contro il calcolo diretto.
4. **Spiegazioni e scheda AI** (`ai_pagine.py`, `sezioni_tauri.py`, `catalog.js`): riquadro di spiegazione al posto dell'anteprima, selettore
   Principiante | Esperto, etichetta del livello, «Funziona con». Test.
5. **`native.js`**: elenco `navigation` solo con le voci visibili (il tetto è 8), testo delle voci in maiuscolo senza perdere i tag «in arrivo», **file AI rotto** (`native.js`): il motivo resta nella barra di stato. Test nodo (c'era già, era rosso: il motivo spariva al primo aggiornamento).
6. **Finestra stretta** (CSS): a 900 px la colonna delle categorie sparisce nella sezione AI, i filtri su 4 colonne, tutte le voci della barra. Cattura e prova.
7. **Rust**: compilare e provare l'app Tauri (`ai_snapshot`, favoriti, collegamenti); fmt, clippy, test.
8. **Prova dal vivo** su Xvfb (IT, EN): script nella cartella di lavoro, catture lette, albero di accessibilità; `docs/verification/sezione-ai-schermate/`.
9. **Chiusura**: unire di nuovo la base, rilanciare generatori e test, PR con le catture e l'esito del confronto dei file dei dati.

## Rischi

1. **Sette lavori sulla stessa macchina con 2 CPU**: compilare l'app Tauri può durare ore. Si lancia subito in sottofondo; i pezzi 2-6 si provano nel browser senza Rust.
2. **L'app Tauri su Linux ha bisogno di WebKitGTK e di Xvfb**: Xvfb non è installato; si scarica in una cartella di lavoro (nessuna modifica del sistema).
3. **`catalog.js` è di Regia con correzioni asserite**: ogni modifica passa da `sezioni_tauri.patch_catalog_js` con asserzioni che si fermano se Doop cambia le righe.
4. **Pagine di 5,7 MB**: ogni attributo in più su 150 card pesa; si misura il peso prima e dopo.
5. **Tre voci della barra spente**: possono sembrare un difetto. La scritta «In arrivo» e il motivo letto dallo screen reader lo dicono.
