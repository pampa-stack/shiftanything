# Blocco delle catture a schermo intero e dei segni di macOS (#108) e immagini del README fatte su Linux (#112)

Ticket: pampa-stack/shiftanything#108 e #112. Il 29 novembre una cattura a schermo intero di un Mac di lavoro, con nomi di file e cartelle, è arrivata su un ramo del repo pubblico (poi cancellato). Regola permanente (ordine del 29 nov): nessuna cattura fatta sui Mac di lavoro entra in un repo, né intera né ritagliata. Le prove macOS si scrivono a testo.

## Pezzi che esistono già

Letti il 29 novembre 2026 (stelle e ultimo commit dalla API di GitHub, licenza dal campo `license`).

| Pezzo | Repo che lo fa già | Stelle | Ultimo commit | Licenza | Scelta |
|---|---|---|---|---|---|
| Leggere dimensioni e metadati di PNG/JPEG/WebP | [python-pillow/Pillow](https://github.com/python-pillow/Pillow) | 14.027 | 29 nov 2026 | HPND (la API dice `NOASSERTION`) | Non adottato: non è nella libreria standard, e il passo `test-python` dei controlli PR gira in un contenitore senza rete con il solo `python3` (le sole ruote installate sono quelle di `verify_mcp.py`). Il formato che serve (intestazioni PNG/JPEG/WebP/GIF) sta in poche righe. |
| Leggere i metadati (EXIF, XMP, ICC) | [ianare/exif-py](https://github.com/ianare/exif-py) (BSD-3-Clause, 978 stelle, 10 giu 2026), [hMatoba/Piexif](https://github.com/hMatoba/Piexif) (MIT, 390 stelle, 2023) | sotto 1.000 | | | Scartati: sotto le 1.000 stelle, e leggono solo EXIF. Non serve interpretare i tag: basta cercare il testo e leggere l'intestazione dell'ICC. |
| Leggere i metadati con un programma esterno | [exiftool/exiftool](https://github.com/exiftool/exiftool) | 5.332 | 16 nov 2026 | GPL-3.0 | Escluso: GPL, il sorgente non si legge (AGENTS.md, regola 23), e non c'è sulle macchine dei controlli. |
| Far girare l'hook in locale | [pre-commit/pre-commit](https://github.com/pre-commit/pre-commit) (MIT, 15.720 stelle, 9 nov 2026), [evilmartians/lefthook](https://github.com/evilmartians/lefthook) (MIT, 9.068 stelle, 28 nov 2026), [typicode/husky](https://github.com/typicode/husky) (MIT, 35.404 stelle, mar 2026) | | | | Non adottati: sono una dipendenza in più da installare (pre-commit è Python con rete, husky vuole Node, lefthook un binario) per un hook di 15 righe. Il formato di uno script in `.git/hooks/pre-push` è quello di git. |
| Cercare segreti e file vietati nei commit | [gitleaks/gitleaks](https://github.com/gitleaks/gitleaks) | 31.429 | 25 nov 2026 | MIT | Non adottato: cerca stringhe nel testo, non legge le intestazioni delle immagini né le dimensioni. |
| Il giro dei controlli delle PR | `tools/controlli_pr.py` e `deploy/controlli-pr.sh` (questa repo, PR #86 unita; #109 aperta) | n/d | | MIT OR Apache-2.0 | Non si modifica (la #109 lo sta cambiando): il controllo entra come test in `tools/tests/`, che il passo `test-python` già lancia. |

Nessun sorgente GPL, LGPL o AGPL è stato letto. Nostro codice nuovo = colla: un solo modulo Python senza dipendenze.

## Cosa fa

Un controllo, `tools/controllo_catture.py`, con tre ingressi che usano lo stesso codice:

1. **Albero** (`albero`): legge ogni file dell'albero di lavoro che sia un'immagine (per estensione o per firma dei primi byte) e lo classifica. Lo lancia il test `tools/tests/test_catture_albero.py` (un `subTest` per immagine, con percorso e SHA-256 nel nome, perché il confronto col ramo base dei controlli PR guarda i nomi delle righe `FAIL`), quindi `vps/test-python` lo segna rosso.
1b. **Giro delle PR** (`intervallo`, lanciato da `tools/controlli_catture_pr.py` da `deploy/controlli-pr.sh`): status `vps/catture-storia` con lo script e l'elenco del ramo principale della copia dedicata, sui commit della PR rispetto al suo ramo base. Non si può spegnere cambiando i file della PR e vale anche per le PR vecchie. File che la #109 non tocca.
2. **Push** (`pre-push`): hook git. Per ogni ramo spinto elenca gli oggetti che il push manderebbe a GitHub (`git rev-list --objects <locale> --not <remoto>`), non solo l'albero in cima: un'immagine aggiunta in un commit e tolta nel successivo è comunque su GitHub. Classifica ogni blob che sia un'immagine.
3. **File** (`file`): classifica i file dati sulla riga di comando (per chi fa una cattura e vuole sapere se passa prima del commit).

### Come classifica

Per ogni immagine il controllo dà uno di tre esiti: **passa**, **vietata** (con il motivo), **da classificare**.

- Regola `schermo`: dimensioni uguali a quelle di uno schermo intero comune (elenco del ticket più 1710×1107, 1680×1050, 2560×1664, 2240×1260, 5120×2880, 3420×2214 e i doppi di ognuna), o larghezza uguale a quella di uno di questi schermi. Vale per le immagini nostre (sotto).
- Regola `macos`: segni di macOS nei metadati: profilo colore ICC con costruttore `appl` o descrizione `Display P3`, `Color LCD`, `Apple` (la sola piattaforma `APPL` no: la scrive anche lcms su Linux); i tre pallini rosso, giallo e verde di una finestra macOS in alto a sinistra (sui pixel, per le immagini a metadati puliti); la misura esatta di uno schermo di Mac; PNG con profilo di nome «ICC Profile» di CoreGraphics; testo `Apple`, `com.apple`, `macOS`, `Mac OS X`, `CoreGraphics`, `Quartz`, `Screenshot` (commento EXIF di `screencapture`) in EXIF, XMP, chunk di testo e commenti JPEG. Vale per le immagini nostre.
- Regola `nome`: il percorso ha un pezzo `mac`, `macos`, `macbook`, `osx`, `darwin`, `apple`, o il nome è quello che dà macOS a una cattura («Screenshot 2026-11-29 at 10.21.33», «Schermata … alle 10.21.33»).
- Regola `sconosciuta`: l'immagine non si legge (firma sconosciuta, troncata, formato che il controllo non sa leggere come BMP, TIFF, HEIC, AVIF; profilo ICC o chunk che non si decomprime): si segnala, mai si passa in silenzio.

**Immagini nostre**: tutte tranne quelle sotto le cartelle di media di terzi (costante `CARTELLE_DI_TERZI` nel modulo; lì conta solo una cattura a schermo intero con segni di macOS) (`assets/`, `apps/shiftanything-tauri-proof/frontend/`, `apps/shiftanything-tauri-proof/icons/`, `crates/`, `packaging/`, `docs/brand/`): loghi e anteprime scaricati dalle fonti ufficiali, con fonte e SHA-256 in `media-provenance.json` e `assets/catalog-media/manifest.json`. Le catture dei Mac di lavoro non vanno in quelle cartelle; una cartella nuova che contiene immagini è controllata di default.

### Misure da schermo: provenienza, e l'elenco chiuso

Dopo la critica e l'ordine della regia (versione 2): la finestra Tauri sotto Xvfb 1440×900 ha essa stessa la misura di uno schermo, quindi ogni prova dal vivo finirebbe in un elenco di eccezioni a mano. Una misura da schermo passa se, nello stesso commit o prima, un file `media-provenance.json` nella cartella dell'immagine (o in una sopra) la nomina per SHA-256 e dice `macchina` (`linux`, `vm-linux`, `vm-windows`) e `cattura: finestra`. Senza provenienza resta bloccata. Vale solo per `schermo`: i segni di macOS, i tre pallini, il nome da Mac e le misure esatte dei Mac (`SCHERMI_DI_MAC`) bloccano sempre.

`tools/catture-eccezioni.json` resta solo per le immagini già nel repo il 29 novembre (665 voci, 614 immagini distinte, in 68 gruppi, uno per cartella, con il motivo ricavato dal README della cartella; due icone Flathub di terzi con profilo Apple in un gruppo `terze` con `fonte`). Un test impedisce che cresca. L'eccezione vale per l'immagine (SHA-256 dei byte), non per il percorso; la regola `nome` non si scusa mai e `macos` solo per grafica di terzi con fonte.

### Esiti e uscita

- Uscita 0: niente da segnalare. Uscita 1: almeno un'immagine vietata o da classificare, con una riga per immagine: percorso, regola, motivo e (per le immagini in un push) il commit. Uscita 2: errore d'uso o del controllo (`git` assente, elenco illeggibile).
- Il messaggio dice come si scusa una cattura per le dimensioni (riga nel JSON) e che per `macos`/`nome` non c'è scusa.

### Installare l'hook

`tools/installa-hook-catture.sh` scrive `pre-push` in `git rev-parse --git-path hooks` (condiviso da tutti i worktree del clone). Se c'è già un `pre-push` diverso dal nostro non lo sovrascrive: lo dice, esce con 1 e lascia a chi l'ha messo il passo di aggiungere la riga; `--forza` lo sostituisce tenendo una copia `.prima`. L'hook usa il controllo del ramo base (`origin/HEAD`, altrimenti `origin/f/pro-371-next-verification`, con `git show`); se il ramo base non lo ha, quello del ramo in cui si è; se non esiste da nessuna parte (prima dell'unione) avvisa e lascia passare, perché non c'è niente da lanciare. `git push --no-verify` salta l'hook: per questo il controllo c'è anche nei controlli PR.

## Immagini del README (#112)

Le due immagini macOS ereditate da ArtCraft (`docs/screenshots/artcraft-launcher-*.png`, 1180×900, senza metadati) escono dall'albero (ordine della regia; la storia non si riscrive: non sono del Mac di lavoro). Dieci immagini nuove in `docs/screenshots/`, cinque per lingua: catalogo, Le mie app, SH*FTER, Trova app, Kit di lavoro. Fatte su Linux con l'app Tauri vera (build di debug del ramo), su Xvfb con profilo isolato e senza rete; sulla sola finestra dell'app: senza gestore di finestre la finestra Tauri (1440×900, senza decorazioni) riempie lo schermo virtuale, quindi il ritaglio coincide con lo schermo e le dieci immagini misurano 1440×900. Passano solo per provenienza (voci in `docs/screenshots/media-provenance.json`), come stabilito dalla regia dopo la critica. Lette una per una prima del commit. La provenienza va in `docs/screenshots/media-provenance.json` (voce `catture`, come sopra; non nel file di `apps/shiftanything-tauri-proof/`, che `tools/export_tauri_proof.py` riscrive con le sole sezioni `design` e `media`) e in `ATTRIBUTION.md`, senza nomi di macchine né percorsi. I due README tornano a mostrarle con testi alternativi. Ogni immagine passa dal controllo dell'obiettivo 1 per provenienza, senza righe nell'elenco.

## Non fa

- Non legge video, PDF, PSD o SVG: li segnala (`sconosciuta`) senza guardarci dentro; il SVG solo se contiene un'immagine. I pallini si cercano solo nei PNG a 8 bit non interlacciati.
- La provenienza è una dichiarazione dell'autore legata allo SHA-256: non la verifica nessuna macchina.
- Non cambia `tools/controlli_pr.py`, `docs/controlli-pr.md` né i loro test (PR #109): `vps/catture-storia` è un programma a parte e non entra nel riassunto. Dopo l'unione della #109 (ordine della regia) la stessa PR aggiunge il passo `catture` in `STEPS` (entra nel riassunto): `controllo_catture.py albero` con lo script e l'elenco del ramo principale sovrascritti dopo l'estrazione. Il rimando nella documentazione dei controlli (`docs/controlli-pr.md`) sta in `docs/catture-immagini.md` per la stessa ragione.
- Non guarda i pixel: un'immagine fatta a mano con i metadati ripuliti e dimensioni di ritaglio passa. Il controllo ferma l'errore, non un'azione voluta; sul contenuto resta la lettura di chi committa.
- Non vede un'immagine già su GitHub in un ramo cancellato. Sul passato non si può fare niente da qui.
- Nel passo `vps/test-python` i controlli PR vedono solo l'albero in cima alla PR, non la storia dei suoi commit: un'immagine aggiunta e tolta dentro la stessa PR si ferma solo all'hook.
