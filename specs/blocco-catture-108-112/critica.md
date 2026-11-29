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

## Seconda revisione (sul codice)

GLM, la revisione ufficiale, non era disponibile (429, limite di 5 ore fino al 30 novembre): fatta da Claude a contesto pulito, sola lettura, sul diff. 15 rilievi; 3 alti, tutti corretti:

| # | Gravità | Rilievo | Cosa si è fatto |
|---|---|---|---|
| 1 | alta | Nelle cartelle di terzi non scattava né il nome da Mac né la misura di Mac | Contano il nome da cattura macOS e la misura esatta di uno schermo di Mac anche lì; resta scritto che la provenienza è una dichiarazione |
| 2 | alta | Un pixel verde in più nell'angolo spegneva il controllo dei pallini; PNG a tavolozza non coperti | Componenti connesse (macchie) al posto di un riquadro unico; PNG a tavolozza; formati non coperti scritti nel doc |
| 3 | alta | IDAT con larghezza dichiarata enorme: 1 GiB di memoria | Tetto di 8 MiB per l'angolo, test |
| 4 | media | Firme `BM`/`\xff\x0a` troppo corte: un CSV che inizia per `BMI,` era «BMP» | Intestazione DIB e byte riservati; JXL solo con la firma lunga |
| 5 | media | `screenshot`, `apple`, `Display P3` troppo larghi | Parole intere; `screenshot` solo in EXIF e XMP |
| 6 | media | Regola della larghezza su banner 1280×640 | Solo se l'altezza supera la metà della larghezza |
| 7 | media | Un crash dava uscita 1 = «immagini vietate» | `main` esce 2 su ogni eccezione; il runner scrive `failure` solo se ci sono righe di segnalazione |
| 8 | media | Percorsi con byte `\x01` o `:` rompono la lettura di `git log -z` | Riconoscimento stretto dei record (SHA a 40 cifre), percorso preso dopo i metadati |
| 9 | media | Dopo un rebase si riscansionava la storia già su GitHub | Si escludono sempre anche tutti i rami remoti, oltre alla punta; test con rebase |
| 10 | media | Il concatenamento con un altro hook consuma lo stdin | Messaggio e documentazione con il wrapper che salva lo stdin |
| 11 | media | Test deboli (SHA sbagliato nell'elenco della PR, soglia 665 su 614 SHA, pallini senza rumore, deploy script a metà) | Corretti e aggiunti |
| 12 | bassa | Tentativi contati come somma, niente paginazione, nome fisso nel gist, lettura di provenienza senza tetto | Corretti (massimo dei due, `--paginate`, cartella temporanea, 1 MiB) |
| 13 | bassa | Misure e formati mancanti (1792×1120, 1920×1200, 2304×1440, PDF, PSD) | Aggiunti |
| 14 | bassa | `core.hooksPath` con `~` | `git config --type=path` |
| 15 | bassa | Doc e spec in contraddizione con le immagini del README e con il runner sull'host | Corretti |
