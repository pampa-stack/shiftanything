# Via il marchio e il logo di ArtCraft dai pacchetti egui (#151)

Base: `f/pro-371-next-verification` (47a6e8f7), che contiene già la PR #154 (unita il 29 novembre alle 22:34 UTC): il generatore `packaging/icons.sh` e il controllo `tools/tests/test_icone_marchio.py` ci sono, non serve partire dal ramo `f/icone-marchio-138`.

## Pezzo → repo/strumento che lo fa già
| Pezzo | Chi lo fa già | Nota |
|---|---|---|
| Icona nostra | `assets/shiftanything/icon.png` (1024 px) + `packaging/icons.sh` (#154) | fonte unica |
| Comporre immagini | Pillow (già usata da `packaging/macos/dmg/generate.py` e da `icons.sh`) | |
| SVG → pixel | `resvg` (linebender/resvg, MPL-2.0, ≈3.000 stelle, già richiesto dal README del DMG) | installato in `temp/` (ignorata), non nella repo |
| TIFF HiDPI e `.DS_Store` del DMG | `packaging/macos/dmg/generate.py` (+ `ds_store`, `mac_alias`) | già esiste; riproduce byte per byte il TIFF del base (provato) |
| Arte dell'installer MSI | `New-InstallerArt` in `packaging/windows/package.ps1` (System.Drawing, solo Windows) | si modifica; per vederla qui c'è un'anteprima con Pillow |
| Registro di hash vietati e controllo | `tools/icone-artcraft-vietate.json` + `test_icone_marchio.py` (#154) | si estende |

## Superfici (lette nel codice)
| Superficie | Prima | Dopo |
|---|---|---|
| Sfondo DMG: `background.svg` e `background.tiff` | marchio «A» nero su blu | l'icona Sh*ftAnything come badge arrotondato su pannello blu notte (#101952); testo e griglia restano; tavolozza TIFF a 192 colori |
| Arte MSI: `package.ps1` | logo bianco ArtCraft | il nome «Sh*ftAnything» scritto col carattere già caricato |
| Finestra «È uscita una versione»: `dialogs.rs` + `icons.rs` | «A» blu | `launcher_mark()`: l'icona nostra a 128 px |
| `icons.rs` `artcraft_logo()` e `ARTCRAFT_LOGO_ASPECT` | funzione mai chiamata | cancellate |
| `assets/nightly-icons/artcraft-launcher.png` | «A» su blu notte | l'icona nostra come badge sullo stesso blu notte, da `packaging/nightly-launcher-icon.py`; `SOURCES.json` e `ATTRIBUTION.md` |
Resta `docs/brand/` (il permesso lo ammette «come parte di copie del repository») e il testo «ArtCraft Launcher» (nome, non disegno; fuori dal ticket, ticket a parte).

## Il controllo (test)
`test_icone_marchio.py`:
1. la lista delle superfici ArtCraft note (4 file) è vuota: nessun file di `packaging/`, `apps/`, `crates/`, `.github/`, `xtask/` nomina `artcraft-mark`/`artcraft-logo`;
2. nessun `include_*` o script legge `docs/brand` (fuori dai commenti);
3. gli hash del vecchio `background.tiff`, `background.svg` e nightly entrano in `icone-artcraft-vietate.json`; i file di oggi non li hanno;
4. lo sfondo del DMG nomina l'icona nostra; `package.ps1` non disegna nessuna immagine di ArtCraft; `SOURCES.json` del nightly ha gli hash giusti; l'anteprima dell'MSI e `package.ps1` disegnano le stesse app.
Limite: guarda file, hash e testi, non i pixel; il confronto di pixel è stato scartato dalla critica (posizione e scala ignote, nessun PNG dentro i TIFF). I bitmap dell'MSI si disegnano solo a Windows.

## Provenienza di `assets/shiftanything/icon.png`
La licenza si scrive solo se la storia la contiene. `git log --follow`: il file entra in `b9c40c08` (26 nov 2026, Lorenzo) e cambia in `45d70662` (27 nov); i messaggi non dicono origine né licenza. `ATTRIBUTION.md` dice già «fornita dall'operatore». Non la invento: la porta la regia (ordine del 29 nov).

## Prova dal vivo e limiti
Si generano con gli strumenti della repo; si mostrano solo le immagini dei pacchetti (`docs/verification/marchio-artcraft-151/`, provenienza in `media-provenance.json`). **L'arte dell'MSI** non si può generare con System.Drawing qui: si mostra l'anteprima di `packaging/windows/installer-art-preview.py` (stessa geometria), dichiarata tale; l'MSI costruito non è provato su Windows e lo proverà un lotto sulla VM Windows dell'AX42 (ordine del 29 nov).

## Criteri di finito
Test Python verdi (senza le modifiche falliscono 6 su 6 i nuovi); `cargo fmt/clippy/test -p artcraft-launcher-ui-egui`, `cargo xtask wasm`; immagini lette una per una; PR con le immagini e la provenienza.
