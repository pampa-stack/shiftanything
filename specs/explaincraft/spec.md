# Specifica: il motore di EE come app di Prompticraft, ExplainCraft (#120)

Fase 2/9, 29 novembre 2026. Mandato di SHIFTANYTHING - MAIN, issue #120 (con il commento delle decisioni tecniche). Base: `f/pro-371-next-verification` (77ce7be, con il DESIGN.md di #119). Ramo: `f/explaincraft-spec`. Questo passo produce solo documenti e script di prova: nessun repo creato, niente pubblicato.

**Il nome.** Pampa ha scelto **ExplainCraft** (29 nov). Resta valido finché il controllo dei registri di marchio (USPTO, EUIPO/TMview, WIPO) non è fatto a mano: `specs/sezioni-nuove/DESIGN.md` («Nome ExplainCraft») dice che non è stato eseguito. Per questo il nome sta in **un solo punto** (sezione «Il nome in un solo punto») e nessun repo, pacchetto o file di rilascio con il nome nasce prima di quel controllo.

## Pezzo → repo che lo fa già

| Pezzo | Repo o libreria | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Generare la spiegazione di un repo (clone, indice, struttura, pagine, API) | `AsyncFuncAI/deepwiki-open` | 18.520 · 26 nov 2026 · MIT | nuova: è il motore scelto da Pampa (#120) |
| Modello locale (generazione e incorporamenti) | `ollama/ollama` v0.40.19 | 188.497 · 29 nov 2026 · MIT | nel catalogo con id `ollama`; il launcher lo installa **solo su macOS arm64** (`verified-platforms.json`); su Linux x64 e Windows x64 no |
| Libreria RAG del motore (`adalflow` 1.1.3) | `SylphAI-Inc/AdalFlow` | 4.236 · 1 nov 2026 · MIT | dentro il lock di deepwiki-open |
| Indice vettoriale (`faiss-cpu` 1.14.3) | `facebookresearch/faiss` | 41.964 · 27 nov 2026 · MIT | dentro il lock di deepwiki-open |
| Python che si sposta con il pacchetto | `astral-sh/python-build-standalone` | 4.580 · 24 nov 2026 · MPL-2.0 (gli script); dentro c'è CPython (PSF-2.0) e altre librerie | nuova, solo nel pacchetto. **Licenze da decidere**, rischio 9 |
| Ambiente da lock con hash, per sistema | `astral-sh/uv` 0.13.10 | 92.712 · 28 nov 2026 · Apache-2.0 / MIT | solo in costruzione; non si spedisce |
| Scaricare, verificare con `SHA256SUMS.txt`, installare, aggiornare, togliere | motore di installazione del launcher: `crates/native/src/install.rs`, `crates/core/src/release.rs`, `crates/core/src/platform.rs` | nostro | già qui, ma **ogni app vuole la sua ricetta nel codice** (vedi piano, pezzo B) |
| Scaricare il sorgente di un repo e estrarlo senza link | `archive_tree.rs` (solo `.tar.xz`, solo Unix, solo Umi-OCR) e `github_release_cdn` (solo `release-assets.githubusercontent.com`) | nostro | **non copre il caso**: serve un estrattore nuovo e un host nuovo (rischio 10) |
| Chiave per avvio, controllo di `Host`, `Origin`, solo loopback | ispirata a `specs/chiave-api-14/spec.md` (non identica: vedi «La guardia») | nostro | riscritta in Python in `prova/guardia_motore.py` |
| Firma del file delle spiegazioni | `crates/core/src/hosted_catalog.rs`, `shift_catalog.rs` (Ed25519) | nostro | già qui; fuori da questo lavoro |

Scartati o non adottati (letti i README, non il codice):
- `AIDotNet/OpenDeepWiki` (3.677 · 23 ott 2026 · MIT): server ASP.NET Core su .NET 10 con console di amministrazione, utenti e SQLite o PostgreSQL. Pensato per un servizio, non per un computer personale.
- `The-Pocket/PocketFlow-Tutorial-Codebase-Knowledge` (12.776 · 31 mag 2026 · MIT): un esempio di flusso con script, non un servizio con un'API; l'ultimo commit è al limite dei 6 mesi.
- `coderamp-labs/gitingest` (16.202 · MIT) e `yamadashy/repomix` (29.503 · MIT): impacchettano il codice in un testo, non lo spiegano.

Il codice nostro nuovo non è solo colla: la guardia, lo script di avvio, un estrattore di archivi, la ricetta di ogni sistema nel launcher, e il modulo di EE (che include un livello di prompt per i due livelli, rischio 11). Il motore non si riscrive.

## Cosa fa il motore (letto alla fonte)

Commit letto: **`327da9735eac38b2a035c5e319872a14ce96e1a7`** (26 nov 2026, «fix: read GBK source files in codemap…»). Upstream **non ha né release né tag** (`gh api …/releases` e `…/tags` vuoti): la «release fissata» è questo commit.

| Fatto | Dove |
|---|---|
| Licenza MIT, copyright «Sheing Ng» 2024 | `LICENSE` |
| Due parti: backend Python (FastAPI) e frontend Next.js. **EE usa solo il backend**: la generazione intera sta nell'API (`POST /wiki/tasks`) | `api/routers/wiki.py:234`, `api/services/wiki/tasks.py` |
| Python `^3.11` (poetry), `.python-version` 3.12; 95 pacchetti nel lock del backend | `api/pyproject.toml`, `api/poetry.lock` |
| Avvio standard: `python -m api.main`, che ascolta su **`0.0.0.0`**, porta 8001 | `api/main.py:112` |
| CORS aperto a ogni origine, con credenziali | `api/main.py:58` |
| Nessuna chiave sull'API (un «codice di autorizzazione» serve solo a cancellare una wiki, spento di base) | `api/routers/auth.py`, `api/routers/wiki.py:180` |
| Incorporamenti di base: **OpenAI** (`DEEPWIKI_EMBEDDER_TYPE` vale «openai» se non detto); generatore di base: **Google** | `api/config.py:65`, `api/config/generator.json:2` |
| Provider del generatore: google, openai, openrouter, ollama, bedrock, azure, dashscope, anthropic (via Bedrock), litellm; incorporamenti: openai, ollama, google, bedrock | `api/config/generator.json`, `embedder.json`, `config.py` (`_DEFAULT_PROVIDER_MAP`) |
| Modello locale previsto: Ollama con `nomic-embed-text` (incorporamenti) e `qwen3:1.7b` (testo); in elenco anche `llama3:8b`, `qwen3:8b` | `Ollama-instruction.md`, `generator.json` |
| `load_dotenv()` all'avvio: legge un `.env` risalendo dalla cartella del codice fino alla radice, quindi anche uno dell'utente | `api/main.py:11` |
| Le chiavi dei provider si leggono dall'ambiente del processo (`OPENAI_API_KEY`, `GOOGLE_API_KEY`, `AWS_*`…) e un proxy dell'ambiente vale per le richieste | `api/config.py:29-57` |
| Clone con `git clone --depth=1 --single-branch` tramite GitPython: l'import fallisce se `git` non c'è, salvo `GIT_PYTHON_REFRESH=quiet` | `api/repository.py:202` |
| Dati su disco nella radice di `adalflow`: `~/.adalflow` su Linux e macOS, **`%APPDATA%\adalflow` (profilo roaming) su Windows** | `adalflow/utils/global_config.py` |
| Log di base in `api/logs/application.log` dentro l'albero del codice (10 MB × 5) | `api/logger.py:97-100` |
| Un repo scaricato o estratto è letto con `rglob` e `is_file()`: **segue i link simbolici**, quindi un `docs/a.md → ~/.aws/credentials` entra nell'indice | `api/config.py:518-520` |
| Telemetria: nessuna nel codice Python | ricerca sul codice |
| Il README principale rimanda a un prodotto ospitato («Grok Wiki», grok-wiki.com) come «2.0» | `README.md` |
| Salute: 72 contributori, un autore principale (77 commit), 19 commit negli ultimi 90 giorni, 214 issue aperte (49 citano Ollama, 8 Windows) e 77 PR aperte, nessun avviso di sicurezza pubblicato | GitHub, 29 nov 2026 |

Il percorso dell'API che serve a EE (tutto il resto va chiuso, vedi «La guardia»):

1. `POST /wiki/tasks` con `{repo_url, type, owner, repo, provider, model, language, comprehensive}` → `{task_id, created|joined|from_cache}`.
2. `GET /wiki/tasks/{id}` (stato `pending`, `indexing`, `determining_structure`, `generating`, `completed`, `failed`; pagine fatte e totali) oppure `GET /wiki/tasks/{id}/stream` (SSE).
3. `GET /api/wiki_cache?owner=&repo=&repo_type=&language=` → struttura e pagine in Markdown, ciascuna con `filePaths` e `relatedPages`.
4. `GET /health`.
5. In alternativa alla wiki intera: `POST /chat/completions/stream` con una domanda: il motore cerca nei pezzi indicizzati e risponde (vedi «Cosa il motore non fa»).

## Cosa il motore non fa (e va aggiunto)

Letto in `api/services/wiki/prompts.py` e `content.py`, e confrontato con il DESIGN.md di #119 (EE: Logica · Codice · Design system, a livello «Base · non tecnico» e «Avanzato · tecnico», con 3 domande frequenti nel base).

| Il ticket e il design chiedono | Il motore |
|---|---|
| Due livelli: **base** (non tecnico) e **avanzato** (tecnico) | Un livello solo, **per sviluppatori**: i prompt sono nel codice («technical wiki page… for other developers», `prompts.py:32,122`), non nella configurazione. Il livello base non esiste. |
| Le tre parti **Logica**, **Codice**, **Design system** | Genera una wiki di pagine a tema libero. Su hexyl (prova 3) le pagine sono: Overview, Installation & Configuration, Features & Architecture, Changelog & History, Contributing. Nessun passaggio dedicato al design system. |
| Ogni spiegazione cita i file **e il commit** (decisione 2 del commento) | Cita i file (`filePaths` e un blocco `<details>` in testa a ogni pagina). Con `type=github` i link usano il **ramo** predefinito; con `type=local` i link sono percorsi nudi (`api/services/wiki/content.py:40-42`). Il commit non è mai registrato. |
| Spiegazioni in **italiano** e inglese (DESIGN: tutte e due le lingue) | L'italiano non è fra le lingue di upstream (en, ja, zh, zh-tw, es, kr, vi, pt-br, fr, ru): una lingua sconosciuta diventa inglese. Per la strada «domanda» basta un `lang.json` nella nostra cartella di configurazione; per la wiki di upstream `LANGUAGE_NAMES` è nel codice (`prompts.py:7-18`) e serve una patch. |
| Mostrare il testo in sicurezza | Le pagine escono con HTML grezzo (`<details>`); il frontend di upstream lo mostra con `rehype-raw` (`src/components/Markdown.tsx:202`). |

Cosa si fa (piano, pezzo C): il commit lo conosce EE, che scarica l'archivio di quel commit e lo registra nella provenienza. Per le tre parti e i due livelli EE non usa il generatore di wiki ma **`POST /chat/completions/stream`**: una domanda nostra per ciascuna parte e livello (6 domande più le 3 FAQ), con la ricerca nell'indice del motore. Così tutto passa dal motore e dalla sua guardia (modelli ammessi, sola rete locale), invece di un secondo client dentro EE. Prova di una domanda in «Prova su questa macchina». Il costo è nuovo codice e nuovi prompt: non è colla (rischio 11).

## Cosa serve sul computer dell'utente

| | Linux (x64) | Windows (x64) | macOS (Apple silicon) |
|---|---|---|---|
| Motore (Python, pacchetti, codice) | tutto dentro il pacchetto; glibc ≥ 2.28 (limite di `tiktoken`) | tutto dentro il pacchetto | tutto dentro il pacchetto; **macOS 14 o più nuovo** (limite della ruota di `faiss-cpu` 1.14.3) |
| `git` | non serve **se** il motore parte con `GIT_PYTHON_REFRESH=quiet` e il sorgente lo scarica EE. Provato con le domande (prove 4 e 5, `PATH` vuoto); per `/wiki/tasks` letto nel codice (`detect_default_branch` ignora l'assenza di `git`), non provato | idem | idem |
| Ollama | installato e acceso più 2 modelli; il launcher non lo installa | idem | installabile dal catalogo (ricetta verificata) |
| Ruote precompilate per i 22 pacchetti con codice nativo | sì | sì (`uvloop` non c'è: il lock lo esclude) | sì |
| Solo sorgente | `langid` 1.1.6 (Python puro, nel lock con il solo hash del sorgente: `--only-binary :all:` lo rifiuta, serve `--no-binary langid` e una ruota costruita da noi con il suo hash) | idem | idem |
| Rete | GitHub (sorgente, scaricato da EE); registro dei modelli di Ollama la prima volta; **`openaipublic.blob.core.windows.net` al primo avvio per il vocabolario di `tiktoken`, se non è nel pacchetto** (rischio 16) | idem | idem |
| Porte | una porta in loopback scelta all'avvio; Ollama usa la sua (11434) | idem | idem |
| Dove scrive i dati | `~/.adalflow`: va spostata in una cartella di dati scelta da EE (variabile `HOME`) | **va fissata**: di base `%APPDATA%\adalflow` (roaming, si sincronizza nei domini aziendali); si sposta con `APPDATA` | `~/.adalflow`: come Linux |

Linux arm64 non è nel piano: i pacchetti hanno le ruote (`prova/ruote_per_piattaforma.py`), e `platform.rs` ha il token `linux-aarch64`, ma il piano costruisce solo x86_64 e `verified-platforms.json` ha per Linux solo x64.

**Requisiti minimi di una persona** (somma dei pesi misurati qui sotto): circa **5 GB di disco** (Ollama 2,5 GB, modelli 1,7 GB, motore 0,4 GB, più i repo) e **memoria**: circa **6 GB liberi** per la generazione locale (picco misurato 5,2 GiB = 5.335 MiB con il contesto ridotto a 8.192 token; il processo del solo modello occupa 2,3 GiB con contesto 8.192 e 4,9 GiB con quello di upstream, 32.000: `risultati/misura-ollama-ABC.json`). La somma delle memorie residenti include i pesi dei modelli, letti dal disco, e conta due volte le pagine condivise: è un limite alto. Il tempo dipende dalla CPU: vedi «Prova su questa macchina».

Pesi misurati su questa macchina (Linux x64):

| Cosa | Peso |
|---|---|
| Motore: ambiente Python con i 95 pacchetti del lock | 385 MiB su disco (353 MiB di pacchetti: `googleapiclient` 100, `faiss` 63, `numpy` 58, `botocore` 28, `grpc` 17, `uvloop` 16…); 13.224 file, 9.941 senza i `__pycache__` |
| Parti che non servono in locale e si potrebbero togliere | client cloud (google, boto, azure, anthropic) 169 MiB; `pytest`, `pluggy`, `iniconfig`, `pytest-asyncio` 6 MiB (il lock del motore li porta dentro, `adalflow` dipende da `pytest-asyncio`). Togliere i client cloud richiede una patch: sono importati all'avvio da `api/clients` |
| Motore compresso (tar.gz dei soli pacchetti, senza `__pycache__`) | 96,8 MiB (422 MiB non compresso con i `__pycache__` creati dall'uso). Più Python incluso (`python-build-standalone` 3.12.16, `install_only_stripped`): 21 MiB compresso per Windows x64, 24 macOS arm64, 33 Linux x64. **Circa 120–130 MiB per sistema.** Senza i client cloud, circa 50 MiB in meno |
| Frontend Next.js | non serve a EE; non misurato |
| Ollama | Linux amd64 1,54 GiB (1,65 GB) compresso, 2,5 GiB estratto (porta anche le librerie CUDA di NVIDIA, con la loro licenza, e quelle ROCm). macOS 180 MiB (tgz) o 221 MiB (zip). Windows 1,6 GiB |
| Modelli | `nomic-embed-text` 274 MB; `qwen3:1.7b` 1,4 GB (scaricati in 4,95 e 23,2 s su questa rete: tempi di `time` letti a terminale durante la preparazione, non registrati in un file) |
| Un repo piccolo (hexyl: 22 file, 12 letti) | sorgente 296 KB; indice 1,6 MB; wiki 20 KB di JSON (5 pagine) |

## Rischi

Numerati per rimandare da piano e critica. Per ognuno: cosa succede, come lo abbiamo visto, cosa si fa.

1. **Di base il codice dell'utente esce dal computer.** Senza configurazione i pezzi di codice vanno a OpenAI per gli incorporamenti e il testo si chiede a Google. Cura: il motore parte sempre con `DEEPWIKI_EMBEDDER_TYPE=ollama`, una cartella di configurazione nostra e un elenco chiuso di provider e di modelli (la guardia, qui sotto).
2. **L'API è aperta a tutta la rete e a ogni sito web.** `0.0.0.0`, CORS `*` con credenziali, nessuna chiave: un sito aperto nel browser o un altro computer della rete può far generare, leggere le wiki, usare la chiave dell'utente. In più `GET /local_repo/structure?path=` elenca i file di **qualsiasi** cartella e `GET /codemap/file?repo_url=<cartella>&type=local&file_path=` legge **qualsiasi** file sotto una cartella a scelta (la protezione contro `..` vale solo dentro la cartella data dal chiamante). *Provato dal vivo sul motore di upstream* (`prova/risultati/upstream-esposto.txt`): ascolta su `0.0.0.0`; risponde a `Origin: https://evil.example` con `access-control-allow-origin: https://evil.example` e `allow-credentials: true`; risponde a qualunque `Host`; elenca i file di una cartella e legge un file (`env.sh` della cartella di prova) **senza chiave**; offre `google` come provider di base. Cura: vedi «La guardia».
3. **Il caricamento del modello può bloccarsi e l'errore inganna.** Nella prova 1b il modello da 1,4 GB è rimasto 12 minuti in «loading model» (carico della macchina 19–22 su 16 thread); Ollama ha rinunciato («Load failed») e il motore ha segnato il compito `failed` con «No valid <wiki_structure> XML found in response», che non dice la causa. Alla ripresa lo stesso modello si carica in 4–5 secondi. Non riprodotto. EE deve mostrare la causa vera (la risposta di Ollama) e permettere di riprovare.
4. **Il controllo del modello Ollama sbaglia.** A questo commit `check_ollama_model_exists` confronta `nomic-embed-text` con il nome che Ollama elenca, `nomic-embed-text:latest` (`api/rag/rag.py:50`): il percorso Ollama della loro guida **fallisce subito**. *Provato.* Cura senza toccare il codice: una cartella di configurazione con il nome `nomic-embed-text:latest`. Da proporre anche a upstream.
5. **Contesto lungo e tetto di CPU rallentano molto la generazione locale.** Isolati con lo stesso modello e lo stesso prompt (`prova/misura_ollama.py`, `risultati/misura-ollama-*.json`; macchina condivisa, quindi ±20% di rumore): (a) *thread*: con prompt da 3.813 token, 8 thread (la scelta di Ollama, che conta i core fisici e non guarda il tetto di 2 CPU) dànno 66 token/s in lettura e 5,4 in scrittura; 2 thread dànno 82 e 9,8, cioè fino a **1,8 volte** in scrittura. (b) *lunghezza del prompt*: con 2 thread, da 3.813 a 13.462 token la lettura scende da 94 a 38 token/s e la scrittura da 12,3 a 3,4: **3,6 volte** più lenta. (c) *contesto*: 8.192 contro 32.000 non cambia la velocità ma raddoppia la memoria del modello (2,3 contro 4,9 GiB). La prova 2 (8 thread, prompt da ~13.700 token) scriveva a 0,76 token/s: la somma dei due effetti, con la macchina carica. Per una persona senza tetto di CPU i thread contano meno; il prompt lungo conta sempre. Per questo la configurazione di upstream (20 pezzi da ~350 parole per ogni richiesta) è la prima cosa da ridurre, e EE deve dire quanto ci vorrà prima di cominciare.
6. **Il motore è una dipendenza da un solo autore.** Nessuna release né tag; un autore principale; il README promuove un prodotto ospitato; 77 PR aperte. Per questo: commit fissato, nostre modifiche fuori dal codice di upstream, e interfaccia di EE ridotta a 5 chiamate così il motore si può cambiare.
7. **Altri buchi che un computer vero apre.** La guardia chiude solo ciò che il motore fa da solo. L'ambiente ereditato è un'altra via: un proxy in loopback (cntlm, Clash 127.0.0.1:7890, `ssh -D`) fa uscire tutto senza che il gancio di rete veda un host esterno; un `.env` dell'utente porta chiavi e indirizzi nel motore; `OLLAMA_HOST` può puntare a un'altra macchina; un modello Ollama «cloud» (`…-cloud`) manda il prompt a ollama.com anche se il motore parla solo con `127.0.0.1`. Cure nella guardia e in EE (sezione sotto); resta aperto che l'Ollama dell'utente è fuori dal nostro controllo: EE deve controllare con `/api/show` che il modello sia locale e sia quello con il digest atteso, prima di ogni compito.
8. **Link simbolici nel repo.** Un repo scaricato può contenere `docs/a.md → ~/.aws/credentials`: il motore lo indicizzerebbe e, con la chiave dell'utente, lo manderebbe al provider (o lo metterebbe nella pagina). Cura: EE estrae l'archivio senza link (estrattore nuovo, tetti di dimensione e numero di file); la guardia rifiuta in ogni caso un sorgente con link simbolici, collegamenti fisici o file speciali. *Provato* (`test_guardia.py`).
9. **Licenze.** `standards/licences.md` ammette MIT, Apache-2.0, BSD, ISC, MPL-2.0 (non modificato) e poche altre. Nel pacchetto del motore finirebbero: **CPython (PSF-2.0, non in elenco)** e le librerie di `python-build-standalone` (OpenSSL, Tcl/Tk, bzip2, ncurses, SQLite, libedit, mpdecimal: da elencare con le loro licenze); `typing_extensions` e `aiohappyeyeballs` (PSF-2.0); `regex` (Apache-2.0 AND CNRI-Python); `cffi` (MIT-0); `certifi` e `tqdm` (MPL-2.0, ammessi se non modificati, con l'obbligo di dire dove sta il loro sorgente); e le librerie native dentro le ruote di `numpy` e `faiss-cpu`: `libgfortran` e `libgomp` (GPL-3.0 con l'eccezione del runtime GCC) e **`libquadmath` (LGPL-2.1+)**. `standards/clean-room.md` §4 vieta di leggere, copiare o collegare codice GPL, LGPL, AGPL e di impacchettare strumenti copyleft. **Questo blocca la spedizione del pacchetto così com'è**, a meno di una decisione. E c'è una domanda a monte che decide Pampa: un'app di terzi che noi ripacchettizziamo è una «dipendenza» per `licences.md`? Il catalogo oggi installa app GPL prese da upstream senza spedirle. Elenco: `prova/risultati/licenze.tsv` (solo le ruote Linux: per macOS e Windows vanno rifatti; 13 pacchetti con la sola categoria «BSD License» sono da verificare a mano, quasi certamente BSD-3-Clause). Il prototipo ha **eseguito** `libquadmath` e le altre librerie dentro l'ambiente di prova, sul computer di prova: non le ha spedite né collegate al launcher.
10. **Scaricare un repo qualsiasi è fuori da ciò che il launcher fa oggi.** `AGENTS.md` (sezione «This repository») dice che i download vengono da release di `storytold/<app>` o da repo fissati di app approvate; `github_release_cdn` ammette un solo host di release; gli archivi di un commit arrivano da `codeload.github.com`. Serve una regola nuova scritta in `docs/install-sources.md`: solo `https://github.com/<proprietario>/<repo>` pubblico, alla sola forma `/archive/<sha>.tar.gz` o `codeload`, tetti di dimensione e di numero di file, nessun reindirizzamento libero, nessuna credenziale.
11. **I due livelli e le tre parti non esistono nel motore.** Sono prompt e logica nuovi (sezione «Cosa il motore non fa»). La qualità in italiano con un modello da 1,4 GB non è provata: la prova 4 ne dà un assaggio, non un giudizio.
12. **Dati e log restano sul disco.** Il motore tiene il sorgente scaricato, l'indice (incorporamenti del codice), le wiki e i log. Il launcher, quando toglie un'app, tiene `home/` nel percorso del Flatpak (`linux::remove_tree`) e con un AppImage non ha nessuna `home/` dell'app: copie del codice dell'utente e indici resterebbero in `~/.adalflow` o in `%APPDATA%`. Cura: tutto in una cartella di dati scelta da EE (variabili `HOME` o `APPDATA` dell'avvio), log fuori dall'albero firmato (`LOG_FILE_PATH`), un comando «Cancella i dati di {name}» in EE e la rimozione dell'app che **chiede** se cancellarli.
13. **Il nome della sezione.** «Explain Everything» è anche il nome di una nota app di lavagna interattiva per la scuola. Non l'ho verificato come marchio: va fatto con la stessa regola 4 di `naming.md` usata per ExplainCraft e Prompticraft.
14. **Windows e antivirus.** Un pacchetto con un Python incluso e migliaia di file, non firmato, è il caso tipico dei falsi positivi (`docs/incident-2026-10-windows-antivirus.md`). Serve una prova su Windows completo con il Defender di serie, e la firma.
15. **macOS.** L'app deve essere firmata con la Developer ID del team di Promptica e notarizzata, con ogni libreria dentro firmata. Un servizio senza finestra non passa lo standard input da `open`: la chiave arriva solo eseguendo il binario dentro il bundle. Python scrive `__pycache__` e upstream scrive `api/logs/` dentro il bundle firmato: servono `.pyc` precompilati e log altrove.
16. **Il motore non parte senza il vocabolario di `tiktoken`, e per averlo chiama la rete.** `import adalflow` costruisce un `TextSplitter` che carica `cl100k_base` già all'avvio (`adalflow/components/data_process/text_splitter.py:157`, `core/tokenizer.py:25`). Al primo avvio su un computer nuovo `tiktoken` lo scarica da `openaipublic.blob.core.windows.net` e lo tiene in una cartella temporanea (`/tmp/data-gym-cache`); nel codice di upstream i conteggi di token (`api/rag/pipeline.py:52-70`) hanno un ripiego, ma l'import no. *Provato:* con la guardia accesa e `TIKTOKEN_CACHE_DIR` vuota il motore **non parte** (`risultati/avvio-a-cache-vuota.log`: `ConnectionError … openaipublic.blob.core.windows.net`, bloccato dalla guardia); con il file nella cartella (`prova/tiktoken_offline.py`) il vocabolario si carica senza rete. La prova 3 era partita perché la prova 1, senza guardia, aveva già riempito la cartella: **in questo senso la prova 3 non ha provato il motore a cache vuota**. Cura: il vocabolario (1,6 MB) va nel pacchetto e `TIKTOKEN_CACHE_DIR` lo indica, oppure è EE a scaricarlo all'installazione con il suo hash (`tiktoken` lo controlla: sha256 `223921b7…`). Resta da stabilire la licenza del file, che è di OpenAI e non dichiara la sua (regola sugli asset di `clean-room.md`): va letta prima di spedirlo.

## La guardia

`prova/guardia_motore.py` (304 righe con i commenti) avvolge il motore senza cambiare il suo codice. Non è lo schema di #14: è ispirata a quello (chiave per avvio, `Host`, `Origin`, solo loopback) ma non scrive un registro delle richieste, non risponde 405 a `OPTIONS` e non toglie gli header CORS di upstream (il rifiuto di `Origin` li rende inutili).

| Controllo | Chiude | Come si è provato |
|---|---|---|
| `Host` solo `127.0.0.1:<porta>` o `localhost:<porta>` | DNS rebinding | 421: test e prova dal vivo |
| `Origin` o `Sec-Fetch-Site` ≠ `none` → 403 | un sito aperto nel browser | test e prova dal vivo |
| Chiave `Bearer` per avvio, confronto a tempo costante, sulla prima riga dello standard input, almeno 32 caratteri | altri programmi dell'utente e della rete | test e prova dal vivo |
| GET solo su `/health`, `/models/config`, `/wiki/tasks`, `/api/wiki_cache`; POST solo su `/wiki/tasks`, `/repo/prepare`, `/chat/completions/stream` **a percorso esatto**, con il corpo sempre controllato; WebSocket chiusi con un messaggio ASGI valido | `/local_repo/structure`, `/codemap/file`, `/repo/index/status`, cancellazione delle wiki, percorsi nuovi di upstream | 404 e 403: test e prova dal vivo |
| `type=local`, con `repo_url` dentro la sola cartella dei sorgenti; `owner` e `repo` di soli `A-Za-z0-9._-` | il motore che clona e che legge cartelle a scelta; nomi che finiscono nel nome del file di cache | 400: test e prova dal vivo, anche con `..` e con un link simbolico verso fuori |
| Provider in elenco (di base solo `ollama`) e `DEEPWIKI_EMBEDDER_TYPE=ollama` imposto | incorporamenti OpenAI e testo Google | 400 e test |
| Modelli Ollama in elenco chiuso | un modello «cloud» che manda il prompt a ollama.com | 400: test e prova dal vivo |
| Sorgente senza link simbolici, giunzioni, collegamenti fisici o file speciali, al massimo 100.000 voci | file dell'utente nell'indice | 400: test e prova dal vivo (link simbolico verso `/etc/hostname`) |
| Ambiente ripulito prima di importare il motore: tutto ciò che finisce in `_proxy`, `_api_key`, `_base_url`, `_token` e `AWS_*`, `AZURE_*`, `OPENAI_*`, `OLLAMA_HOST`, `DEEPWIKI_*`…; si impongono `PYTHON_DOTENV_DISABLED=1`, `GIT_PYTHON_REFRESH=quiet`, `PYTHONDONTWRITEBYTECODE=1`, `NO_PROXY=*`; si rimettono solo `--ollama-host` (deve essere loopback), `--config-dir` e `--tiktoken-cache`; cartella di lavoro fissa e vuota | proxy, chiavi, `.env`, `log_cfg.json` dell'utente | test; nel log di avvio compaiono i **nomi** tolti, mai i valori (`risultati/avvio-a-cache-vuota.log`, con due nomi di sessione dell'agente tolti dal testo) |
| Nessuna connessione né risoluzione verso un host non loopback (gancio di audit, `sys.addaudithook`); un host scelto dall'utente è ammesso, con gli indirizzi che la risoluzione ha dato, per 5 minuti | un errore di configurazione che manda il codice fuori | test; **dal vivo**: con il vocabolario di `tiktoken` mancante il motore vero ha tentato la connessione e la guardia l'ha bloccata (rischio 16) |

**Prove della guardia.** 25 test (`prova/test_guardia.py`, 24 con il Python di sistema: quello dentro uvicorn salta senza uvicorn) e 25 mutazioni, una per controllo (`prova/mutazioni.py`): per ognuna fallisce un test con il nome in `risultati/mutazioni.txt`. Prova dal vivo di 19 richieste contro il motore vero dietro la guardia committata: `risultati/guardia-dal-vivo.txt`. Il test «dentro uvicorn» usa un'**app finta** che tenta una connessione asincrona; con il motore vero non c'è un percorso che ne faccia partire una (un provider cloud è vietato dalla guardia).

**Un difetto trovato dalla critica e confermato da una prova:** con `uvloop`, che `uvicorn[standard]` sceglie da solo, le connessioni asincrone passano da libuv in C e il gancio non le vede (`risultati/uvloop.txt`: «uvloop: CONNESSO»). La prova 3 qui sotto gira ancora con quella versione della guardia, che non è più nel ramo: la sua unica evidenza sulla rete è la registrazione delle `connect()` con `strace`, indipendente dalla guardia. La guardia attuale avvia uvicorn con `loop="asyncio"`; le prove 4 e 5 usano quella.

**Limiti, da dire anche nell'interfaccia.** Non è un sandbox. Il gancio vede solo ciò che Python fa con `socket.connect` e `getaddrinfo`; non vede codice nativo, `ctypes`, sottoprocessi (upstream lancia `git` in `structure.py:58`), l'UDP con `sendto`, né le giunzioni NTFS come link per `lstat` (si usa `os.path.isjunction`). **Su Windows** il loop di base (Proactor) connette con `ConnectEx`, che il gancio non vede, e asyncio salta la risoluzione per un indirizzo numerico: la guardia forza il loop a selettore (`WindowsSelectorEventLoopPolicy`), **non provato su Windows**; fino alla prova la frase «nessuna connessione fuori da loopback» vale per Linux e macOS. L'Ollama dell'utente è fuori controllo (si controlla il modello con `/api/show`). Chi vuole di più toglie la rete al processo (firewall o spazio dei nomi di rete).

## La regola di Pampa: il codice non esce dal computer

> Il codice dell'utente non esce mai dal suo computer, salvo che scelga la sua chiave, e l'interfaccia lo dice.

Come si garantisce, in ordine di forza:

1. **Di base solo Ollama in locale**, con configurazione nostra e fissa. Nessun provider cloud è ammesso dalla guardia se l'utente non lo ha scelto.
2. **Il sorgente lo scarica EE, non il motore.** EE scarica l'archivio del commit esatto di un repo **pubblico**, lo estrae senza link in una cartella sua e il motore lo legge con `type=local`. Così: il commit è quello e si cita; non serve `git`; e il motore non ha bisogno di rete (solo loopback verso Ollama) **a condizione che il vocabolario di `tiktoken` sia nel pacchetto** (rischio 16).
3. **La guardia di rete** fa fallire ogni connessione fuori da loopback (limiti sopra). Evidenza indipendente: la registrazione delle `connect()` dei due processi.
4. **L'ambiente del motore lo costruisce EE da zero** (`env_clear` più un elenco esplicito), non lo eredita.
5. **La chiave dell'utente** è una scelta esplicita, per provider, con il nome dell'host che riceverà il codice e un avviso che non si può ritirare. Solo allora la guardia ammette quel provider e quell'host, per quell'avvio. La chiave sta nel portachiavi del sistema (schema di #14, che oggi non è ancora in nessun `Cargo.toml`) e arriva al motore dall'ingresso standard, mai in riga di comando né in un file. **Non prototipato qui.** La guardia ha il meccanismo per l'host (`--allow-host`, provato su un indirizzo locale), non il passaggio della chiave.
6. **Ollama remoto** (`OLLAMA_HOST` verso un'altra macchina) è codice che esce dal computer: EE lo tratta come «la tua chiave», con la stessa conferma, oppure lo vieta. Va deciso.
7. **L'interfaccia lo dice.** Testi proposti (non definitivi: gli schermi sono in `specs/sezioni-nuove/DESIGN.md`). Passano dal sistema di traduzione, con l'inglese come chiave:
   - Modalità locale, sempre visibile: «Il codice resta su questo computer. Nulla viene inviato fuori.» (chiave inglese: «Your code stays on this computer. Nothing is sent out.»)
   - Con la chiave dell'utente, prima della conferma: «Con la tua chiave, i file di questo repo saranno inviati a {provider} ({host}). Non possiamo ritirarli dopo l'invio.» (chiave inglese: «With your own key, this repository's files will be sent to {provider} ({host}). We cannot take them back once sent.») e, a generazione fatta, sulla pagina: «Generata con la tua chiave di {provider}.» («Generated with your {provider} key.»)
   - «{name} spiega solo codice pubblico.» («{name} explains public code only.») e, nella scheda, «{name} non è un prodotto ArtCraft» («{name} is not an ArtCraft product.»; richiesta da DESIGN.md). Secondo la regola 16 di `AGENTS.md` la chiave è l'inglese e le traduzioni si aggiungono altrove; queste frasi vanno nel catalogo italiano e inglese con il resto dell'interfaccia.
   - Le pagine già pronte (decisione 2) e il link a DeepWiki (decisione 3) sono altre fonti: non toccano questa regola, e il link non copia testo.

## Come si lega al design (#119)

Letto `specs/sezioni-nuove/DESIGN.md` (EE 07, Prompticraft 08):

- **«Installa con un clic»** fa tre cose: scarica l'app con il controllo SHA256, **prepara il motore** (Ollama se c'è, altrimenti chiede la chiave dell'utente) e la collega a EE. Dalla spec: (1) è la ricetta del launcher; (2) è il rilevamento di Ollama (`GET http://127.0.0.1:11434/api/tags`, e `/api/show` per ogni modello) più lo scaricamento dei due modelli (1,7 GB, con barra e consenso), oppure il dialogo della chiave dell'utente con l'avviso sopra; (3) è un file di collegamento nella cartella dei dati che EE legge.
- **Attribuzione sempre visibile** («Basata su · deepwiki-open di AsyncFuncAI (MIT)») in scheda, colonna di destra e finestra «Informazioni»: il repo del motore tiene `LICENSE` di upstream e un `NOTICE`; la voce di catalogo ha un campo nuovo per «basata su» (non esiste: oggi `curated.json` ha `author`, `repo`, `license`, `license_url`).
- **EE · «Fuori dal catalogo · da generare»** deve mostrare Logica, Codice, Design system a due livelli, con 3 FAQ nel base: è il lavoro di «Cosa il motore non fa». Il tempo di una generazione locale (sezione «Prova») va detto all'utente prima di cominciare.
- La scheda dice «App desktop» ma il motore non ha finestra: `delivery` ammette solo `desktop`, `self-hosted`, `web`. Cosa mostra la scheda al posto di «Apri» lo decide il design.

## Il nome in un solo punto

- Testo visibile: una costante `NAME` nel modulo di EE; le stringhe usano `{name}` nel sistema di traduzione. Cambiare il nome = cambiare quella costante. Le prove e la guardia non contengono il nome nei messaggi.
- Identificatori che **non** cambiano con il nome (regola 6 di `naming.md`): l'`id` del catalogo `explain-engine` e la cartella `<dati>/apps/explain-engine/`. `explain-engine` è un nome descrittivo, non il nome del prodotto.
- Il nome del repo, del pacchetto e dei file di rilascio è pubblico: **nascono solo dopo** il controllo del marchio. Fino ad allora si parla del «motore di EE».
- Nel fork la cartella nostra si chiama `explain-engine/`, non `explaincraft/`.

## Prova su questa macchina

Dati e comandi: [prova/risultati/](prova/risultati/) (`condizioni.txt`, `comandi.txt`, `prove-fallite.md`). Script: [prova/](prova/README.md).

**Condizioni, da leggere prima dei numeri.** AX42 (Ryzen 7 PRO 8700GE, 16 thread, 61 GiB), Linux, **senza GPU**, **con un tetto di 2 CPU** per il gruppo di processi di questo lavoro (`cpu.max 200000 100000`; a metà della prova 2 il 32% dei periodi era frenato) e con altre sessioni e due VM in corso. I tempi sono quindi di un computer con 2 core e **non** della macchina intera; un portatile recente con più core o una GPU va molto più veloce, uno con 2 core non meglio. Motore al commit `327da973`, Ollama v0.40.19, `qwen3:1.7b` (1,4 GB) e `nomic-embed-text` (274 MB). Repo di prova: `sharkdp/hexyl` al commit `6ecc29b9…` (22 file, MIT o Apache-2.0).

| Prova | Cosa | Esito |
|---|---|---|
| 1, 1b | Motore di upstream com'è | Fallite: il nome del modello (rischio 4) e uno stallo di 12 minuti nel caricamento (rischio 3). `prove-fallite.md` |
| 2 | Configurazione di upstream, 8 thread di Ollama | **Interrotta**: lettura del prompt di ~13.700 token in 590 s (23 token/s di media), scrittura a **0,76 token/s**; dopo 13 minuti non era finita nemmeno la struttura |
| 3 | Sorgente scaricato come lo scaricherebbe EE, motore dentro la **prima versione** della guardia (con uvloop), configurazione leggera, `num_thread=2`, wiki di 5 pagine | **Riuscita** in 40,7 minuti. La cartella di `tiktoken` era già piena dalla prova 1 (rischio 16) |
| 4 | Guardia corretta (`loop="asyncio"`), motore con `PATH` **senza `git`** e con un proxy e una chiave finti nell'ambiente, due domande | **Riuscita**: 77 e 93 secondi |
| 5 | La guardia **committata** (con tutte le correzioni della revisione), vocabolario di `tiktoken` in `TIKTOKEN_CACHE_DIR`, 19 richieste dal vivo e una domanda | **Riuscita**: 83 secondi; nessuna connessione non loopback (`strace`) |
| — | Misure di Ollama con lo stesso prompt, per isolare thread, lunghezza e contesto | `risultati/misura-ollama-ABC.json` e `-D.json` (rischio 5) |

**Prova 3: tempi e risorse.** Indicizzazione 187 s (168 pezzi, 12 documenti); struttura 403 s; poi 5 pagine in 1.853 s (6,2 minuti l'una, 422–475 parole); **totale 2.443 s = 40,7 minuti**. Memoria: picco **5,2 GiB** (5.335 MiB: somma della memoria residente di motore, Ollama e i due modelli, con contesto da 8.192; vedi il caveat sulla somma nei requisiti); CPU 3.236 s su 2.443 s di orologio (il tetto è di 2 CPU). Il motore è rimasto raggiungibile: `/health` ha risposto a 2.434 richieste su 2.434, la peggiore in 0,9 s. La wiki pesa 20 KB di JSON. Ritmi letti dal log di Ollama durante la prova (non conservato): lettura del prompt ~85 token/s, scrittura 5,4 token/s. Le misure ripetute con lo stesso prompt sono nel rischio 5: **non** è vero che la differenza con la prova 2 sia solo dei thread.

**Prova 3: la rete.** Sorgente locale, nessun clone: la registrazione delle `connect()` dei due processi (`strace`, `prova/risultati/prova3-connessioni.txt`) dà solo `127.0.0.1`: il motore verso Ollama, Ollama verso i suoi runner. Nessun indirizzo esterno, nemmeno quello di GitHub. Questa evidenza è di `strace`, non della guardia: in questa prova la guardia girava con uvloop e il suo gancio non vede quelle connessioni. Inoltre la cartella di `tiktoken` era già piena: **a cache vuota il motore avrebbe chiamato `openaipublic.blob.core.windows.net`** (rischio 16).

**Prova 3: cosa è venuto fuori (letto).** Pagine: Overview, Installation & Configuration, Features & Architecture, Changelog & History, Contributing. Controllate contro il sorgente di hexyl: le opzioni (`--block-size`, `--display-offset`, `--no-squeezing`, `--border`, `--length`) e la variabile `HEXYL_COLOR_ASCII_PRINTABLE` sono esatte (stanno nel README e nella pagina man). Ma «Features & Architecture» cita solo due file, usa nomi generici («Main CLI handler», «Block processing logic») che non sono nel codice (i veri sono `PrinterBuilder`, `ColorScheme`, `BorderStyle` in `src/lib.rs`), elenca un «API Endpoints» in una riga di comando, contiene un frammento `let block_size = 1024;` **che non esiste** nel sorgente, e cita `CICD.yml` senza il suo percorso (`.github/workflows/CICD.yml`). Due pagine su cinque (Changelog, Contributing) non servono a EE. Giudizio: **plausibile, generico, con parti inventate**; non pubblicabile senza un controllo. Con un modello da 1,4 GB e il contesto ridotto non ci si può aspettare di più.

**Prove 4 e 5: la strada «domanda».** Su un'indicizzazione già fatta, `POST /chat/completions/stream` risponde in 77 s («Logica» per chi non programma, in italiano, prova 4), 83 s (la stessa, prova 5, con la guardia committata) e 93 s («Design system», tecnico, in inglese, prova 4). La risposta tecnica è per lo più ancorata al codice: `COLOR_NULL` e `COLOR_ASCII_PRINTABLE` stanno in `src/colors.rs`, `terminal_size` in `src/main.rs`, `PrinterBuilder`, `--panels` e `--groupsize` esistono, e finisce con «No explicit design system documentation exists in the codebase» invece di inventarlo. Ha però imprecisioni: chiama `color_scheme` una funzione di `main.rs` (là è un campo; esiste anche un metodo in `src/lib.rs:355`) e parla di un «modulo `terminal_size`» che è una libreria esterna (`main.rs:18`). La risposta per chi non programma ha il contenuto giusto (mostra i byte di un file con colori, opzioni `-o`, `-n`) ma un italiano goffo, **usa i termini tecnici che le si era chiesto di evitare** («variabili ambientali», «byte», `--length`) e cambia fra una prova e l'altra (il modello non è deterministico). Non è un giudizio sulla qualità di EE: due domande, un modello, un repo. Regge solo che la strada «domanda» è più veloce e più mirata della wiki di upstream. **Stima per EE**, allo stesso ritmo: 6 domande più 3 FAQ ≈ 9 × 80–95 s ≈ 12–14 minuti, più 3 minuti di indicizzazione: **circa 16 minuti per un repo da 22 file**, contro i 41 della wiki; per un repo grande molto di più.

**Cosa non è provato qui.** Windows e macOS (e la guardia su Windows, vedi sopra); il passaggio della chiave dell'utente al motore e il portachiavi; un computer senza tetto di CPU; un repo medio o grande (hexyl ha 22 file: un repo con migliaia di file moltiplica indicizzazione e memoria); un modello più grande; una wiki intera con la guardia committata (la prova 3 aveva quella vecchia; la committata ha fatto una domanda e 19 richieste dal vivo); modelli «cloud» di Ollama (nessuno disponibile, quindi `remote_host` di `/api/show` non è mai stato visto); la qualità dell'italiano oltre un assaggio.

## Dove si scostano le regole di `AGENTS.md`

- **Regola 11 («Rust only»)**: il motore è Python di terzi, tenuto com'è; la nostra guardia è Python (304 righe) perché deve vivere nello stesso processo del motore. Il resto (EE, ricetta, estrattore) è Rust. Lo scostamento va detto nella PR del repo del motore. L'app Tauri che ospita EE ha già HTML e JavaScript scritti a mano (`apps/shiftanything-tauri-proof/frontend/`): lo scostamento c'è già e non lo allarga questo lavoro, ma la voce di catalogo e gli schermi di EE ci cadono dentro (piano, pezzo B).
- **Regola 14 (interfaccia di automazione) e 21 (accessibilità)**: valgono per le schermate di EE; aspettano #119 e non sono in questo lavoro.
- **Regola 17**: ogni modifica a `.github/workflows/` del repo del motore è una PR a sé.
- **Regola 26 (licenze)**: vedi rischio 9; nessuna dipendenza nuova entra nel launcher da questo lavoro.

## Fuori da questo lavoro

Interfaccia di EE (aspetta #119). Spiegazioni già pronte e file firmato (decisioni 2 e 4). Creare il repo, pubblicare, costruire e firmare i pacchetti per Windows e macOS (richiedono i computer e le identità di firma). Tradurre i testi. Il passaggio della chiave dell'utente al motore e il portachiavi. Modelli cloud.
