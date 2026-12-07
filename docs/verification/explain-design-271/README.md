# Sezione Explain sullo stesso design system (#271): verifica visiva

Catture eseguite il 7 dicembre 2026 su Linux x86_64 (VPS1) dentro `Xvfb` (`1440×900` e `900×900`), della sola finestra Chromium sulle pagine generate `apps/shiftanything-tauri-proof/frontend/it.html` ed `en.html`. Nessuna immagine da macOS. Ogni cattura è stata letta prima del commit; la provenienza e gli SHA-256 sono in [media-provenance.json](media-provenance.json).

## Confronto Explain accanto ad AI (1440 px e 900 px, IT ed EN)

| Cattura | Cosa si vede |
|---|---|
| `it-1440-ai.png` | Riferimento sezione AI a 1440 px: barra sezioni 46 px, barra strumenti 46 px (`--color-chrome`), colonna sinistra 214 px, testata `.mhead` con selettore livello a destra, filtri con bordi `--color-control-line`, griglia a 3 colonne `.cell`, barra di stato 26 px. |
| `it-1440-explain-lista.png` | Sezione Explain a 1440 px: stessa barra strumenti (`Spiega`, `Preferiti` e `Cronologia` con `In arrivo`, ricerca `.inp`), stessa colonna sinistra da 214 px con i gruppi di categorie dell'app, testata `.mhead` con selettore `Livello: Base · non tecnico \| Avanzato · tecnico`, barra filtri (`Tutte \| Con FAQ`, `Categorie`, `Ordina per`, `Azzera filtri`) e griglia a 3 colonne con loghi locali, stelle, riassunto dinamico, badge e pulsanti `Apri spiegazione` / `GitHub`. |
| `it-1440-explain-dettaglio-handy.png` | Dettaglio di Handy a 1440 px: toolbar con `Torna all'elenco` e livello attivo, testata `.detail-head` con icona, autore, categoria, stelle e badge, striscia `.detail-facts` a 4 colonne (Fonte, Licenza, Release, Aggiornata), riquadro `Logica` numerato con citazioni monospace, e riquadri `Codice` e `Design system` affiancati sotto la Logica (DESIGN 07). |
| `it-1440-explain-faq-ackee.png` | Parte inferiore del dettaglio di Ackee a 1440 px: riquadro `Domande frequenti` (visibile al livello Base), piede `Fonte` con link al repo, licenza, release, data e nota `Firmata con il catalogo`, e riquadro accentato `ExplainCraft` con icona Tasto E e tasto `Vai a ExplainCraft`. |
| `it-900-ai.png` | Riferimento sezione AI a 900 px: colonna sinistra nascosta, filtri in griglia, schede su 2 colonne, barra sezioni su una riga senza scorrimento laterale. |
| `it-900-explain-lista.png` | Sezione Explain a 900 px: stesso comportamento responsive della sezione AI (colonna sinistra nascosta, filtro `Categorie` visibile in griglia, schede su 2 colonne, barra sezioni e barra strumenti dentro i 900 px senza scorrimento laterale). |
| `it-900-explain-dettaglio-handy.png` | Dettaglio di Handy a 900 px: `.detail-facts` su 2 colonne, `Codice` e `Design system` affiancati sotto `Logica` come da DESIGN.md, nessuno scorrimento laterale. |
| `en-1440-ai.png`, `en-1440-explain-lista.png`, `en-1440-explain-dettaglio-handy.png`, `en-900-ai.png`, `en-900-explain-lista.png`, `en-900-explain-dettaglio-handy.png` | Le stesse schermate di confronto in inglese (`Explain`, `Favorites / History · Coming soon`, `Basic · non-technical / Advanced · technical`, `Open explanation`, `Logic / Code / Design system`, `Back to the list`). |

## Albero di accessibilità (AGENTS 21)

`albero-accessibilita-it.txt` e `albero-accessibilita-en.txt` raccolgono i ruoli, i nomi e gli stati letti da Chromium via `Accessibility.getFullAXTree` con la sezione Explain aperta:
- `navigation "Sezioni"` / `"Sections"` con `Explain` attiva;
- `tablist "Schede di Explain"` / `"Explain tabs"` con `Spiega` (`selected=true`), `Preferiti` e `Cronologia` con `disabled=true` (`aria-disabled="true"`, raggiungibili da tastiera) e `describedby="explain-tab-soon-note"`;
- `searchbox` per la ricerca, `navigation "Categorie"` / `"Categories"` con conteggi live, `group "LIVELLO"` / `"LEVEL"` e `group "Contenuto"` / `"Content"`;
- ogni pulsante `Apri spiegazione · <nome>` / `Open explanation · <name>` comincia con l'etichetta visibile.
