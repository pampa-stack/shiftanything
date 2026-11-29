# Specifica: il modulo Explain che usa il motore (#120, compito 4 del piano)

Fase 2/9, 29 novembre 2026, aggiornata dopo la critica ([critica.md](critica.md)) e dopo la costruzione (30 nov: sezioni «Come è andata»). Mandato di SHIFTANYTHING - MAIN (lavoro figlio, AX42). Base `f/pro-371-next-verification` (c756a3c0, con la spec del motore, PR #125). Ramo `f/explaincraft-modulo-ee`. Documenti di partenza, letti per intero: [spec](../explaincraft/spec.md), [piano](../explaincraft/plan.md), [critica](../explaincraft/critica.md), [revisione](../explaincraft/revisione.md), [prove](../explaincraft/prova/README.md), il ticket #120 con il commento delle decisioni, `specs/sezioni-nuove/DESIGN.md` (Explain 07, Prompticraft 08) e il formato v2 del lavoro Explain (ramo `origin/f/ee-spiegazioni-120`: `docs/spiegazioni-ee.md`, `specs/ee-spiegazioni-120/spec.md`, `tools/ee_spiegazioni.py`).

## Cosa si fa

Il pezzo C del piano, **dentro il launcher e senza spedire il motore**: un modulo che

1. **rileva** il motore (un programma dato) e Ollama (`GET /api/tags`, `POST /api/show`), con la causa detta quando qualcosa non va;
2. **avvia** il motore con l'ambiente costruito da zero e la chiave per avvio sullo standard input, e legge la **riga di pronto**;
3. **fa le domande di Explain** (Logica, Codice, Design system, a livello base e avanzato, più le 3 domande frequenti del base) su `POST /chat/completions/stream`, dietro la guardia, dopo aver fatto indicizzare il sorgente (`POST /repo/prepare`);
4. **trasforma le risposte nel formato v2** del lavoro Explain (stesso schema, stesse regole, stesso sigillo `checked`, e il campo `faq` che quel lavoro ha aggiunto), tenendo solo ciò che si può verificare sul sorgente, e **salva** ogni spiegazione con la provenienza (repo, commit, data, modello) più una scheda locale per ciò che il v2 non ha (motore, digest dei modelli, tempi, scartate). Una spiegazione locale porta `mode: "local"`: lo strumento di firma la rifiuta, e non entra mai in un file firmato né in una PR nostra (decisione della regia, 29 nov);
5. è provato con **un Ollama finto e un motore finto** (CI senza modelli) e con una **prova di qualità dei prompt** sul prototipo del motore, fatta in una cartella del worktree e mai committata.

**Fuori** (il mandato lo vieta o lo rimanda): creare il repo del motore, pacchetti, nome pubblico, licenze del pacchetto, l'interfaccia di Explain (le schermate), i modelli cloud e la chiave dell'utente. **Non incluso, confermato dalla regia (seconda PR):** scaricare ed estrarre il sorgente di un repo (piano C2: regola nuova in `docs/install-sources.md` e un estrattore nuovo, rischio 10 della spec del motore). Il modulo parte da **una cartella con il sorgente già estratto e dal commit**, e la controlla comunque (nessun link, collegamenti fisici, file speciali, tetti). Non sa che quella cartella sia davvero quel commit: lo garantirà lo scaricamento.

## Pezzo → repo che lo fa già

Stelle e date non rilette: sono quelle della [spec del motore](../explaincraft/spec.md#pezzo--repo-che-lo-fa-già) (29 nov). Per il codice di questo lavoro contano le mancanze verificate qui.

| Pezzo | Chi lo fa già | Cosa manca (verificato nel codice) |
|---|---|---|
| Motore di spiegazione | `AsyncFuncAI/deepwiki-open` (MIT), commit `327da973`, **letto solo nel prototipo** (`lavoro-prova/`, non nel repo) | Il contratto che serve: `POST /repo/prepare` (eventi SSE `ready`, `progress`, `done`, `error`) e `POST /chat/completions/stream` (testo semplice a pezzi; `425` se il repo non è indicizzato). Due livelli, tre parti, citazioni con commit: non ci sono (spec del motore, «Cosa il motore non fa») |
| API di Ollama | `ollama/ollama` v0.40.19 (MIT) | `/api/tags` dà `name`, `digest`, `remote_host`, `remote_model` per modello (`api/types.go:1053-1060`, v0.40.19); `/api/show` (corpo `{"model": …}`) dà `remote_host` e `remote_model` (`api/types.go:927-940`). **Nessun client nel launcher né in `storytold/craft-ai-integrations`** (rev `0d76ea0`: `ai-core` ha `Endpoint::is_loopback`, `ai-openai` parla con Ollama come endpoint compatibile con OpenAI; niente `/api/tags`). `remote_host` non è mai stato visto su un modello cloud vero |
| Formato e regole delle spiegazioni | `tools/ee_spiegazioni.py` e `docs/spiegazioni-ee.md` (ramo `origin/f/ee-spiegazioni-120`, commit `d9c303e7`, nostro, non ancora unito) | Solo Python e solo per il catalogo: **non c'è un lettore Rust** («un lavoro successivo», `docs/spiegazioni-ee.md`). Qui si scrivono i tipi e le regole che non servono a un clone in `crates/core` |
| Client HTTP verso loopback | `crates/native/src/http.rs` (`is_loopback`, agenti `ureq` senza proxy) | GET di piccole risposte e download; **nessun POST con corpo JSON**. Il client del motore è piccolo e nuovo, riusa `is_loopback` e lo stesso modo di costruire l'agente |
| Chiave casuale | `getrandom` 0.3, già in `crates/native` | niente |
| Processo figlio con ambiente da zero | `std::process::Command` (`env_clear`), `crates/native/src/process.rs` (per le app) | `process.rs` non pulisce l'ambiente e lancia app con finestra; il motore è un servizio con stdin e stdout in pipe: codice nuovo e corto (gruppo di processi con `rustix`, già dipendenza) |
| Sha-256, file atomici | `sha2`, `tempfile`, già dipendenze | niente |
| Sha-1 dei file «blob» di git | nessuno | `blob` (v2) è lo sha git del file: serve **`sha1` 0.10** (RustCrypto, MIT OR Apache-2.0, stessa famiglia di `sha2`); unica dipendenza nuova |
| Guardia, ambiente, rete | `specs/explaincraft/prova/guardia_motore.py` (prototipo, 25 test) | Non cambia qui. Il modulo la usa dal fuori e **non ci si fida**: controlla da sé loopback, niente proxy, modelli |

Non adottato: i crate `ai-*` di `storytold/craft-ai-integrations` (una dipendenza git su tutto lo stack AI per una funzione, `is_loopback`, che `http.rs` ha già, e senza il client di `/api/tags`): è uno scostamento dalla regola 9 di `AGENTS.md` e lo dichiaro; il rilevamento di Ollama è il candidato a salire in `craft-ai-integrations` con una PR a sé. Non adottato nemmeno un client LLM nostro verso Ollama. La spec del motore ha deciso che le domande passano dal motore e dalla sua guardia, non da un secondo client dentro Explain (critica, punto 13).

## Il nome in un solo punto

`explain::NAME = "ExplainCraft"` in `crates/core/src/explain/mod.rs`; `explain::ENGINE_ID = "explain-engine"`. Nessun altro file del modulo contiene il nome: i testi per l'interfaccia (quando arriveranno) useranno `{name}`. I messaggi di errore del modulo non lo contengono. Un test controlla che i prompt non lo contengano. Il nome del repo, del pacchetto e dei file di rilascio non nasce qui: il controllo del marchio lo fa la regia (decisione 3 del 29 nov).

## Il contratto con il motore (quello che chiede il modulo)

Il pacchetto del motore non esiste ancora; questo è ciò che il suo programma d'avvio (`avvio`, piano pezzo A) dovrà fare, ed è scritto anche in `docs/explain-module.md`. Il motore finto dei test lo rispetta.

| | |
|---|---|
| Programma | un percorso e argomenti fissi dati dal chiamante (`EngineLaunch`): il layout installato (`--app-dir`, `--config-dir`, `--tiktoken-cache`, la scelta della porta) è dell'`avvio` |
| Argomenti che aggiunge il modulo | `--read-root`, `--workdir`, `--ollama-host http://127.0.0.1:<porta>`, un `--allow-model` per modello |
| Ambiente | **da zero** (`env_clear`): `PATH` (una cartella vuota nostra), `LOG_FILE_PATH`, `NODE_ENV`, `HOME` e `TMPDIR`; su Windows `APPDATA`, `USERPROFILE`, `LOCALAPPDATA`, `TEMP`, `TMP`, `SYSTEMROOT`, `SYSTEMDRIVE`. Niente proxy, chiavi, `.env`, `OLLAMA_HOST` dell'utente. Un test lo prova: il processo di test ha molte più variabili, al motore ne arrivano solo queste |
| Chiave | 32 byte da `getrandom`, 64 caratteri esadecimali, **prima riga dello standard input**; mai in argomenti, file, variabili o log (un test cerca una chiave negli argomenti e nel testo degli errori; l'output del motore si ripulisce della chiave) |
| Pronto | una riga `{"ready":true,"port":N}` sullo standard output **dopo il bind** (N ≥ 1024); altre righe prima sono ignorate (64 righe al massimo) |
| Uscita | il motore **esce da solo quando lo standard input si chiude** (così esce anche se il launcher muore). Su Unix parte in un gruppo suo e `Drop` uccide il gruppo; su Windows si ferma solo il figlio diretto (nessun Job Object: `unsafe` è vietato) |
| Pipe | standard output e standard error si leggono fino alla fine in due thread: una pipe piena non blocca il motore. Le ultime 20 righe servono ai messaggi d'errore |
| Auto-controllo | prima di mandare un sorgente: chiave sbagliata → 401, `Origin` → 403, provider diverso da `ollama` → 400. Un motore che non è dietro la sua guardia non passa |
| Chiamate | `Authorization: Bearer <chiave>`, `Host: 127.0.0.1:<porta>`, nessun `Origin`, nessun proxy, nessun reindirizzamento: `GET /health`, `POST /repo/prepare` (eventi `progress`, `done`, `error`), `POST /chat/completions/stream` (testo a pezzi, fino a 64 KiB; `425` se non indicizzato). Corpo: `repo_url` (la cartella), `type=local`, `provider=ollama`, `model`, `language=en`, `messages` |
| Nome della cartella | l'indice di upstream è per **nome di cartella** (`databases/<nome>.pkl`, verificato): la cartella si chiama `<id>-<commit, 12 caratteri>` e il modulo lo impone |

La guardia rifiuta in ogni caso: provider diverso da `ollama`, un modello fuori elenco, un sorgente con link, una cartella fuori da `--read-root`.

## Rilevare

- **Ollama.** Indirizzo di base `http://127.0.0.1:11434`, o quello che l'utente ha detto. **Deve essere loopback** (`is_loopback`): un Ollama su un'altra macchina è codice che esce dal computer, e la decisione («la tua chiave», oppure vietato) è di Pampa (spec del motore, rischio 7, e piano, compito 1). **Qui è vietato**, con l'errore detto: `NotLocal`. Si guarda: Ollama risponde? (`GET /api/tags`, 10 s in tutto); per ogni modello fissato (`nomic-embed-text:latest`, `qwen3:1.7b`): c'è? il suo `digest` è quello atteso? `POST /api/show` non ha `remote_host` né `remote_model`? Esiti separati: `Ok`, `Missing`, `WrongDigest`, `Remote`. Un modello che non è `Ok` **blocca il compito**.
- **I digest attesi** sono due costanti, lette dal prototipo con `ollama pull` il 29 nov: `nomic-embed-text:latest` = `0a109f422b47e3a30ba2b10eca18548e944e8a23073ee3f3e947efcf3c45e59f`, `qwen3:1.7b` = `8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7`. Se la libreria di Ollama aggiorna quel tag, il modulo rifiuta finché non si cambia la costante: è voluto (un modello diverso dà spiegazioni diverse), ma è un costo e va detto all'utente.
- **Motore.** `engine_present(programma)`: il file esiste, è un file normale (non un link) ed è eseguibile (Unix). La ricetta di installazione del launcher non c'è ancora: il modulo non la presume.

## Le domande

Nove domande, tutte scritte da noi, versionate (`PROMPT_VERSION`), in inglese (la lingua dell'istruzione; l'uscita è bilingue):

| Parte | Base (non tecnico) | Avanzato (tecnico) |
|---|---|---|
| Logica | cosa fa e in che ordine, parole semplici | la catena delle parti e dei passaggi, con i nomi nel codice |
| Codice | di cosa è fatto, a grandi parti | cartelle, moduli, funzioni principali, dipendenze |
| Design system | come si presenta (colori, forme, schermate); se non c'è, lo dice | token, temi, file dove si definiscono; se non c'è, lo dice |
| **Domande frequenti** (solo base, 3) | 1. A cosa serve e a chi? 2. Che cosa serve per usarlo? 3. Quali file o cartelle legge, scrive o salva? (non «manda dati fuori?»: l'assenza non si prova con una riga) | — |

**Formato di risposta chiesto al modello** (fissato dalla prova di qualità, sotto): blocchi di quattro righe `IT:`, `EN:`, `FILE:`, `LINE:`, separati da una riga vuota, più la riga `NONE: <motivo>` per il design system quando non c'è. Il modello **non** scrive intervalli di righe né citazioni nel senso del v2: scrive il file e **una riga copiata**; il numero di riga lo trova il modulo.

## Dal testo del modello alla voce v2

Il v2 (`docs/spiegazioni-ee.md` del lavoro Explain) è rigido: ogni affermazione ha `text` con `it` ed `en` (1–600 caratteri, solo testo), da 1 a 4 citazioni `{path, lines, quote, blob}`, da 1 a 8 affermazioni per parte e livello, chiavi esatte. La risposta del motore è prosa di un modello da 1,4 GB. Il modulo **non si fida del modello**:

1. **Parse.** Blocchi `IT/EN/FILE/LINE`, con tolleranza per elenchi puntati e `**grassetto**`; un nuovo `IT:` apre un blocco; blocchi incompleti o con un campo ripetuto sono scartati (motivo registrato, mai il testo); `<think>…</think>` si toglie; `NONE: motivo` per il design system.
2. **Testo.** Regole di `text_errors` del v2 (lunghezza, categorie Unicode Cc/Cf/Co, niente `<` `>`, link, segreti, percorsi del computer, token lunghi), dopo aver tolto `**`. `it` uguale a `en` = non tradotta, scartata.
3. **Citazione.** `FILE` è un percorso normale (`path_error` del v2, il prefisso della cartella assoluta si toglie) di un file che **esiste nel sorgente**, normale, non binario, sotto 1 MiB, con il nome scritto come sul disco. `LINE` (con spazi ridotti, anche senza gli apici o i backtick che il modello aggiunge) deve avere almeno 12 caratteri e comparire **alla lettera** in una riga di quel file: il modulo trova la **prima riga** che la contiene e scrive `lines = "N-N"`, `quote` (la riga intera se sta tra 12 e 160 caratteri), `blob` (sha git dei byte). Una riga di un'altra riga o inventata = scartata. Una sola riga: se il modello ne copia due, non si trova e si scarta.
4. **Livello avanzato.** Ogni nome tra apici inversi, e ogni parola con la forma di un identificatore (`snake_case`, `CamelCase`, `a::b`, `f()`), deve comparire nella riga citata o nel percorso (regola v2 estesa: la critica ha mostrato che un modello dimentica i backtick).
5. **Pertinenza.** Almeno una parola significativa della frase `en` (4 lettere o più, non comune) deve comparire nella riga o nel percorso citato (stessa parola o stesse prime 4 lettere: `colour`/`colors`). **Aggiunta dopo la prima prova su hexyl**: il modello citava una riga di licenza per «è un'utility per visualizzare i dati binari». È un filtro, non una prova: una frase può condividere una parola con la riga ed essere falsa.
6. **Niente copiato, niente iniezione.** Il testo `en` non ripete 10 parole di fila del README né delle righe citate (regola v2); una frase di almeno 25 caratteri che compare alla lettera nel file citato o nel README è scartata (un repo ostile può scrivere il blocco già pronto).
7. **Assemblaggio.** Da 1 a 8 candidate (senza testi uguali) per parte e livello. **Se una parte e un livello restano a zero dopo i tentativi (2 per domanda) la voce non si salva** e l'errore dice quale domanda e perché (regola 15 di AGENTS.md). Eccezione: `design_none` solo se **tutte e due** le domande del design system dicono `NONE` **e** nessun percorso del sorgente somiglia a un file di design (`tailwind.config`, `theme`, `token`, `design`, `color`, `palette`, `.css`, `.scss`, `components/ui/`: la stessa lista dello strumento Python); il testo di `design_none` è fisso e bilingue, le parole del modello restano nella scheda.
8. **Regole del v2** su tutta la voce (`validate`, ambito `Local`) e **sigillo** `checked` (stesso calcolo del Python: JSON compatto, chiavi ordinate, `ensure_ascii=False`; riprodotto su voci vere).

**Cosa prova e cosa no.** File, riga, frase e nomi esistono alla lettera nella cartella; la frase e la riga hanno una parola in comune. **Non prova che la frase sia vera.** `blob` viene dai byte della cartella: con `export-subst` o un attributo `eol` può non essere quello del commit (`build --ricontrolla` lo direbbe). Il sigillo è di integrità, come nel v2.

**Campi per un repo qualunque.** `id` = `<proprietario>--<repo>` minuscolo (caratteri fuori da `[a-z0-9.-]` → `-`; oltre 80 caratteri si taglia con un suffisso di hash), oppure l'`id` della scheda se il chiamante lo dà; `release` e `tag` = quelli dati, altrimenti i primi 12 caratteri del commit; `generated_at` = data UTC; `model` = `qwen3:1.7b`; **`mode` = `local`**.

## La scheda locale e le domande frequenti

**Le domande frequenti stanno nella voce.** La regia ha deciso (29 nov) un formato solo e il lavoro Explain ha aggiunto al v2 il campo `faq` (commit `5045ed84`): esattamente 3 voci `{question: {it,en}, answer: {it,en}, cites}`, con la risposta controllata come un'affermazione di livello base. Il modulo lo scrive (`voce::Faq`) **solo se tutte e tre hanno una citazione vera**; con meno la voce non ha `faq`, la scheda dice quali mancano e `complete` è falso: non si presenta come completa. (Prima di quel commit avevo una scheda con lo stesso schema, tolta.)

**La scheda** `<commit>.local.json` (formato `explain-local-1`, solo per questo computer, mai firmata, mai in un indice) ha solo ciò che il v2 non ha, e nessun contenuto della spiegazione: `engine`, `engine_version`, `prompt_version`, `mode: local`, `ollama_base`, i due modelli con digest, per domanda i tentativi, i secondi, le tenute, le **scartate con il motivo** (senza il testo se scartate per le regole del testo) e la `NONE`; `entry_sha256` (lega la scheda alla voce); `cited_files` (percorso e sha git di ogni file citato, `faq` compresa); `faq_without_answer` e `complete`.

**Una spiegazione locale non entra mai in un file firmato né in una PR nostra** (decisione della regia): la voce ha `mode: "local"`, un valore che il v2 non ammette (`MODES = ("code", "docs")`); **provato** con `check_entry` dello strumento al commit `d9c303e7`: la stessa voce con `mode` assente è accettata, con `mode: "local"` è rifiutata («mode deve essere code o docs»). Il modulo la scrive solo sotto `<dati>/explanations/`; un test controlla che `validate(…, Scope::Catalog)` la rifiuti.

## Dove si salva

`<dati>/explain-engine/explanations/<id>/<commit>.json` (voce) e `….local.json` (scheda), scritti con file temporaneo e rinomina, in questo ordine (voce prima: una scheda senza voce non conta). `<dati>` lo sceglie Explain; `<dati>/explain-engine/` è anche la radice di `home/` del motore (spec del motore, rischio 12). `forget(dati)` cancella `home/` e le spiegazioni: è il «Cancella i dati» del piano (C8) senza interfaccia. I testi della regola di Pampa (modalità locale, `{name} spiega solo codice pubblico`, `{name} non è un prodotto ArtCraft`) sono dell'interfaccia: qui sono costanti in inglese con `{name}`, nel catalogo `i18n` ci andranno con le schermate (regola 16: inglese come chiave; nessuna schermata in questo lavoro).

## Sicurezza e limiti

- **Solo loopback.** Un URL di Ollama o del motore che non passa `is_loopback` è un errore prima di ogni richiesta. Gli agenti `ureq` sono costruiti con `proxy(None)`: la chiave non passa da un proxy di sistema. Nessun reindirizzamento (`max_redirects(0)`).
- **La chiave** sta in un tipo il cui `Debug` non la stampa; nessun messaggio d'errore la contiene (l'output del motore e i corpi d'errore si ripuliscono della chiave; un test lo prova con un motore che la ripete nell'errore). `Drop` del motore: chiude lo standard input, aspetta 3 s, poi `kill`. Su Windows e Unix.
- **Il sorgente è dato.** All'apertura il modulo percorre la cartella con `symlink_metadata`: un link, una giunzione, un file con più nomi (Unix), un file speciale o più di 100.000 voci = errore (la guardia lo ripete). A ogni lettura: `symlink_metadata` regolare, percorso canonico uguale a quello chiesto (stessa grafia, nessun link in mezzo), file aperto con lo stesso dispositivo e inode, nomi di dispositivo e `:` di Windows rifiutati, tetto di 1 MiB. **Resta una finestra** fra il controllo e l'apertura (un link messo in una cartella intermedia nel frattempo): chiuderla vuole `openat` con `O_NOFOLLOW` componente per componente; su Windows i collegamenti fisici non si controllano. Il sorgente lo ha scaricato il nostro codice, non è modificato da un avversario mentre gira: è un limite dichiarato, non una difesa.
- **Le risposte del modello sono dato.** Non si eseguono, non si seguono link; l'uscita è solo testo (regole del v2), mai HTML.
- **Tempi.** Le domande durano da 77 a 93 s su hexyl con 2 CPU (spec del motore, prove 4 e 5): 9 domande e l'indicizzazione sono circa 16 minuti per 22 file. Il chiamante dà `ask_timeout` e `index_timeout` (nessun minimo imposto dal modulo); un `AtomicBool` annulla e ferma il motore, che sblocca la lettura; con 2 tentativi per domanda il caso peggiore è il doppio. Il motore non si dà per morto per una risposta lenta (piano C4). Una risposta oltre 64 KiB si taglia; un errore HTTP del motore su una domanda è un tentativo perso, non la fine delle nove.
- **Non provato qui:** Windows e macOS, un repo medio o grande, un Ollama con GPU, un modello più grande, la chiave dell'utente e i provider cloud, il passaggio da un programma d'avvio vero (esiste solo il prototipo con un adattatore).

## Prove per dire «fatto»

1. **Contratto con un Ollama finto** (`/api/tags`, `/api/show`): modello presente, assente, digest sbagliato, cloud, Ollama spento, indirizzo non loopback.
2. **Contratto con un motore finto** (processo vero, esempio di `cargo`, in `crates/native/examples/`): chiave sullo standard input e non altrove, ambiente senza le variabili dell'utente, riga di pronto, uscita prima del pronto, `Host` e `Origin`, `401` con la chiave sbagliata, `425`, evento `error` dell'indicizzazione, risposta a pezzi, annullamento, `Drop` che chiude il processo.
3. **Dal testo alla voce**: citazioni vere, riga inventata (scartata), file inesistente, percorso con `..`, link simbolico (Unix), nome in apici inversi assente, testo con `<`, due lingue, 9 domande che producono una voce completa, una domanda che non produce nulla → nessun file salvato, `design_none`.
4. **Il v2 vero**: una voce del lavoro Explain (committata come fixture, con la provenienza scritta) si legge, si valida e si risigilla con **lo stesso `content_sha256`**; il corpus delle 20 voci è passato una volta a mano (esito nella PR).
5. **Qualità dei prompt** sul prototipo (hexyl, `qwen3:1.7b`): tasso di candidate valide, di scartate e perché, e le affermazioni controllate a mano contro il sorgente (vere, parziali, false). Esito in `specs/explaincraft-modulo-ee/prova/`.
6. Il nome compare in un solo punto; nessuna richiesta del modulo parte verso un indirizzo non loopback.
7. Checks di AGENTS.md: `cargo fmt --all --check`, `clippy -p … --all-targets -- -D warnings`, `cargo test -p …` per `core` e `native`; `cargo xtask wasm` perché si tocca `core`; generatori del catalogo e test Python e node della repo dopo aver unito la base.

## Dove si scostano le regole di AGENTS.md

- **Regola 11 (solo Rust):** il modulo è Rust; la prova di qualità usa il prototipo (Python di terzi) e vive fuori dal repo. L'esempio-adattatore del prototipo è in Rust.
- **Regola 14 e 21 (automazione, accessibilità):** valgono per le schermate; questo lavoro non ne ha. Il modulo non cambia stato del motore da un pannello: espone funzioni che l'interfaccia di automazione potrà registrare.
- **Regola 26 (licenze):** una dipendenza nuova, `sha1` (MIT OR Apache-2.0).
- **Regola 17:** nessuna modifica a `.github/workflows/`.

## Come è andata (30 nov)

**Codice e test.** `core`: 39 test del modulo (parser, ancoraggio, assemblaggio con le domande frequenti e `design_none`, regole del v2, sigillo, giudizio sui modelli); **le 20 voci vere del lavoro Explain (commit `d9c303e7`, 3 con `faq`) si leggono, passano le regole del catalogo e riproducono lo stesso `content_sha256`**; tre voci sono fixture (provenienza in `PROVENANCE.md`). `native`: 18 test del contratto con un Ollama finto (risposte registrate) e un motore finto (processo vero): chiave, ambiente, pronto, uscita, guardia, `425`, errore di indicizzazione, annullamento, nipoti, pipe piena, una corsa intera con voce e scheda salvate, e la voce locale rifiutata dalle regole del catalogo. Suite completa di `core` e `native` 1055 test ok; clippy `-D warnings` e fmt puliti; wasm ok; test Python (511, con `jsonschema`) e node ok. Lo strumento di firma al commit `d9c303e7` rifiuta la stessa voce con `mode: "local"` («mode deve essere code o docs»).

**Qualità.** Soglia del 90 % **non raggiunta** con `qwen3:1.7b`: [prova/RISULTATI.md](prova/RISULTATI.md). Su fd (tenuto da parte) 8 tenute: 6 vere, 1 parziale, 1 falsa nel livello base; su css 4 tenute: 1 vera, 1 parziale, 2 false; nessuna voce completa; hexyl peggio. Il modulo scarta ciò che non regge ma una frase falsa con una riga vera e una parola in comune passa: **non è pronto a produrre spiegazioni da solo**. Ticket per rifare il giro con un modello più grande: #155.

**Revisione** (Claude a contesto pulito, GLM in 429): vedi la tabella nella PR.

