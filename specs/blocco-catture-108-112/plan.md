# Piano: blocco delle catture (#108) e immagini del README (#112)

Tabella «pezzo → repo che lo fa già»: in `spec.md`. Nostro codice nuovo = colla, solo libreria standard.

## Pezzi

**A. `tools/controllo_catture.py`** (nuovo)
- `leggi_immagine(dati) -> Immagine(formato, larghezza, altezza, segni, problemi)`: PNG (IHDR, iCCP, eXIf, tEXt/zTXt/iTXt), JPEG (SOFn, APP1 Exif/XMP, APP2 ICC, COM), WebP (VP8/VP8L/VP8X, ICCP, EXIF, XMP), GIF (dimensioni); tetti di lettura (decompressione ≤ 1 MiB, segmenti ≤ dimensione del file). Firma nota ma formato non letto (BMP, TIFF, HEIC, AVIF, JXL) → problema `non so leggerlo`.
- `classifica(percorso, dati, elenco) -> list[Segnalazione]` con le quattro regole; `Segnalazione(percorso, regola, motivo, sha256)`.
- `carica_elenco(percorso) -> Elenco` che rifiuta gruppi senza motivo, SHA-256 non esadecimali, regole non scusabili (`macos`, `nome`).
- Tre comandi: `albero`, `pre-push`, `file`. `pre-push` legge le righe `ref sha ref sha` da stdin, calcola gli oggetti con `rev-list --objects`, legge i blob con un solo `git cat-file --batch`.

**B. `tools/catture-eccezioni.json`**: le cartelle di terzi e i gruppi di eccezioni (motivo, regole, file → SHA-256), generato la prima volta dalla scansione dell'albero base.

**C. Hook**: `tools/hooks/pre-push` (script sh) e `tools/installa-hook-catture.sh`.

**D. Test** (`tools/tests/test_controllo_catture.py`, `tools/tests/test_catture_albero.py`): immagini di prova nostre costruite in memoria (PNG a 1 bit, per avere qualunque dimensione senza pesare); prove con un repo git temporaneo per il push.

**E. Documentazione**: `docs/catture-immagini.md` (regola, controllo, hook, eccezioni, come si fa una cattura su Linux); riga in `docs/development.md` che rimanda lì; **non** si tocca `docs/controlli-pr.md`.

**F. Immagini del README (#112)**: build di debug dell'app Tauri, cartella di profilo usa e getta, Xvfb, `xdotool` per portare la finestra nelle cinque viste e nelle due lingue, ritaglio sulla finestra, lettura di ogni immagine, README, `ATTRIBUTION.md`, `media-provenance.json`.

## Ordine e prove

1. Test che falliscono (PNG a schermo intero rifiutato; ritagliato passa; in elenco passa; metadati Apple rifiutati con dimensioni di ritaglio; nome macOS rifiutato; troncato segnalato; JPEG e WebP; push con un blob aggiunto e tolto).
2. Il modulo, fino al verde.
3. Scansione dell'albero base: ogni segnalazione si legge a mano; il gruppo di eccezioni si scrive solo per quelle che sono Linux/VM/prove e senza segni di macOS. Se esce una cattura con segni di macOS → si ferma e si avvisa la regia, non si congela.
4. Hook: prova in un clone temporaneo con un remoto locale (push di un'immagine a schermo intero → si ferma; ritagliata → passa; `--no-verify` documentato).
5. Prova sul test dei controlli PR: `python3 -m unittest discover -s tools/tests -p 'test_*.py'` dentro un albero estratto da `git archive` (senza `.git`), come fa il passo.
6. Catture Linux, lettura, README, provenienza; il controllo sul risultato.

## Rischi

- **Falsi positivi sulle dimensioni** (una finestra 1440 di larghezza per davvero): si scusa con una riga e un motivo. Le catture nuove si ritagliano più strette dello schermo, quindi passano senza.
- **Firme e dimensioni di macOS cambiano** con le versioni: l'elenco è una costante in cima al modulo, e `sconosciuta` ferma quel che non si sa leggere.
- **Hook non installato / `--no-verify`**: il controllo c'è anche nei controlli PR (albero), ma solo su PR di autori ammessi e sull'albero in cima.
- **Il controllo legge byte di terzi** (PNG di una PR): solo intestazioni, decompressione con tetto per file, nessun codice eseguito. Nel test sull'albero gira nel contenitore senza rete; `vps/catture` lo lancia sull'host della copia dedicata con limiti di memoria (2 GiB) e di CPU (300 s) e un ambiente ridotto, senza segreti.

## Dopo la critica (versione 2)

Vedi `critica.md`. Cambiato rispetto a sopra: regola dei pallini sui pixel; `APPL` da solo non è un segno; budget di decompressione per file; `git log --raw` per le triple commit/percorso, `--not --remotes=<remote>` per i rami nuovi; lettura dei blob in streaming con tetto; hook che preferisce il ramo base; SVG con immagini dentro e filmati segnalati; subTest per immagine; runner `vps/catture` separato; provenienza per le misure da schermo; elenco per SHA-256 chiuso; provenienza di #112 in `docs/screenshots/media-provenance.json`.
