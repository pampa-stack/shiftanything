# Release 0.29.0 — preparazione, 13 dicembre 2026

PR di versione: Cargo, Tauri e `Cargo.lock` a 0.29.0; `catalog-edition.json` rigenerata con `python3 tools/catalogo_remoto.py release` (edizione 35, v2 2026121301). Niente firma, niente pubblicazione: le fa il MAIN.

Perché 0.29.0: dalla 0.28.0 le app che si installano con un clic crescono di oltre 100 (regola di Pampa): Mac 237 → 556, Linux 370 → 768, Windows 247 → 564 (`tools/controllo_automatico.py counts`).

`release-notes.md` e `counts.json` qui accanto sono una bozza prodotta sul commit della PR: dopo l'unione vanno rigenerate dal commit di main con `packaging/release-notes.py <commit> --previous v0.28.0 --changes novita.md --counts-out counts.json`, perché la riga «Codice usato per la build» nomina il commit.

Conto Repo: `counts.json` conta le schede del feed che `tools/catalogo_repo.py` genera da `data/repo/repo-verificati.jsonl` (escluse le app già installabili): 999 su questo commit, perché Spacedrive è nel frattempo diventata una scheda installabile. Il feed già pubblicato (`shift-repo-v1.signed`) ne ha 1.000.
