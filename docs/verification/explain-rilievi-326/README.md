# Explain: schede, piede e filtro FAQ (#326)

Catture del 7 dicembre 2026 su Linux x86_64 (VPS2) dentro `Xvfb`, della sola finestra Chromium a `1440×900`, lette prima del commit. Sono generate dai file della cartella `apps/shiftanything-tauri-proof/frontend` di questo ramo, senza immagini fatte su Mac.

| Cattura | Cosa si vede |
|---|---|
| `it-1440-explain-con-faq.png` | Filtro «Con FAQ» attivo: il titolo dice «188 di 230 · 0 di 388», coerente con l'elenco delle spiegazioni; le «non ancora spiegate» non hanno FAQ e non restano in elenco. |
| `it-1440-explain-dettaglio-piede.png` | Parte bassa del dettaglio di Ackee: il piede mostra «Release: v3.7.1 · 2026-11-30», nessun «undefined». |

Le schede della barra sono un gruppo di pulsanti con `aria-pressed`, non `role="tab"`: i file `albero-accessibilita-*.txt` di `docs/verification/explain-design-271/` descrivono ancora il vecchio `tablist` e non vanno più letti come stato attuale.
