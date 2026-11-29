# Schede dai dati (#81): prova dal vivo

Fatta il 29 nov 2026 su Linux (VPS1, Xvfb 1440x900), con l'app di debug costruita con `--features catalog-test-endpoint`
sulla testa `87125437` (base `f/pro-371-next-verification` già unita). Il file è firmato con una chiave di prova che esiste
solo in questa esecuzione (`tools/catalogo_prova_locale.py`); niente è stato firmato né pubblicato con la chiave di produzione.
Le catture sono tutte di Linux: nessuna immagine viene da un Mac. macOS e Windows non provati.

| Cattura | Cosa si vede |
|---|---|
| `1-file-buono.png` | File v2 valido: 593 app (591 incorporate + 2 nuove), Handy con la descrizione cambiata dal file, barra «2 schede nuove · 1 scheda aggiornata · 1 scheda scartata». |
| `2-scheda-nuova.png` | Ricerca «prova»: «Prova Scheda Nuova» è nella griglia con il segno «Aggiunta online, non ancora verificata», pulsante «Rilasci GitHub», niente «Installa». |
| `3-testo-ostile.png` | Scheda nuova con `<img onerror>`, `<script>` e `<svg onload>` nei testi: compaiono come testo semplice, nessuno script gira; il pulsante principale apre la repo, non il sito. |
| `4-firma-rotta.png` | File con firma rotta: l'app usa l'elenco incorporato (591 app, Handy col testo vecchio) e la barra dice «Incorporato nell'app (firma del file online non valida)». |

Scheda scartata (log dell'app): `card localsend of the signed file not used: locked_field (name)` (la scheda cambiava il nome).
