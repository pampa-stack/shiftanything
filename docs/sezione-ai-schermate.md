# Le schermate della sezione AI (#115, PR 2)

Seguono `specs/sezioni-nuove/DESIGN.md` (schermate 01 e 03). I dati sono nella PR 1 (`docs/sezione-ai.md`); qui c'è quello che si vede.
Spec, piano e critica: `specs/sezione-ai-schermate-115/`.

## Cosa c'è

- **Barra delle sezioni** (`nav`, nome «Sezioni»): App · AI · Explain · Creator | Prompticraft. App, AI, Explain (#226) e Creator (#212) sono
  attive; Prompticraft si apre e tiene «In arrivo» finché non ha una release firmata (#214, #215). La voce attiva ha `aria-current="page"`, grassetto e linea da 2 px.
  Frecce, Home e Fine spostano il fuoco fra tutte le voci. Sotto 820 px «Collega agente · MCP» diventa «MCP».
- **Sezione AI**: stessa pagina della sezione App, con altri dati. Schede Catalogo e Preferiti; Installati, Starter kit e Classifica sono spente
  («in arrivo»: passi 3 e 4 della #114 e misura della Classifica ancora da decidere). Filtri: segmento Tutto · Repo · MCP · Skill, Categoria (anche la colonna a
  sinistra), Autore, Stelle (oltre 1.000, 5.000, 10.000, 50.000), Livello (Principiante, Intermedio, Esperto; Intermedio compare solo se ci sono voci di quel livello), Programma supportato; Ordina per (Più stelle, Più recenti, Nome).
  Un filtro impostato ha bordo e fondo d'accento, oltre al valore scritto. I bordi dei campi della sezione AI sono `#5f6672` (3:1).
- **Spiegazioni: Principiante | Intermedio | Esperto** (in alto a destra del contenuto): cambia il testo del riquadro che sta al posto dell'anteprima, in tutte le schede
  insieme. Il dettaglio (Vedi scheda) mantiene la descrizione introduttiva e l’approfondimento esperto.
- **Tasto Installa** presente e spento, «Installa · in arrivo»: nessun comando nativo (`data-native-app` manca: `native.js` non lo tocca).
- **Se `ai.json` è rotto o non coincide con la pagina**: la voce AI si spegne (`aria-disabled`) e il motivo resta scritto nella barra di stato.

## Come si rigenerano le pagine

Servono i file di design di Regia (`doop_build.py`, `doop_catalogo.py`, `doop_catalogo.js`; hash in `media-provenance.json`, versione 09dbec27).
Le pagine dipendono dall'ordine dei dizionari: `PYTHONHASHSEED=3`.

```sh
F=apps/shiftanything-tauri-proof/frontend
git checkout origin/main -- $F/it.html $F/en.html $F/index.html $F/catalog.js   # ripartire dal file senza sezioni
PYTHONHASHSEED=3 PYTHONDONTWRITEBYTECODE=1 python3 tools/export_tauri_proof.py <cartella-design> --catalog-only
python3 tools/sezioni_tauri.py            # barra, schede, filtri, spiegazioni e la patch di catalog.js
python3 tools/sezioni_tauri.py --check    # fallisce se una pagina o catalog.js non è aggiornato
```

`export_tauri_proof.py` unisce `curated.json` e le voci AI (`ai_scheda.come_app`, PR 1) e le fa disegnare da Doop con i ritocchi di `ai_pagine.py`
(riquadro di spiegazione, tipo · funzione, etichetta del livello, «Funziona con»). `sezioni_tauri.py` aggiunge il resto; ogni pezzo sta fra
`<!--s:nome-->` e `<!--/s:nome-->`, quindi una seconda passata dà lo stesso risultato. La patch di `catalog.js` porta un'impronta: un file con la patch di un'altra
versione ferma il generatore (si riparte dal file di Doop).

## I dettagli stanno fuori dalle pagine (#704)

I 1756 `<template id="app-detail-…">` non sono più in `it.html`, `en.html` e `index.html` (pesavano 6,7 MB su 17,2): stanno in 16 file per lingua,
`frontend/details/<lingua>-<n>.js`, e `details.js` carica quello giusto alla prima apertura di una scheda. La pagina porta solo l'elenco degli id
(`data-detail-ids`) e un contenitore vuoto. Un file `.js` e non `fetch`: la CSP dell'app non ha `connect-src` per i file.
Il generatore e gli strumenti che riscrivono le pagine (`export_tauri_proof.py`, `etichette_tauri.py`, `sezioni_tauri.py`, `ai_pagine_tasti.py`,
`sposta_schede_repo.py`) leggono la pagina intera con `dettagli_a_parte.leggi` e la scrivono con `dettagli_a_parte.scrivi`, che rifà la separazione:
non cambia niente nei comandi qui sopra. `python3 tools/dettagli_a_parte.py --check` dice se una pagina è rimasta intera.

## Prove

```sh
SHIFT_DOOP_DIR=<cartella-design> python3 -m unittest tools.tests.test_sezioni_tauri tools.tests.test_ai_scheda tools.tests.test_etichette_agente
CHROME_BIN=<chromium> node --test tools/tests/test_sezioni_ai.mjs     # senza Chrome i test sono saltati: non contano come passati
```

Il test nel browser prova, in IT ed EN: la barra (ordine, voci spente, tastiera), ogni filtro contro il calcolo diretto sui dati, due e quattro filtri insieme, Azzera
filtri, ricerca, i tre ordinamenti, le Spiegazioni, i Preferiti, i tasti Installa dopo 3 secondi, contrasto (4,5:1 e 3:1), anello di fuoco da 2 px, finestra a 900,
830 e 819 px, e il file AI rotto.

## Differenze da DESIGN.md (decise e scritte)

- Tre spiegazioni per voce (Principiante, Intermedio, Esperto), in entrambe le lingue (#207). Il livello della voce è indipendente: il filtro accetta `base`, `intermedio` e `avanz`, mostrando Intermedio solo se almeno una voce ha quel livello; le classificazioni editoriali esistenti restano quelle del catalogo.
- Categorie: quelle dei dati (12), non le 11 di DESIGN.
- «Si installa» non c'è: la scheda mostra la licenza finché non c'è l'installazione.
- Segmenti con `aria-pressed`, come il resto della pagina, non `role="tablist"`/`aria-selected`.
- Il bordo da 3:1 e l'anello di fuoco `#e9ff74` valgono per i controlli nuovi e per la sezione AI; la sezione App resta com'è. I 23 token di colore di DESIGN sono un'altra PR.
- Explain (#226) e Creator (#212) sono aperte; Prompticraft si apre e tiene «In arrivo» finché #215 non ha una release firmata. La sezione si chiama «Explain» per decisione di Pampa (29 nov); «Prompticraft» ed «ExplainCraft» sono liberi
  (`docs/feature-names.md`).

## Cosa non c'è ancora

Installa, aggiorna, elimina (passo 2); gli installati (passo 3); Starter kit (passo 4); la Classifica AI; le pagine di Explain e Prompticraft; le voci AI nel tool MCP `search_apps` e nel
catalogo firmato remoto; il launcher egui (nessuna riga nuova nei `*.tsv`: l'interfaccia egui non cambia).
