# SHIFTER, Trova app e Kit nascono dal catalogo (#15)

Prova del 29 novembre 2026 su VPS2 (Ubuntu 24.04 x86_64). «Prima» = commit `c1dd2be2`, «dopo» = ramo `f/funzioni-dal-catalogo-15`.

## Come sono prese le catture

Le pagine vere `it.html` e `en.html` dell'app Tauri (codice `frontend/` di ciascun commit) in Google Chrome 156 headless, 1440 px
di larghezza, sistema operativo simulato Linux. Come nelle prove di #46 e #39, `window.__TAURI__` è simulato: i comandi
(`catalog_snapshot`, `discovery_data`, `shifter_workspace`, `compare_shifter`, `native_snapshot`) rispondono dai file di dati del
commit, con le stesse regole del codice Rust (`discovery.rs`, punteggi di `tools/shifter.py`, già provati uguali al Rust da
`tools/verify_shifter.py`). Non è la finestra WebKit vera: su VPS2 mancano i pacchetti `-dev` di WebKitGTK per un'app costruita con
Tauri. Ogni PNG è stato aperto e letto.

Stesse azioni prima e dopo, in italiano e in inglese: Trova app con la domanda scritta «Vorrei scrivere in tutte le app dettando»,
poi con «photoshop», «okular» e «ebook2audiobook»; Kit di lavoro, fase «Consegna e revisione PDF» del kit Designer; SH*FTER, Adobe Acrobat Pro con le
5 funzioni selezionate.

## Cosa si vede

| Cattura | Prima | Dopo |
| --- | --- | --- |
| Domanda scritta (`trova-0`) | 3 risultati: Handy, OpenWhispr, Whispering | stessi 3 risultati e stesso ordine (in inglese il file è identico byte per byte; in italiano differisce di pochi pixel nell'intestazione in alto a destra) |
| «photoshop» (`trova-1`) | «Nessuna corrispondenza» | 4 risultati (PhotoCraft, Upscayl, GIMP, Krita), motivo «Nel catalogo come alternativa a Adobe Photoshop» |
| «ebook2audiobook» (`trova-3`) | 1 risultato (calibre, dalla domanda sugli ebook) | 2 risultati: calibre e ebook2audiobook («Corrisponde al nome»): la domanda che risponde non nasconde più l'app trovata per nome |
| «okular» (`trova-2`) | «Nessuna corrispondenza» | 1 risultato: Okular |
| Kit, «Consegna e revisione PDF» (`kit-revisione-pdf`) | Okular e PDF Arranger | solo Okular: PDF Arranger è confermato su unire e dividere, non su annotare |
| SH*FTER, Acrobat Pro (`shifter-acrobat`) | 7 app, PDF4QT 60% in testa | identica byte per byte |

File: `before-<lingua>-<cattura>.png` e `after-<lingua>-<cattura>.png`, con lingua `it` o `en`.

## Cosa non è provato dal vivo

- La finestra Tauri vera (WebKitGTK) e le catture su macOS e Windows.
- I comandi Rust `discovery_data` e `compare_shifter` dentro la finestra: nelle catture rispondono dal server di prova. I loro test Rust (`cargo test -p shiftanything-tauri-proof`, 33 + 1) sono passati su VPS2 con il sysroot di WebKitGTK già presente.

## Come ripetere

`python3 tools/funzioni_catalogo.py verifica` (i tre file coincidono col catalogo), `node --test tools/tests/test_find_match.mjs`
(591 schede raggiungibili per nome), `cargo test -p artcraft-launcher-core funzioni` (regole ricalcolate in Rust). Gli script di
cattura non sono nel repo: hanno percorsi fissi di sessione.
