# Specifica: il motore di EE come app di Prompticraft, ExplainCraft (#120)

Fase 2/9, 29 novembre 2026. Mandato di SHIFTANYTHING - MAIN, issue #120 (con il commento delle decisioni tecniche). Base: `f/pro-371-next-verification` (ebacb4a). Ramo: `f/explaincraft-spec`. Questo passo produce solo documenti e script di prova: nessun repo creato, niente pubblicato.

**Il nome.** Pampa ha scelto **ExplainCraft** (29 nov). Vale finché il controllo del marchio di `standards/naming.md` non è fatto: lo fa il lavoro di design #119 prima che il nome diventi pubblico. Per questo il nome sta in **un solo punto** (sezione «Il nome in un solo punto») e nessun repo, pacchetto o file di rilascio con il nome nasce prima di quel controllo.

## Pezzo → repo che lo fa già

| Pezzo | Repo o libreria | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Generare la spiegazione di un repo (clone, indice, struttura, pagine, API) | `AsyncFuncAI/deepwiki-open` | 18.520 · 26 nov 2026 · MIT | nuova: è il motore scelto da Pampa (#120) |
| Modello locale (generazione e incorporamenti) | `ollama/ollama` v0.40.19 | 188.497 · 29 nov 2026 · MIT | nel catalogo con id `ollama`; installabile dal launcher **solo su macOS arm64** (`verified-platforms.json`); su Linux x64 e Windows x64 no |
| Libreria RAG del motore (`adalflow` 1.1.3) | `SylphAI-Inc/AdalFlow` | 4.236 · 1 nov 2026 · MIT | dentro il lock di deepwiki-open |
| Indice vettoriale (`faiss-cpu` 1.14.3) | `facebookresearch/faiss` | 41.964 · 27 nov 2026 · MIT | dentro il lock di deepwiki-open |
| Python che si sposta con il pacchetto | `astral-sh/python-build-standalone` | 4.580 · 24 nov 2026 · MPL-2.0 (gli script); il Python dentro è PSF-2.0 | nuova, solo in costruzione del pacchetto. **Licenza da decidere**, vedi rischio 8 |
| Ambiente da lock con hash | `astral-sh/uv` 0.13.10 | 92.712 · 28 nov 2026 · Apache-2.0 / MIT | solo in costruzione; non si spedisce |
| Scaricare, verificare con `SHA256SUMS.txt`, installare, aggiornare, togliere | motore di installazione del launcher: `crates/native/src/install.rs` (`linux::install_tree`), `crates/core/src/release.rs`, `crates/core/src/platform.rs` (`PackageKind`, `parse_asset_name`) | nostro | già qui |
| Tenere `home/` dell'app all'aggiornamento | `linux::install_tree` cambia solo `bin/` e `share/` | nostro | già qui |
| Chiave per avvio, controllo di `Host`, `Origin`, solo loopback | schema di `specs/chiave-api-14/spec.md` | nostro | stesso schema, riscritto in Python nella guardia (`prova/guardia_motore.py`) |
| Firma del file delle spiegazioni | `crates/core/src/hosted_catalog.rs`, `shift_catalog.rs` (Ed25519, `ed25519-dalek`) | nostro | già qui; fuori da questo lavoro |

Scartati o non adottati (letti i README, non il codice):
- `AIDotNet/OpenDeepWiki` (3.677 · 23 ott 2026 · MIT): server ASP.NET Core su .NET 10 con console di amministrazione, utenti e SQLite o PostgreSQL. Pensato per un servizio, non per un computer personale.
- `The-Pocket/PocketFlow-Tutorial-Codebase-Knowledge` (12.776 · 31 mag 2026 · MIT): un esempio di flusso con script, non un servizio con un'API; l'ultimo commit è al limite dei 6 mesi.
- `coderamp-labs/gitingest` (16.202 · MIT) e `yamadashy/repomix` (29.503 · MIT): impacchettano il codice in un testo, non lo spiegano. Utili solo se un giorno serve preparare il contesto fuori dal motore.

Nostro codice nuovo = solo colla: la guardia (`prova/guardia_motore.py`, 160 righe), lo script di avvio, la ricetta del launcher e il collegamento di EE. Il motore non si riscrive.

## Cosa fa il motore (letto alla fonte)

Commit letto: **`327da9735eac38b2a035c5e319872a14ce96e1a7`** (26 nov 2026, «fix: read GBK source files in codemap…»). Upstream **non ha né release né tag** (`gh api …/releases` e `…/tags` vuoti): la «release fissata» è questo commit.

| Fatto | Dove |
|---|---|
| Licenza MIT, copyright «Sheing Ng» 2024 | `LICENSE` |
| Due parti: backend Python (FastAPI) e frontend Next.js. **EE usa solo il backend**: la generazione intera sta nell'API (`POST /wiki/tasks`), il frontend è solo un'altra interfaccia | `api/routers/wiki.py:234`, `api/services/wiki/tasks.py` |
| Python `^3.11` (poetry), `.python-version` 3.12; 95 pacchetti nel lock del backend | `api/pyproject.toml`, `api/poetry.lock` |
| Avvio standard: `python -m api.main`, che ascolta su **`0.0.0.0`**, porta 8001 | `api/main.py:112` |
| CORS aperto a ogni origine, con credenziali | `api/main.py:58` |
| Nessuna chiave sull'API (esiste un «codice di autorizzazione» solo per cancellare una wiki, spento di base) | `api/routers/auth.py`, `api/routers/wiki.py:180` |
| Incorporamenti di base: **OpenAI** (`DEEPWIKI_EMBEDDER_TYPE` vale «openai» se non detto); generatore di base: **Google** | `api/config.py:65`, `api/config/generator.json:2` |
| Provider del generatore: google, openai, openrouter, ollama, bedrock, azure, dashscope (più litellm); incorporamenti: openai, ollama, google, bedrock | `api/config/generator.json`, `embedder.json` |
| Modello locale previsto: Ollama con `nomic-embed-text` (incorporamenti) e `qwen3:1.7b` (testo); anche `llama3:8b`, `qwen3:8b` in elenco | `Ollama-instruction.md`, `generator.json` |
| Il codice del repo va al provider scelto (in pezzi da ~350 parole per gli incorporamenti, e 20 pezzi più il testo della richiesta per ogni pagina) | `api/rag/*`, `api/services/wiki/*` |
| Clone con `git clone --depth=1 --single-branch` tramite GitPython: **serve `git` sul computer** | `api/repository.py:202` |
| Dati su disco in `~/.adalflow/` (`repo/`, `repo/databases/`, `wikicache/`), la radice segue `HOME` | `api/utils.py`, `api/repository.py`, `services/wiki/io.py` |
| Telemetria: nessuna nel codice Python (nessun `sentry`, `posthog` ecc.) | ricerca sul codice |
| Altre chiamate di rete nel codice: solo i provider scelti; `tiktoken` ha un ripiego se non scarica il suo vocabolario | `api/clients/*`, `api/rag/pipeline.py:54` |
| Il README principale rimanda a un prodotto ospitato («Grok Wiki», grok-wiki.com) come «2.0» | `README.md` |
| Salute: 72 contributori, un autore principale (77 commit), 19 commit negli ultimi 90 giorni, 291 issue aperte (49 citano Ollama, 8 Windows), 77 PR aperte, nessun avviso di sicurezza pubblicato | GitHub, 29 nov 2026 |

Il percorso dell'API che serve a EE (tutto il resto va chiuso, vedi «Rischi»):

1. `POST /wiki/tasks` con `{repo_url, type, owner, repo, provider, model, language, comprehensive}` → `{task_id, created|joined|from_cache}`.
2. `GET /wiki/tasks/{id}` (stato: `pending`, `indexing`, `determining_structure`, `generating`, `completed`, `failed`; pagine fatte e totali) oppure `GET /wiki/tasks/{id}/stream` (SSE).
3. `GET /api/wiki_cache?owner=&repo=&repo_type=&language=` → la wiki: struttura e pagine in Markdown, ciascuna con `filePaths` (i file da cui viene) e `relatedPages`.
4. `GET /health`.

## Cosa il motore non fa (e va aggiunto)

Letto in `api/services/wiki/prompts.py` e `content.py`; il ticket chiede di più di quanto il motore dia.

| Il ticket chiede | Il motore |
|---|---|
| Due livelli: **base** (non tecnico) e **avanzato** (tecnico) | Un livello solo, **per sviluppatori**: i prompt sono scritti nel codice («technical wiki page… for other developers», `prompts.py:32,122`), non nella configurazione. Il livello base non esiste. |
| Spiegare «come funziona il codice **e il design system**» | Nessun passaggio dedicato: se il repo ha file di design system finiscono tra le pagine solo se il modello li sceglie. |
| Ogni spiegazione cita i file **e il commit** (decisione 2) | Cita i file (`filePaths` e un blocco `<details>` in testa a ogni pagina); i link usano il **ramo** predefinito (`detect_default_branch`), non il commit. Il commit non è registrato. |
| Mostrare il testo in sicurezza | Le pagine escono con HTML grezzo (`<details>`); il frontend di upstream lo mostra con `rehype-raw` (`src/components/Markdown.tsx:202`). |

Cosa si fa (nel piano, pezzo C): il commit lo conosce EE, che scarica l'archivio di quel commit e lo registra nella provenienza; il livello base si ottiene con un secondo passaggio in EE, un prompt nostro che riscrive la pagina avanzata per chi non programma, con lo stesso Ollama (oppure una patch piccola a `prompts.py` con un parametro `audience`, se lo si vuole nel motore: da decidere); il design system è un prompt nostro in più. Il blocco `<details>` si toglie o si converte prima di mostrare. Fino a quel momento il motore dà **solo la parte avanzata**.

## Cosa serve sul computer dell'utente

| | Linux (x64; arm64) | Windows (x64) | macOS (Apple silicon) |
|---|---|---|---|
| Motore (Python, pacchetti, codice) | tutto dentro il pacchetto; glibc ≥ 2.28 (limite di `tiktoken`) | tutto dentro il pacchetto | tutto dentro il pacchetto; **macOS 14 o più nuovo** (limite della ruota di `faiss-cpu` 1.14.3) |
| `git` | **non serve** se EE scarica il sorgente da sé (vedi «Pacchetto») | idem (su Windows di rado c'è) | idem |
| Modello locale | Ollama installato e acceso, più 2 modelli | idem | idem |
| Installare Ollama dal catalogo | no (ricetta non verificata): serve la guida o un lavoro a parte | no | sì (verificata) |
| Ruote precompilate per i 23 pacchetti con codice nativo | sì | sì (`uvloop` non c'è, il lock lo esclude) | sì |
| Solo sorgente | `langid` 1.1.6 (Python puro: si compila una volta in costruzione) | idem | idem |
| Rete | GitHub (scarico del sorgente, fatto da EE); registro dei modelli di Ollama la prima volta | idem | idem |
| Porte | una porta in loopback scelta all'avvio (Ollama ne usa una sua, 11434) | idem | idem |

Pesi misurati su questa macchina (Linux x64):

| Cosa | Peso |
|---|---|
| Motore: ambiente Python con i 95 pacchetti del lock | 385 MiB su disco (353 MiB di pacchetti: `googleapiclient` 100, `faiss` 63, `numpy` 58, `botocore` 28, `grpc` 17, `uvloop` 16…) |
| Motore compresso (tar.gz, solo ambiente, senza Python) | §ZIP§ |
| Frontend Next.js | non serve a EE; non misurato |
| Ollama (Linux amd64, scaricato) | 1,57 GiB compresso, 2,5 GB estratto (porta anche le librerie CUDA e ROCm). macOS: 180 MiB (tgz) o 221 MiB (zip). Windows: 1,6 GiB |
| Modelli | `nomic-embed-text` 274 MB; `qwen3:1.7b` 1,4 GB (scaricati in 5 e 23 secondi su questa rete) |
| Un repo piccolo (hexyl: 22 file, 12 letti) | clone 536 KB; indice 1,6 MB; wiki §WIKI§ |

Memoria, CPU e tempi della generazione sono nella sezione «Prova su questa macchina».

## Rischi

Numerati per rimandare dal piano e dalla critica. Per ognuno: cosa succede, come lo abbiamo visto, cosa si fa.

1. **Di base il codice dell'utente esce dal computer.** Senza configurazione i pezzi di codice vanno a OpenAI per gli incorporamenti e il testo si chiede a Google (`config.py:65`, `generator.json:2`). Cura: il motore parte sempre con `DEEPWIKI_EMBEDDER_TYPE=ollama` e una cartella di configurazione nostra; la guardia di rete (rischio 3) fa fallire ogni connessione che non sia loopback o un host che l'utente ha scelto. *Provato:* `prova/test_guardia.py`, 14 test; ognuno fallisce se si toglie il controllo (mutazioni provate sui 10 controlli).
2. **L'API è aperta a tutta la rete e a ogni sito web.** `0.0.0.0`, CORS `*` con credenziali, nessuna chiave: un sito qualunque aperto nel browser, o un altro computer della rete, può chiedere al motore di generare, leggere le wiki, o usare la chiave dell'utente. Peggio: `GET /local_repo/structure?path=` elenca i file di **qualsiasi** cartella e `GET /codemap/file?repo_url=<cartella>&type=local&file_path=` legge **qualsiasi** file sotto una cartella a scelta (la protezione contro `..` vale solo dentro la cartella data dal chiamante). *Provato dal vivo:* vedi «Prova». Cura, senza toccare upstream: avvio con `--host 127.0.0.1`, e la guardia ASGI (`Host`, niente `Origin`, chiave `Bearer` per avvio, solo gli 5 percorsi che servono, `type=local` dentro la cartella dei sorgenti, provider ammessi, niente WebSocket).
3. **Rete.** La guardia installa un gancio di audit (`sys.addaudithook`) prima di importare il motore: ogni `socket.connect` e `getaddrinfo` verso un host non loopback fallisce, salvo gli host che l'utente ha scelto con la sua chiave. È una difesa contro gli errori, non un sandbox (codice nativo e `ctypes` la aggirano). Il confine vero resta il sistema operativo: dove l'utente vuole di più, può togliere la rete al processo.
4. **Il controllo del modello Ollama sbaglia.** A questo commit `check_ollama_model_exists` confronta `nomic-embed-text` con il nome che Ollama elenca, `nomic-embed-text:latest` (`api/rag/rag.py:50`), quindi il percorso Ollama della loro guida **fallisce subito** («Ollama model 'nomic-embed-text' not found»). *Provato.* Cura senza toccare il codice: cartella di configurazione con il nome `nomic-embed-text:latest`. Da proporre anche a upstream.
5. **Il caricamento del modello può bloccarsi e l'errore inganna.** Nella prima prova il modello da 1,4 GB è rimasto 12 minuti in «loading model» (carico della macchina 19–22 su 16 thread, perché ci sono VM e altre sessioni); Ollama ha rinunciato («Load failed») e il motore ha segnato il compito `failed` con «No valid <wiki_structure> XML found in response», che non dice la causa. Alla ripresa lo stesso modello, con lo stesso contesto di 32.000 token, si carica in 4–5 secondi. EE deve mostrare la causa vera (leggendo la risposta di Ollama) e permettere di riprovare. Non riprodotto: non lo giudico un difetto sistematico.
6. **Il motore non risponde in modo uniforme durante la generazione**: §SALUTE§
7. **Upstream.** Nessuna release né tag; un solo autore principale; il README promuove un prodotto ospitato; 77 PR aperte. Non è un rischio di sicurezza ma di continuità: dipendiamo da un progetto che potrebbe cambiare rotta. Per questo si fissa un commit, si tengono le nostre modifiche piccole e fuori dal codice di upstream (guardia e configurazione) e si può cambiare motore senza toccare EE (l'interfaccia di EE è il percorso a 4 chiamate qui sopra).
8. **Licenze.** `standards/licences.md` ammette MIT, Apache-2.0, BSD, ISC, MPL-2.0 (non modificato) e poche altre. Nel pacchetto del motore finirebbero: **CPython (PSF-2.0, non in elenco)**; `typing_extensions` e `aiohappyeyeballs` (PSF-2.0); `regex` (Apache-2.0 AND CNRI-Python, non in elenco); `cffi` (MIT-0, non in elenco); `certifi` e `tqdm` (MPL-2.0: ammessi, non modificati); e le librerie native dentro le ruote di `numpy` e `faiss-cpu`: `libgfortran` e `libgomp` (GPL-3.0 con l'eccezione del runtime GCC) e **`libquadmath` (LGPL-2.1+)**. `standards/clean-room.md` §4 vieta di «link, bundle or ship» codice LGPL e GPL. **Questo blocca la spedizione del pacchetto così com'è**: serve un RFC in `storytold/craft-contrib` (PSF-2.0, CNRI-Python, MIT-0 e l'eccezione per le librerie di runtime delle ruote) oppure una decisione diversa (vedi «Alternative» nel piano). Elenco completo: `prova/risultati/licenze.tsv`. *Non decido io:* lo decide Pampa.
9. **Il codice dell'utente è dato che entra in un prompt.** Un repo ostile può contenere testo che parla al modello (iniezione); l'esito sono pagine sbagliate o con link e HTML scritti da un estraneo (il frontend di upstream usa `rehype-raw`, cioè mostra HTML). Regola per EE: le pagine si mostrano con un convertitore Markdown che **non** accetta HTML grezzo, con collegamenti solo `https` e `file:` mai; e ogni spiegazione cita file e commit così si può controllare.
10. **Windows e antivirus.** Un pacchetto con un Python incluso e molte DLL, non firmato, è il caso tipico dei falsi positivi (`docs/incident-2026-10-windows-antivirus.md` racconta quello del launcher). Prima di spedire serve una prova su Windows completo con il Defender di serie, e la firma.
11. **macOS.** L'app deve essere firmata con la Developer ID del team di Promptica e notarizzata, con ogni libreria dentro firmata (la regola dell'installatore per le app della community: `mac_team`). Un Python con decine di `.so` firmati uno a uno è fattibile ma è il lavoro più lungo del pacchetto.
12. **Modelli piccoli.** Con 1,4 GB il modello locale può non seguire il formato che il motore si aspetta: §QUALITA§

## La regola di Pampa: il codice non esce dal computer

> Il codice dell'utente non esce mai dal suo computer, salvo che scelga la sua chiave, e l'interfaccia lo dice.

Come si garantisce, in ordine di forza:

1. **Di base solo Ollama in locale**; la configurazione del motore è nostra e fissa (`DEEPWIKI_EMBEDDER_TYPE=ollama`, generatore `ollama`). Nessun provider cloud è ammesso dalla guardia se l'utente non lo ha scelto.
2. **Il sorgente lo scarica EE, non il motore.** EE (il launcher, in Rust) scarica l'archivio del commit esatto di un repo **pubblico** da GitHub e lo estrae in una cartella sua; il motore lo legge con `type=local`. Così: il commit è quello e si cita; non serve `git`; e il motore **non ha bisogno di rete** (solo loopback verso Ollama).
3. **La guardia di rete** (rischio 3) fa fallire ogni connessione fuori da loopback. Provata: nella prova 3 il motore genera con la guardia accesa e la registrazione delle `connect()` mostra solo loopback.
4. **L'utente sceglie la chiave per provider.** Scegliere la propria chiave è un gesto esplicito, per provider, con il nome dell'host che riceverà il codice e un avviso che non si può ritirare; solo allora la guardia ammette quell'host (e quel provider), per quell'avvio. La chiave sta nel portachiavi del sistema (lo schema di #14) e arriva al motore dall'ingresso standard, mai nella riga di comando né in un file.
5. **L'interfaccia lo dice.** Testi proposti (non definitivi: lo schermo aspetta `specs/sezioni-nuove/DESIGN.md`, #119). Tutti passano dal sistema di traduzione, con l'inglese come chiave:
   - Modalità locale, sempre visibile in EE e nella scheda dell'app: «Il codice resta su questo computer. Nulla viene inviato fuori.»
   - Con la chiave dell'utente, prima della conferma: «Con la tua chiave, i file di questo repo saranno inviati a {provider} ({host}). Non possiamo ritirarli dopo l'invio.» e, a generazione fatta, sulla pagina: «Generata con la tua chiave di {provider}.»
   - Solo codice pubblico: «ExplainCraft spiega solo codice pubblico.»
   - Le pagine già pronte (decisione 2 del commento) e il link a DeepWiki (decisione 3) sono altre fonti, non toccano questa regola; il link a DeepWiki non copia testo.

## Il nome in un solo punto

- Testo visibile: una costante `NAME` («ExplainCraft») nel modulo del catalogo di EE (`crates/core`, vicino a dove vive la sezione), e le stringhe che lo contengono usano `{name}` nel sistema di traduzione. Cambiare il nome = cambiare quella costante.
- Identificatori che **non** cambiano con il nome (regola 6 di `naming.md`: un cambio di nome cambia solo le etichette): l'`id` del catalogo `explain-engine` e la cartella `<dati>/apps/explain-engine/`. Si propone un id neutro apposta.
- Il nome del repo, del pacchetto e dei file di rilascio è pubblico: **nascono solo dopo** il controllo del marchio (#119). Fino ad allora si parla del «motore di EE».

## Prova su questa macchina

§PROVA§

## Fuori da questo lavoro

Interfaccia di EE (aspetta #119). Spiegazioni già pronte e file firmato (decisioni 2 e 4: lavoro a parte, con il suo tetto di 4 MiB). Creare il repo, pubblicare, costruire e firmare i pacchetti per Windows e macOS (richiedono i computer e le identità di firma). Tradurre i testi. Scegliere o ospitare i modelli cloud.
