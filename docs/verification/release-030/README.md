# Release 0.30.0 — preparazione, 14 dicembre 2026

PR di versione: Cargo, Tauri e `Cargo.lock` a 0.30.0; `catalog-edition.json` invariata perché già fresca (`python3 tools/catalogo_remoto.py release --out /tmp/catalogo-030` conferma l'edizione 35, v2 2026121302). Niente firma, niente pubblicazione: le fa il MAIN.

Perché 0.30.0: la scheda AI si installa davvero (295 voci su 458 con Installa funzionante: Repo da tag fisso con hash, Aggiorna ed Elimina) e la sezione Repo cresce di 3.000 schede (lotti 3a–3f).

`release-notes.md` e `counts.json` qui accanto sono una bozza prodotta sul commit del bump di versione: dopo l'unione vanno rigenerati dal commit di main con `packaging/release-notes.py <commit> --previous v0.29.0 --changes novita.md --counts-out counts.json`, perché la riga «Codice usato per la build» nomina il commit.
