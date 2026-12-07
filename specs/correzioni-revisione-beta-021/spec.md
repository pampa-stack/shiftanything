# Specifica: piccole correzioni dalla revisione della beta 0.21 (#31)

Fase 2/9. Mandato di SHIFTANYTHING - MAIN, issue #31. Base: `f/pro-371-next-verification` (d7c7af6). Ramo: `f/correzioni-revisione-beta-021`.

## Pezzo → repo che lo fa già

| Pezzo | Repo o libreria | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Tempo massimo senza byte | `reqwest::ClientBuilder::read_timeout` (seanmonstar/reqwest) | 11.984 · 23 nov 2026 · Apache-2.0 (doppia MIT nel crate) | 0.13.4 già nel `Cargo.lock`, usata da `tauri-plugin-updater` 2.12.0 |
| Limite di lettura dopo la fine | `std::io::Read::take` | libreria standard | — |
| Lettura dell'archivio | `tar` 0.4.46 (composefs/tar-rs, ex alexcrichton) | 748 · 24 nov 2026 · Apache-2.0 (doppia MIT nel crate) · già nel lock | `crates/native` |

Nessun codice nuovo che rifaccia ciò che queste fanno già.

## I 4 punti e il criterio di finito

1. **Dati di Umi-OCR.** Un aggiornamento e una rimozione conservano tutto ciò che la documentazione di Umi-OCR (v2.1.5, commit 83173ef) indica come dell'utente:
   - `UmiOCR-data/.settings` (docs/README_CLI.md: «il file di configurazione»);
   - `UmiOCR-data/.pre_settings` (lingua, porta, OpenGL; `utils/pre_configs.py`);
   - `UmiOCR-data/themes.json` (il file dei temi, esterno al programma: README, elenco funzioni; `utils/theme_connector.py`);
   - i plugin che l'utente aggiunge in `UmiOCR-data/plugins/<nome>` (README di Umi-OCR_plugins: «解压，放置于 UmiOCR-data/plugins»), tutti tranne `linux_x64_PaddleOCR-json_v141`, che è nell'archivio (verificato su v2.1.4 e v2.1.5, hash uguali alle ricevute).
   Fuori: `logs/` (diagnostica, non documentata come dato dell'utente) e i modelli aggiunti dentro il plugin incluso (nessuna istruzione nella documentazione per Linux).
   *Fallisce prima:* un test che installa, aggiunge `themes.json` modificato e un plugin dell'utente con file annidati, aggiorna e rimuove.
2. **Aggiornamento del launcher su linea lenta.** Il limite di 180 s sul tempo totale diventa: nessun byte per 30 s (`read_timeout`) più un tetto totale di 30 minuti, solo per non lasciare crescere la memoria senza fine. *Fallisce prima:* un server che manda un pezzo ogni poco e dura più del vecchio limite totale; e uno che si ferma.
3. **Estrazione tar.** Dopo la fine dell'archivio si leggono al massimo 1 MiB (un archivio tar finisce con 10 KiB di zeri). Oltre: errore, copia installata intatta. *Fallisce prima:* archivio con dati in coda e sorgente infinita.
4. **Test.** Quelli di `archive_tree.rs`, `signed.rs`, `pending.rs` che non provano ciò che dice il nome si correggono (rinominati o rafforzati, mai tolti); nuovi test sui limiti `MAX_ENTRIES` e `MAX_UNPACKED_BYTES` e un caso positivo di `channel()`.

Se un punto è già risolto sul ramo, lo dimostra un test e si scrive nella PR. Già risolti e fuori da questo lavoro: i Medium 1 e 2 della revisione (copia in cartella di root nel pacchetto deb; cartelle in sola lettura).

## Fuori da questo lavoro

Medium 3 (Termix legato a due tag). Nessun codice della release R = `32a0dde`.
