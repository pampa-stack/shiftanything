# Prima barra senza sovrapposizioni — #296

A 900 px il tasto GitHub copriva il tag «In arrivo» di Prompticraft (interfaccia
italiana, sezione AI, finestra 900×1000). La correzione sta in fondo a
`apps/shiftanything-tauri-proof/frontend/proof.css` (regole #296): usa solo regole
di layout già presenti (stessi punti di interruzione, stessi valori di riga e
spazio della barra degli strumenti), niente colori o misure nuove.

- Fino a 960 px i tasti delle statistiche GitHub diventano icone sole (il conteggio
  resta in titolo e `aria-label`, come «Collega agente · MCP» che diventa «MCP»
  sotto gli 820 px): a 900 px la barra resta su una riga da 46 px.
- Se non c'è posto la barra va a capo in ordine — marchio, voci, azioni — e la sua
  riga segue (a 600 px la barra è su due righe, i controlli restano raggiungibili
  da tastiera e le frecce girano fra le cinque voci).

## Catture

Solo la pagina, su Linux, Chromium headless 159.0.8154.6 via Playwright (niente
catture di Mac). Pagine servite in locale, con in testa alle azioni lo stesso
markup che `native.js` inietta nell'app vera e conteggi a regime (`48,2k` stelle,
`301,7k` download: i trattini iniziali sono più stretti e nasconderebbero il
difetto); attesa di `document.fonts.ready`, rete ferma e 1,2 s prima dello scatto.

| File | Lingua | Larghezza | Cosa mostra |
| --- | --- | --- | --- |
| [barra-it-600.png](barra-it-600.png) | it | 600 | barra su due righe, voci e tag separati |
| [barra-it-900.png](barra-it-900.png) | it | 900 | una riga da 46 px, tasti GitHub a icone |
| [barra-it-1200.png](barra-it-1200.png) | it | 1200 | una riga, conteggi visibili |
| [barra-en-600.png](barra-en-600.png) | en | 600 | barra su due righe, «Coming soon» separato |
| [barra-en-900.png](barra-en-900.png) | en | 900 | una riga da 46 px, tasti GitHub a icone |
| [barra-en-1200.png](barra-en-1200.png) | en | 1200 | una riga, conteggi visibili |

Lette una a una prima del commit: nessun controllo copre un nome di sezione o il
tag «In arrivo» in nessuna cattura.

## Controlli

- `CHROME_BIN=<chromium> node --test tools/tests/test_barra_296.mjs` — misura i
  rettangoli dei controlli della prima barra (12 prove: 600/900/1200/1400 px in
  it/en, nota «Cache», tastiera): 12/12 verdi con la correzione; senza la
  correzione falliscono le 6 a 600 e 900 px (su main a 900 px il tag è coperto).
- `CHROME_BIN=<chromium> node --test tools/tests/test_sezioni_highlight.mjs` —
  10/10 verdi con la correzione (riga singola e 46 px a 900/1280/1440).
- `python3 tools/sezioni_tauri.py --check` — `{"stale": []}`.
- `python3 -m unittest` su `test_sezioni_tauri`, `test_sezioni_explain`,
  `test_sezioni_creator`, `test_sezioni_prompticraft`, `test_etichette_assenti` —
  49 prove verdi.
- Nessuna modifica Cargo o Rust: `cargo` non è stato usato.
