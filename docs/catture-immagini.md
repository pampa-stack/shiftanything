# Catture e immagini nel repo (#108)

Il repo è pubblico. **Nessuna cattura fatta su un Mac entra in un repo, mai: né a schermo intero né ritagliata** (ordine del 29 novembre 2026). Le prove macOS si scrivono a testo: log, hash, esito, testo della finestra letto con l'accessibilità. Un'immagine, se serve, resta in locale. Le catture si fanno su Linux (Xvfb) o nelle VM, della sola finestra dell'app, e si leggono prima del commit.

Specifica e critica: [specs/blocco-catture-108-112](../specs/blocco-catture-108-112/spec.md).

## Cosa ferma il controllo

`tools/controllo_catture.py` legge ogni immagine (PNG, JPEG, WebP, GIF; per estensione o per firma dei primi byte, quindi anche una cattura rinominata `.dat`) e le dà un esito: passa, **vietata**, o **da classificare**. Solo libreria standard, Python 3.8 o più nuovo; non decodifica i pixel, tranne un angolo di 200×64 pixel nei PNG a 8 bit (vedi sotto).

| Regola | Cosa la fa scattare | Si scusa? |
|---|---|---|
| `schermo` | misura uguale a quella di uno schermo intero comune (1280×800, 1440×900, 1920×1080, 2560×1440, 3840×2160 e gli altri dell'elenco in `SCHERMI_BASE`, anche raddoppiati), o larghezza uguale a quella di uno di quegli schermi quando l'altezza supera la metà (un banner 1280×640 non è uno schermo) | sì: con una **provenienza** (sotto); per le immagini già nel repo il 29 novembre, con `tools/catture-eccezioni.json` (elenco chiuso) |
| `macos` | profilo colore di Apple («Display P3», «Color LCD», costruttore `appl`, «ICC Profile» di CoreGraphics); testo `Apple`, `com.apple`, `macOS`, `CoreGraphics` (parole intere) in EXIF, XMP, chunk di testo, commenti, e `Screenshot` (commento EXIF di `screencapture`) solo dentro EXIF e XMP, perché i chunk di testo li scrivono anche gli strumenti di Linux; **i tre pallini rosso, giallo e verde** di una finestra macOS in alto a sinistra (anche con i metadati tolti; solo nei PNG a 8 bit RGB, RGBA o a tavolozza non interlacciati: JPEG, WebP, PNG a 16 bit o interlacciati non sono coperti); la misura esatta di uno schermo di Mac (1470×956, 1512×982, 1728×1117, 2940×1912, 3024×1964, 3456×2234, 2880×1800 e simili) | no, mai |
| `nome` | il percorso ha un pezzo `mac`, `macos`, `macbook`, `osx`, `darwin`, `apple`, o il nome è quello che macOS dà a una cattura («Screenshot 2026-11-29 at 10.21.33», «Schermata … alle …») | no, mai |
| `sconosciuta` | l'immagine non si legge: firma sconosciuta, troncata, estensione che mente, BMP, TIFF, HEIC, AVIF, profilo o chunk che non si decomprime (tetto 4 MiB per file), filmato (`.mov`, `.mp4`, …), SVG con un'immagine dentro, file oltre 64 MiB | con l'elenco chiuso, per SHA-256 |

Le cartelle di media di terzi (`assets/`, `apps/shiftanything-tauri-proof/frontend/` e `icons/`, `crates/`, `packaging/`, `docs/brand/`: loghi e anteprime scaricati dalle fonti ufficiali, con fonte e SHA-256 in `media-provenance.json` e `assets/catalog-media/manifest.json`) non si controllano, tranne: una cattura **a schermo intero con segni di macOS**, la misura esatta di uno schermo di Mac, e un nome da cattura macOS («Screenshot … at …»). L'elenco delle cartelle è in `CARTELLE_DI_TERZI` nel modulo: cambiarlo passa dalla revisione.

## Provenienza: come passa una cattura Linux con la misura di uno schermo

La finestra Tauri sotto Xvfb a 1440×900 ha la misura di uno schermo: è giusto che il controllo la guardi, ed è giusto che passi se dice chi l'ha fatta. Nella cartella dell'immagine (o in una sopra) un file `media-provenance.json` con una voce `catture`:

```json
{"catture": [{"file": "catalogo.png", "sha256": "<SHA-256 dell'immagine>", "macchina": "linux",
              "cattura": "finestra", "come": "Xvfb 1440×900, profilo isolato, finestra dell'app Tauri"}]}
```

- `macchina`: `linux`, `vm-linux` o `vm-windows`. Altro non vale (un Mac non è una macchina ammessa).
- `cattura`: `finestra` (la sola finestra dell'app, senza il resto di uno schermo).
- `come`: almeno 10 caratteri, senza nomi di macchine, utenti o percorsi (regola 20 di AGENTS.md).
- La voce lega l'immagine per SHA-256: cambiare un pixel la annulla. Nel push conta quella che c'è nell'albero del commit che porta l'immagine, nello stesso commit o prima; una provenienza aggiunta dopo non salva un commit.
- Vale solo per la regola `schermo`. I segni di macOS, il nome da Mac e le misure dei Mac bloccano sempre, anche con la provenienza.

L'elenco `tools/catture-eccezioni.json` vale solo per le immagini che c'erano prima del controllo (665 voci, per cartella, con il motivo). Un test impedisce che cresca. Una scusa con `macos` esiste solo per grafica di terzi (`terze: true`, con `fonte`): oggi le due icone 128×128 dei pacchetti Flathub di Zettlr e LibreCAD.

## Dove gira

1. **Hook pre-push** (sul computer di chi lavora). `tools/installa-hook-catture.sh` (una volta per clone; vale per tutti i suoi worktree). Guarda gli **oggetti che il push manderebbe** (`git log` e `rev-list --objects` rispetto al remoto), non solo l'albero in cima: un'immagine aggiunta in un commit e tolta nel successivo è comunque su GitHub, e il push si ferma. Usa il controllo del ramo base (`origin/HEAD`, altrimenti `origin/f/pro-371-next-verification`), così un ramo non cambia il controllo che lo giudica; se il ramo base non lo ha ancora usa quello del ramo, e se non c'è da nessuna parte avvisa e lascia passare. Non sovrascrive un altro `pre-push` (`--forza` lo sostituisce tenendo una copia, `--togli` toglie il nostro). Per usarlo insieme a un altro hook, il tuo deve salvare lo stdin e passarlo a tutti e due (`in=$(cat); printf '%s\n' "$in" | altro "$@"; printf '%s\n' "$in" | tools/hooks/pre-push "$@"`): il primo che lo legge lo consuma e il nostro vedrebbe un push vuoto.
   `git push --no-verify` lo salta: non è la strada (regola 35 di AGENTS.md), e il controllo si rifà su VPS.
2. **`vps/catture` e `vps/catture-storia` sulle PR** (VPS2). `vps/catture` è un passo di `tools/controlli_pr.py` (entra nel riassunto `vps/controlli`): lancia `controllo_catture.py albero` sull'albero della PR **con lo script e l'elenco del ramo principale** della copia dedicata (sovrascritti dopo l'estrazione: una PR non può spegnere il suo controllo cambiando i propri file). `vps/catture-storia` è `tools/controlli_catture_pr.py`, lanciato da `deploy/controlli-pr.sh` dopo il giro principale: guarda **tutti i commit della PR** rispetto al suo ramo base (anche un'immagine aggiunta e tolta), gira anche sulle PR nate prima del controllo, sull'host con ambiente ridotto, 2 GiB di memoria e 300 s di CPU (un limite che il sistema non accetta si salta). Rosso = almeno un'immagine vietata o da classificare; il log completo è nel gist del link «Details».
3. **Test sull'albero** (`tools/tests/test_catture_albero.py`, nel passo `vps/test-python`): ogni immagine dell'albero di lavoro, una riga `FAIL` per immagine con percorso, regola e SHA-256 abbreviato. Dura circa mezzo minuto (legge un angolo di ogni PNG).

Non fanno: guardare il contenuto di un'immagine senza i segni sopra (una cattura di un Mac con i metadati puliti, la misura di ritaglio e senza i pallini passa: sul contenuto resta la lettura di chi committa). **La provenienza è una dichiarazione**: una cattura di un Mac a 1440×900 con i metadati puliti e una voce `linux` falsa passa; la voce lega l'immagine per SHA-256 e finisce in revisione, ma non la verifica nessuna macchina. Non leggono PDF, PSD, filmati o immagini dentro una data URI (le segnalano soltanto); vedere un'immagine già su GitHub in un ramo cancellato; controllare le PR di autori fuori da `CONTROLLI_AUTORI` o di fork.

## Fare una cattura su Linux

1. Xvfb con uno schermo vuoto e **nessun gestore di finestre**: `Xvfb :99 -screen 0 1440x900x24 &`, `DISPLAY=:99`. Profilo isolato (`HOME` in una cartella usa e getta), niente rete se la prova non la richiede, niente dati personali sullo schermo.
2. Avviare l'app (build di debug del ramo) e portarla nella vista da mostrare (`xdotool` per i clic). Aspettare che finisca di disegnare.
3. `xwd -root -display :99 -out cattura.xwd`, poi `python3 tools/xwd_a_png.py cattura.xwd docs/.../nome.png [--ritaglio X Y LARGHEZZA ALTEZZA]` (il PNG esce senza metadati). Senza gestore di finestre l'app che riempie lo schermo virtuale è la finestra: il ritaglio non serve, e la misura è quella dello schermo (1440×900), quindi la cattura passa solo con la provenienza. Con una finestra più piccola dello schermo si ritaglia sulla finestra.
4. **Leggere l'immagine** (aprirla): niente nomi di file, cartelle o persone, niente barra dei menu di un sistema che non è Linux o Windows.
5. Scrivere la voce di provenienza (SHA-256 con `sha256sum`) nello stesso commit. Controllare: `python3 tools/controllo_catture.py file docs/.../nome.png`.

## Prove

`python3 -m unittest discover -s tools/tests -p 'test_controllo_catture.py'` (regole, hook in un repo temporaneo con un remoto locale, provenienza), `test_controlli_catture_pr.py` (il giro delle PR con un `gh` finto), `test_catture_albero.py` (l'albero), `test_xwd_a_png.py`. Le immagini di prova sono costruite in memoria: nessuna è una cattura vera.
