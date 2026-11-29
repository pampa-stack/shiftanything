# Critica del piano (#108 e #112)

Fatta da Claude in una sessione nuova, in sola lettura, sul commit con spec e piano (Codex e GLM senza quota). 17 punti. Esito punto per punto:

| # | Gravità | Rilievo | Cosa si è fatto |
|---|---|---|---|
| 1 | alta | La finestra Tauri è fissa a 1440×900 (`main.rs`, `capture_window`): il ritaglio sulla finestra ha la misura di uno schermo | Provenienza per le misure da schermo (ordine della regia dopo le 9 immagini della #127); le catture del #112 passano per provenienza e non da una riga nell'elenco |
| 2 | alta | Un solo test con una sola chiave: ogni PR resterebbe «già rotta sul base» | `subTest` per immagine con percorso, regola e SHA-256 abbreviato |
| 3 | alta | Una PR cambia il test e l'elenco nel suo albero; le PR vecchie non hanno il test | `tools/controlli_catture_pr.py`: stato `vps/catture` con lo script del ramo principale, sui commit della PR; chiamato da `deploy/controlli-pr.sh` (file che la #109 non tocca) |
| 4 | alta | Il pregresso congelato in due gruppi non è onesto | 68 gruppi, uno per cartella, motivo dal README; nessun segno di macOS e nessun pallino trovati nelle 665; elenco chiuso (un test) |
| 5 | media | `APPL` da solo scatta sui profili lcms (Linux) | Solo costruttore `appl` o testo Apple; due icone Flathub con profilo Apple in un gruppo `terze` con fonte |
| 6 | media | `nome` ambigua sulle cartelle di terzi | Le cartelle di terzi non si controllano, tranne cattura a schermo intero con segni di macOS |
| 7 | media | L'elenco delle cartelle esenti nasconde una cattura | Costante nel modulo (revisione); resta il limite, scritto in `docs/catture-immagini.md` |
| 8 | media | Casi del pre-push (ramo nuovo, remoto sconosciuto, più percorsi per blob, merge) | `--not --remotes=<remote>` come ripiego, `git log --raw` per tutte le triple, un solo `cat-file --batch` |
| 9 | media | Blob già su GitHub | Non risolvibile da qui; manca una lista nera per SHA-256 (le immagini tolte non sono nel repo): da aggiungere se la regia ha gli hash |
| 10 | media | Hook: usa lo script del ramo, nome del ramo fisso, `core.hooksPath`, Python dei Mac | Usa il ramo base (`origin/HEAD`), controllo di Python ≥ 3.8, installatore che rispetta `core.hooksPath` |
| 11 | media | Formati: ICC spezzato, UTF-16, SVG, filmati | ICC ricomposto per sequenza, ricerca anche senza byte nulli, SVG con immagini e filmati segnalati |
| 12 | media | Budget di decompressione per chunk, blob grandi in memoria | Budget per file (4 MiB), lettura a flusso, tetto 64 MiB, `unconsumed_tail` |
| 13 | media | `export_tauri_proof.py` riscrive `media-provenance.json` | Provenienza in `docs/screenshots/media-provenance.json` |
| 14 | bassa | #112 sotto-specificato | Formato PNG, strumento `tools/xwd_a_png.py`, procedura in `docs/catture-immagini.md` |
| 15 | bassa | Documentazione fuori posto | `docs/catture-immagini.md` e il testo del messaggio di errore; `docs/controlli-pr.md` non si tocca |
| 16 | bassa | Regole 8, 33, 35 | Una PR per scelta della regia (due «Closes»); `--no-verify` documentato come «non è la strada»; la PR dice cosa è girato |
| 17 | bassa | La prova non usa `read-tree`/`checkout-index` | La prova del passo `test-python` si rifà con quel metodo prima della PR |
