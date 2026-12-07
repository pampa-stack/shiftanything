# Sezione Creator (#212): prova Linux (Xvfb)

Catture eseguite il 7 dic 2026 su Linux x86_64 (VPS1) dentro `Xvfb` senza gestore di finestre, della sola finestra (`xwd` + `tools/xwd_a_png.py`, nessun metadato, nessuna immagine fatta su Mac), sulle pagine generate da `tools/sezioni_tauri.py` (`it.html`, `en.html`) con i dati pubblici di `crates/core/creator.json` (100 creator, inclusi gli 11 creator italiani verificati sull'AI secondo la decisione di Pampa).

Ogni cattura è stata letta prima del commit e verificata con `tools/controllo_catture.py`.

| Cattura | Misura | Cosa si vede |
|---|---|---|
| `it-1-creator-1440.png` | 1440×900 | Sezione Creator attiva nella barra (`App · AI · Explain · Creator \| Prompticraft`), colonna di sinistra da 214 px con gli argomenti e i criteri verificati, 6 filtri (`Paese`, `Lingua`, `Tipo di contenuto`, `Argomento`, `Livello`, `Seguaci`), `Ordina per`, `Azzera filtri`, 100 schede su 3 colonne, link ai canali ufficiali e fonti con date, barra di stato `CREATOR · 100 CREATOR`. |
| `it-2-creator-italiani-1440.png` | 1440×900 | Filtro `Lingua = Italiano` attivo (bordo e fondo d'accento): mostra gli 11 creator italiani verificati sull'AI, conteggi argomenti aggiornati in colonna, cuore attivo (Preferito) su Salvatore Sanfilippo, nessun paese inventato per i profili con `country: null`. |
| `it-3-creator-900.png` | 900×700 | Finestra stretta a 900 px in italiano: barra delle sezioni su una sola riga senza schiacciare le impostazioni, colonna sinistra nascosta, filtri su griglia 4 colonne, schede su 2 colonne, nessuno scorrimento laterale. |
| `en-1-creator-1440.png` | 1440×900 | Sezione Creator in inglese (`All creators`, `100 creators`, tutti i filtri, badge, date, numeri e criteri tradotti, barra `CREATOR · 100 CREATORS`). |
| `en-2-creator-900.png` | 900×700 | Finestra stretta a 900 px in inglese: barra su una riga, filtri su 4 colonne, schede su 2 colonne, nessuno scorrimento laterale. |

## Albero di accessibilità (AGENTS 21)

`albero-accessibilita-it.txt` e `albero-accessibilita-en.txt` raccolgono l'albero letto con `Accessibility.getFullAXTree` sulla sezione Creator: `navigation "Sezioni"` / `"Sections"`, `tablist "Vista sezione Creator"` / `"Creator section views"`, `searchbox`, `complementary "Argomenti"` / `"Topics"` con stato `pressed`, `heading` livello 1, `status` con `live="polite"`, tasti cuore con `aria-pressed` e nome accessibile «Salva nei preferiti · <nome>» / «Save to favorites · <nome>».
