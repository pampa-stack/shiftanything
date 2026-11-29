# Piano: il motore di EE come app di Prompticraft (#120)

Fase 3/9, 29 novembre 2026. Base `f/pro-371-next-verification` (77ce7be). Spec: [spec.md](spec.md). Questo piano descrive il lavoro che **segue** la decisione di Pampa; in questo passo si scrivono solo documenti e prove. Versione 2: dopo la critica ([critica.md](critica.md)).

## Pezzo → repo che lo fa già

La tabella completa è nella [spec](spec.md#pezzo--repo-che-lo-fa-già). Per il piano contano questi riusi, **e le mancanze verificate nel codice**:

| Pezzo | Chi lo fa già | Dove, e cosa manca |
|---|---|---|
| Motore di spiegazione | `AsyncFuncAI/deepwiki-open` (MIT, 18.520 stelle, commit `327da973`) | da pacchettizzare |
| Scaricare, verificare con `SHA256SUMS.txt`, installare, aggiornare, togliere | motore di installazione del launcher | `crates/native/src/install.rs`, `crates/core/src/release.rs`, `crates/core/src/platform.rs`. **Ogni app ha la sua ricetta nel codice** (tabelle per sistema, sotto) |
| Scaricare con tetto e senza reindirizzamenti liberi | `Http::get_bytes_with` | `crates/native/src/http.rs`. **`github_release_cdn` ammette solo `release-assets.githubusercontent.com`**: `codeload.github.com` no |
| Estrarre un archivio senza uscire dalla cartella | `crates/native/src/install/archive_tree.rs` | **solo `.tar.xz`, solo Unix, solo Umi-OCR, con lo `xz` di sistema**: non basta |
| Numeri casuali per la chiave dell'avvio | `getrandom` 0.3 | già dipendenza di `crates/native` |
| Portachiavi per la chiave di un provider cloud | `keyring` (schema di `specs/chiave-api-14`) | **non è ancora in nessun `Cargo.toml`** |
| Guardia del motore | nostra, Python | `specs/explaincraft/prova/guardia_motore.py` (prototipo, 21 test, 15 mutazioni) |
| Ambiente Python per sistema da un lock con hash | `uv pip install --require-hashes --only-binary :all: --python-platform …` | solo in costruzione |

## Pezzi

**A. Repo del motore** (da creare solo dopo l'ok di Pampa e il controllo del marchio; nulla viene creato in questo passo)
- Fork con attribuzione MIT di `AsyncFuncAI/deepwiki-open`. Si tiene la storia di upstream; le nostre modifiche stanno **in una cartella a parte** (`explain-engine/`) più al massimo 1–2 patch piccole in `patches/`, così un aggiornamento di upstream si fonde senza conflitti.
- `LICENSE` di upstream invariata; `NOTICE` con «Copyright (c) 2024 Sheing Ng» e la nostra riga; `UPSTREAM` con il commit fissato.
- `explain-engine/`: `guardia_motore.py` (dal prototipo), `avvio` (legge la chiave dall'ingresso, sceglie la porta, scrive una riga `{"ready":true,"port":N}`), `config/` (`embedder.json` con `nomic-embed-text:latest`, `generator.json` con `ollama` e solo i modelli fissati, `repo.json`).
- Lock: `requirements.txt` generato da `api/poetry.lock` con `lock_to_requirements.py` (in `prova/`), tutti gli hash. **Si tolgono** `pytest`, `pluggy`, `iniconfig`, `pytest-asyncio` (6 MiB, non servono a runtime) e le cartelle `tests/` dei pacchetti.
- Costruzione per sistema da un runner Linux con `uv pip install --only-binary :all: --python-platform …` per x86_64 Linux, Windows x64 e macOS arm64 (le ruote ci sono per i 23 pacchetti nativi, `prova/ruote_per_piattaforma.py`). `langid` si compila una volta (Python puro). **Precompilare i `.pyc`** e avviare con `PYTHONDONTWRITEBYTECODE=1`.
- Dati e log: tutto sotto la `home/` dell'app (`HOME` su Linux e macOS, **`APPDATA` su Windows**: `adalflow` scrive in `%APPDATA%\adalflow`), `LOG_FILE_PATH` nella stessa cartella, mai dentro l'albero installato.
- Versione: una `semver` nostra (`0.1.0`) nel nome dei file e nel tag; il commit di upstream sta nelle note di rilascio e in `UPSTREAM`. Upstream non ha tag, e il launcher vuole `semver` (`version::parse`).
- File di rilascio e `SHA256SUMS.txt`: vedi pezzo B (il formato dipende dal sistema).
- Le modifiche a `.github/workflows/` vanno in una PR a sé (regola 17 di `AGENTS.md`).

**B. Launcher: voce di catalogo e ricetta** (verificato nel codice; **non è «senza codice nuovo»**)
- **Dove vive la voce.** `crates/core/curated.json` è un import editoriale di Promptica (`ATTRIBUTION.md`): una voce aggiunta a mano può sparire al prossimo import. Il DESIGN la mette in Prompticraft, non in App. Da decidere: un file di voci nostre che l'import non tocca. In ogni caso: costante in `crates/core/src/curated.rs`; id nell'HTML (`apps/shiftanything-tauri-proof/build.rs` pretende `data-app` ×2 e un `template` per ogni id, e il catalogo firmato porta anche le piattaforme verificate, vedi `specs/catalogo-separato/spec.md`).
- **Linux x64.** `PackageKind::TarGz` si offre solo quando il launcher gira come Flatpak (`install.rs:1937-1956`): non è la via. La via è **AppImage** (`default_kinds` di Linux): voce in `qualified_linux_appimage_recipe` con un nome di file fisso (`explain-engine-linux-x86_64.AppImage`, come Termix e ORCA) e `qualified_linux_appimage_asset`; tag `v{versione}`; `size` e `sha256` dalla pubblicazione. Poi `verified-platforms.json`. Il pacchetto è un AppImage con Python e motore dentro. Un'alternativa è una cartella `TarXz` con `ArchiveLayout` come Umi-OCR (`pending.rs`): più codice.
- **Windows x64.** `PortableZip` non basta: `portable.rs` ha `MAX_FILES = 10_000` e il solo ambiente ha 9.941 file senza i `__pycache__` (13.224 con), più il Python; e `install.rs:660` pretende che la versione nella risorsa PE dell'eseguibile sia quella della release. La via è un **MSI** (`windows_msi_recipe` con l'editore, firmato) o ridurre i file (un solo archivio per i `.py` e `.pyd` a parte): da decidere con una prova.
- **macOS arm64.** Due strade, entrambe con codice nuovo e `mac_team` del team Promptica. (a) Un `.zip` con **nome di file fisso** e tag `v{versione}`, come KeyCastr: un riconoscitore in `reviewed_mac_archive` (`keycastr_mac_asset` fa da modello). Le ricevute per tag di `reviewed_assets` vincolano **solo se esistono** (`is_none_or`, `release.rs:1535-1537`): una release nuova del motore **non** richiede una release del launcher. (b) Un `.dmg` con `community_dmg_format` (prefisso e suffisso del nome). App firmata, notarizzata, ogni libreria dentro firmata, senza Dock (`LSUIElement`); il motore si avvia dal binario dentro il bundle, non da `open`, perché la chiave arrivi sullo standard input.
- **Stima.** Non in giorni: le decisioni (voce, MSI o ridotto, DMG) cambiano il lavoro di un ordine di grandezza. Dimensione relativa: voce e HTML **S**; Linux AppImage **M** (due tabelle e un ciclo di prova); Windows **L** (MSI o file ridotti, firma, Defender); macOS **L** (firma di ogni libreria, DMG, notarizzazione).
- `verified-platforms.json`: l'id entra per piattaforma **solo dopo** il ciclo completo (installa, apri, aggiorna, riapri, togli, dati tenuti).
- **Togliere l'app**: oggi `linux::remove_tree` tiene `home/`. Qui `home/` contiene copie del codice dell'utente e indici: la rimozione deve chiedere se cancellarli.
- «Apri»: il motore non ha finestra; `delivery` ammette solo `desktop`, `self-hosted`, `web`. Cosa mostra la scheda lo decide il design.
- Ollama: la voce `ollama` c'è ma è installabile solo su macOS arm64. Su Linux e Windows EE spiega come installarlo; estendere la ricetta è un lavoro a parte.

**C. EE: il modulo che chiama il motore** (Rust, in `crates/native`; logica pura in `crates/core`)
1. **Rilevare**: motore installato; Ollama in ascolto su `127.0.0.1` (la porta di base 11434, o quella che l'utente ha detto) con `GET /api/tags`; per ogni modello `GET /api/show`: deve essere **locale** (nessun `remote_host`) e con il digest atteso. Un modello che non c'è o non è quello atteso blocca il compito, con la causa detta.
2. **Scaricare il sorgente**: **codice nuovo.** Regola scritta in `docs/install-sources.md`: solo `https://github.com/<proprietario>/<repo>` pubblico (e `codeload.github.com`), forma `/archive/<sha>.tar.gz`, tetto di dimensione e di file, nessun reindirizzamento libero, nessuna credenziale, il commit risolto da EE e registrato. **Estrattore nuovo** (`.tar.gz` su tre sistemi): rifiuta link simbolici, collegamenti fisici, dispositivi, percorsi assoluti e `..`; tetti di byte e di file; su Windows i nomi riservati. La guardia ripete il controllo dei link.
3. **Avviare il motore**: ambiente **costruito da zero** (`env_clear` più un elenco: `HOME`/`APPDATA`, `LOG_FILE_PATH`, `DEEPWIKI_EMBEDDER_TYPE=ollama`, `DEEPWIKI_CONFIG_DIR`, `NODE_ENV=production`), cartella di lavoro fissa; chiave casuale da 32 byte (`getrandom`) sull'ingresso standard; porta libera; attesa della riga `ready`. Mai in riga di comando né in un file.
4. **Chiamare**: con un controllo di `/health` che non basta da solo: nella prova 3 ha sempre risposto (peggiore 0,9 s su 2.434), ma nella prima prova una richiesta di stato è scaduta a 60 s durante lo stallo del modello: EE guarda anche il processo e lo stato del compito, e non dà per morto il motore per una risposta lenta. Per ogni parte e livello, `POST /chat/completions/stream` con una domanda nostra; il motore cerca nell'indice e risponde. Prima passa dall'indice (`POST /repo/prepare`, evento SSE `done`). `GET /wiki/tasks` resta per chi vuole la wiki intera di upstream.
5. **Le domande** (6 più le FAQ del livello base): i prompt sono dati nostri, versionati, in inglese e italiano; si assemblano in Logica, Codice, Design system. **Codice e prompt nuovi**: va stimato e provato per qualità in italiano con il modello fissato prima di promettere la sezione.
6. **Salvare** nella cache di EE con la provenienza: repo, **commit**, versione del motore, modello (con digest), modalità (locale o chiave dell'utente), data. Mostrare il Markdown **senza HTML grezzo**, con collegamenti solo `https`.
7. **Fermare** il motore dopo 10 minuti senza lavoro e alla chiusura; se muore durante un compito, mostrare la causa dalla sua uscita e dalla risposta di Ollama.
8. **Dati**: «Cancella i dati di {name}» cancella sorgenti, indici, wiki e log della `home/` del motore.
9. **Testi della regola di Pampa**, da `NAME` in un solo punto, inclusa la frase «{name} non è un prodotto ArtCraft» richiesta da DESIGN.md.

**D. Aggiornamento**
- Il motore si aggiorna come ogni app: il launcher vede la release nuova, scarica, verifica `SHA256SUMS.txt`, sostituisce l'app; la `home/` resta. Gli indici di una versione vecchia del motore: la versione del motore entra nel nome della cartella dell'indice, EE cancella quelli vecchi.
- «Release nuova, spiegazione rifatta» (#120): la provenienza di una spiegazione include versione del motore e modello; EE propone di rifarla quando il commit del repo o il motore cambiano.
- Il commit fissato di upstream si muove con una PR di rigenerazione del lock, letta da una persona, con la prova su hexyl e la guardia che passa. **Lo script che apre la PR ha bisogno dell'ok dell'operatore** (regola 4 di `AGENTS.md`: non si pubblica da soli).

## Prove per dire «fatto»

1. Guardia: `test_guardia.py` (21 test) e `mutazioni.py` (15 mutazioni) con l'ambiente del motore; prova dal vivo (401, 421, 403, 404, 400); **prova dentro uvicorn** con una connessione asincrona fuori da loopback.
2. Rete: una generazione completa con la guardia corretta e la registrazione delle `connect()`: solo loopback.
3. Ciclo di ogni piattaforma sul computer vero (Linux; Mac; Windows VM quando libera): installa, avvia, genera su hexyl con un modello locale, aggiorna, togli; dati cancellati a richiesta.
4. Un test del contratto con un Ollama finto (risposte fisse per struttura, pagine e domande): la CI non scarica 1,7 GB di modelli e non dipende dalla velocità della CPU.
5. Licenze: ogni pacchetto che entra, con `licenze_pacchetti.py`; `ATTRIBUTION.md` e `NOTICE` con le righe; la decisione sulle licenze (rischio 9) **prima** di spedire.
6. Un computer **senza `git`** e un **Windows con `%APPDATA%` in un profilo roaming**: prove a parte.

## Alternative

| | Cosa | Perché sì o no |
|---|---|---|
| **1** | Pacchetto con Python incluso (proposta) | Funziona su un computer senza Python, con checksum nostri. Blocco: licenze (spec, rischio 9); peso (circa 120–130 MiB compressi per sistema, più Ollama 1,6 GiB e i modelli 1,7 GB); un Windows con troppi file per il portatile. |
| 2 | Chiedere Python e `uv` all'utente e installare le dipendenze al primo avvio | Niente Python da spedire, ma scarica pacchetti da PyPI al primo uso: salta il modello «release con SHA256SUMS», e richiede Python sul computer. Solo per lo sviluppo. |
| 3 | Docker | Non c'è sui computer degli utenti; scartato. |
| 4 | Riscrivere in Rust indice, ricerca e domande dentro EE, usando Ollama direttamente | Niente Python, niente blocco licenze, peso minimo. Costo: più righe nostre e perdita dei miglioramenti di upstream. È la via d'uscita se le licenze non passano; contraddice la decisione 1 del commento, quindi la decide Pampa. |
| 5 | Solo spiegazioni già pronte e chiave dell'utente, senza motore locale | Più leggero, ma tradisce «tutto in locale» per i repo fuori catalogo. |

## Rischi del piano

1. **Tempi.** Sulla CPU di questa macchina (tetto di 2 CPU) un repo da 22 file richiede **40,7 minuti** con la configurazione leggera (indicizzazione 3 min, struttura 7 min, 5 pagine da 6 min; con quella di upstream nemmeno la struttura finisce in 13 minuti): la modalità locale è per i repo fuori catalogo, non per l'uso corrente. Il lavoro di notte con un modello con quota (decisione 2) è il percorso normale.
2. **Tre sistemi, tre firme, tre ricette.** Windows e macOS vanno fatti sui computer veri e hanno decisioni aperte (MSI, DMG); da stimare per ultimi, dopo il ciclo Linux.
3. **Ollama non installabile ovunque.** EE funziona solo se l'utente ha Ollama (Linux, Windows) o lo installa dal catalogo (macOS).
4. **Upstream cambia rotta.** Mitigazione: commit fissato, modifiche nostre fuori dal codice, interfaccia di EE ridotta a 5 chiamate.
5. **La guardia di rete non è un sandbox** e l'Ollama dell'utente è fuori controllo: va scritto così nei documenti e nell'interfaccia.
6. **La qualità dei due livelli è un'incognita.** Non è colla ma il cuore del ticket; va provata prima di costruire il resto.

## Compiti

1. **Pampa decide** (dopo la spec): sistemi della v1; le licenze (RFC, o via d'uscita 4); creare il repo; il controllo del marchio (ExplainCraft, Prompticraft, e il nome «Explain Everything»); dove vive la voce di catalogo; Ollama remoto.
2. Repo del motore: `explain-engine/` (guardia, avvio, configurazione), lock, costruzione per Linux x64; ciclo Linux.
3. Voce di catalogo e ricetta Linux (AppImage); ciclo Linux dal launcher.
4. Modulo EE: rilevare, scaricare (regola e estrattore nuovi), avviare, domandare, salvare con la provenienza; test del contratto con un Ollama finto; prova di qualità dei prompt.
5. macOS arm64 (DMG, firma, notarizzazione), poi Windows x64 (MSI o file ridotti; prova con Defender).
6. Collegare l'interfaccia secondo il DESIGN di #119.
