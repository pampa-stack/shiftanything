# Strada (d): «non trovata» fuori dal denominatore della copertura (#85, PR #131)

Decisione della regia (29 nov): una cella «non trovata» (`unverified`, o nessuna voce) non entra nel denominatore della copertura di quell'app e non la abbassa; accanto alla percentuale la scheda mostra «Da verificare: n».

## Regola
- Funzioni scelte `s`, per un'app: `supported`, `partial`, `unsupported`, `unverified` (somma = `s`). Denominatore `c = s − unverified`.
- Copertura = `(200·supported + c) / (2·c)` (intero, mezzo in su) se `c > 0`, altrimenti nessuna copertura (`None`).
  Un'app con 0 funzioni provate non mostra mai 100 %; `partial` e `unsupported` restano nel denominatore.
- Mostrato: `«{copertura}% · {supported}/{c}»` e, se `unverified > 0`, «Da verificare: {unverified}» (egui profilo e manuale, Tauri, MCP via `unverified` già presente e testo dello strumento).
- Ordine: manca-un-requisito, poi copertura (alta prima), poi **più `supported` prima**, poi nome. Così 100 % su 4 funzioni confermate sta sopra 100 % su 1 (a parità di copertura e di `supported` anche «da verificare» è uguale: non serve come spareggio).
- Una app compare se la copertura è > 0 (come prima).
- `Profile::default_selection`: torna la regola della base (#97: una funzione nuova si spunta se almeno un'app ha una prova). La regola «almeno metà» (b) si toglie: con la (d) una funzione non provata da un'app non la abbassa, quindi la (b) non serve più e nasconderebbe la prova di chi ce l'ha.

## Fuori scopo
Pesi diversi per stato; nuove formule per `partial`; modifica di dati (schede, evidenze).

## Criteri di finito
1. Test: una «non trovata» non abbassa la copertura; il conteggio «da verificare» è giusto; un'app con 0 funzioni provate non mostra 100 %; l'ordine usa i «da verificare» come spareggio; egui, Tauri, MCP e `sh.compare` danno gli stessi numeri (`verify_shifter`, `verify_mcp`, test di contratto).
2. Stringa nuova in tutti i cataloghi con `complete_menus` (test i18n verdi), IT/EN in Tauri.
3. Tabella prima/dopo della PR aggiornata (quante coperture scendono con la (d)); `coperture-cambiate.md` rigenerato.
4. Prova dal vivo: app Tauri su Xvfb, profilo AutoCAD, catture della sola finestra lette, IT e EN.
5. Revisione Claude a contesto pulito sul nuovo diff, commento nella PR. fmt, clippy `-D warnings`, test con `CARGO_BUILD_JOBS=2`.
