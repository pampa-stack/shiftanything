# Prova dal vivo dell'elenco scaricato (#10)

29 nov 2026, VPS1, app Tauri in debug con la feature `catalog-test-endpoint`, su Xvfb (1440×900), profilo
isolato, file di prova firmati con una chiave che esisteva solo in quell'esecuzione
(`tools/catalogo_prova_locale.py`). Il file di prova toglie 10 app a Linux (282 → 272), così il
conteggio nuovo si distingue da quello incorporato. Le immagini sono la barra in basso, letta una
per una.

| Caso | Barra |
|---|---|
| a. file buono su un server locale | «Elenco verificato del 29 nov 2026 · 272 app per Linux · scaricato ora» |
| b. stessi byte con firma di un'altra chiave | «… 282 app per Linux · incorporato nell'app (firma del file online non valida)» |
| c. stesso profilo di (a), nessun server | «… 272 app per Linux · copia salvata (rete non raggiungibile)» |

Procedura: [docs/catalogo-remoto.md](../../catalogo-remoto.md), sezione «Prova in locale».
