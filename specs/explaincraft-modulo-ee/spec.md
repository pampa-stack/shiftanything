# Specifica: il modulo Explain che usa il motore (#120, compito 4 del piano)

Fase 2/9, 29 novembre 2026. Mandato di SHIFTANYTHING - MAIN (lavoro figlio, AX42). Base `f/pro-371-next-verification` (c756a3c0, con la spec del motore, PR #125). Ramo `f/explaincraft-modulo-ee`. Documenti di partenza, letti per intero: [spec](../explaincraft/spec.md), [piano](../explaincraft/plan.md), [critica](../explaincraft/critica.md), [revisione](../explaincraft/revisione.md), [prove](../explaincraft/prova/README.md), il ticket #120 con il commento delle decisioni, `specs/sezioni-nuove/DESIGN.md` (Explain 07, Prompticraft 08) e il formato v2 del lavoro Explain (ramo `origin/f/ee-spiegazioni-120`: `docs/spiegazioni-ee.md`, `specs/ee-spiegazioni-120/spec.md`, `tools/ee_spiegazioni.py`).

## Cosa si fa

Il pezzo C del piano, **dentro il launcher e senza spedire il motore**: un modulo che

1. **rileva** il motore (un programma dato) e Ollama (`GET /api/tags`, `POST /api/show`), con la causa detta quando qualcosa non va;
2. **avvia** il motore con l'ambiente costruito da zero e la chiave per avvio sullo standard input, e legge la **riga di pronto**;
3. **fa le domande di Explain** (Logica, Codice, Design system, a livello base e avanzato, più le 3 domande frequenti del base) su `POST /chat/completions/stream`, dietro la guardia, dopo aver fatto indicizzare il sorgente (`POST /repo/prepare`);
4. **trasforma le risposte nel formato v2** del lavoro Explain (stesso schema, stesse regole, stesso sigillo `checked`), tenendo solo ciò che si può verificare sul sorgente, e **salva** ogni spiegazione con la provenienza (repo, commit, data, modello) più una scheda locale per ciò che il v2 non ha (motore, digest del modello, modalità, tempi, domande frequenti);
5. è provato con **un Ollama finto e un motore finto** (CI senza modelli) e con una **prova di qualità dei prompt** sul prototipo del motore, fatta in una cartella del worktree e mai committata.

**Fuori** (il mandato lo vieta o lo rimanda): creare il repo del motore, pacchetti, nome pubblico, licenze del pacchetto, l'interfaccia di Explain (le schermate), i modelli cloud e la chiave dell'utente. **Non incluso, per scelta mia:** scaricare ed estrarre il sorgente di un repo (piano C2: regola nuova in `docs/install-sources.md` e un estrattore nuovo, rischio 10 della spec del motore). Il mandato elenca rilevare, avviare, domandare, salvare; il modulo parte da **una cartella con il sorgente già estratto, senza link, e dal commit**, e la controlla comunque (nessun link, tetti).

## Pezzo → repo che lo fa già

Stelle e date non rilette: sono quelle della [spec del motore](../explaincraft/spec.md#pezzo--repo-che-lo-fa-già) (29 nov). Per il codice di questo lavoro contano le mancanze verificate qui.

| Pezzo | Chi lo fa già | Cosa manca (verificato nel codice) |
|---|---|---|
| Motore di spiegazione | `AsyncFuncAI/deepwiki-open` (MIT), commit `327da973`, **letto solo nel prototipo** (`lavoro-prova/`, non nel repo) | Il contratto che serve: `POST /repo/prepare` (eventi SSE `ready`, `progress`, `done`, `error`) e `POST /chat/completions/stream` (testo semplice a pezzi; `425` se il repo non è indicizzato). Due livelli, tre parti, citazioni con commit: non ci sono (spec del motore, «Cosa il motore non fa») |
| API di Ollama | `ollama/ollama` v0.40.19 (MIT) | `/api/tags` dà `name` e `digest` per modello; `/api/show` dà `remote_host` per un modello cloud. Il launcher non ha nessun client |
| Formato e regole delle spiegazioni | `tools/ee_spiegazioni.py` e `docs/spiegazioni-ee.md` (ramo `origin/f/ee-spiegazioni-120`, nostro) | Solo Python e solo per il catalogo: **non c'è un lettore Rust** («un lavoro successivo», `docs/spiegazioni-ee.md`). Qui si scrivono i tipi e le regole che non servono a un clone in `crates/core` |
| Client HTTP verso loopback | `crates/native/src/http.rs` (`is_loopback`, agenti `ureq` senza proxy) | Solo GET e piccole risposte; **nessun POST con corpo né lettura a flusso**. Il client del motore è piccolo e nuovo, riusa `is_loopback` e lo stesso modo di costruire l'agente |
| Chiave casuale | `getrandom` 0.3, già in `crates/native` | niente |
| Processo figlio con ambiente da zero | `std::process::Command` (`env_clear`), `crates/native/src/process.rs` (per le app) | `process.rs` lancia app con finestra; il motore è un servizio con stdin e stdout in pipe: codice nuovo e corto |
| Sha-256, file atomici | `sha2`, `tempfile`, già dipendenze | niente |
| Sha-1 dei file «blob» di git | nessuno | `blob` (v2) è lo sha git del file: serve **`sha1` 0.10** (RustCrypto, MIT OR Apache-2.0, stessa famiglia di `sha2`); unica dipendenza nuova |
| Guardia, ambiente, rete | `specs/explaincraft/prova/guardia_motore.py` (prototipo, 25 test) | Non cambia qui. Il modulo la usa dal fuori e **non ci si fida**: controlla da sé loopback, niente proxy, modelli |

Non adottato: un client LLM nostro verso Ollama. La spec del motore ha deciso che le domande passano dal motore e dalla sua guardia, non da un secondo client dentro Explain (critica, punto 13).

## Il nome in un solo punto

`explain::NAME = "ExplainCraft"` in `crates/core/src/explain/mod.rs`; `explain::ENGINE_ID = "explain-engine"`. Nessun altro file del modulo contiene il nome: i testi per l'interfaccia (quando arriveranno) useranno `{name}`. I messaggi di errore del modulo non lo contengono. Un test lo controlla (nessun sorgente del modulo, a parte la costante, contiene «ExplainCraft»). Il nome del repo, del pacchetto e dei file di rilascio non nasce qui: il controllo del marchio lo fa la regia (decisione 3 del 29 nov).

## Il contratto con il motore (quello che chiede il modulo)

Il pacchetto del motore non esiste ancora; questo è ciò che il suo programma d'avvio (`avvio`, piano pezzo A) dovrà fare. Il motore finto dei test lo rispetta, e il prototipo della prova lo rispetta tramite un piccolo adattatore.

| | |
|---|---|
| Programma | un percorso e argomenti fissi, dati dal chiamante (`EngineLaunch`) |
| Argomenti che aggiunge il modulo | `--read-root <cartella dei sorgenti>`, `--workdir <cartella di lavoro>`, `--ollama-host http://127.0.0.1:<porta>`, e un `--allow-model <nome>` per ogni modello fissato: gli stessi del prototipo della guardia |
| Ambiente | **costruito da zero** (`env_clear`): `HOME` (Linux, macOS) o `APPDATA` (Windows) = `<dati>/home`; `LOG_FILE_PATH`; `NODE_ENV=production`; `PATH` = una cartella vuota nostra; su Windows `SYSTEMROOT`, `TEMP`, `TMP` (senza, i socket e i numeri casuali di Python falliscono: revisione, punto 9). Niente proxy, chiavi, `.env`, `OLLAMA_HOST` dell'utente |
| Chiave | 32 byte da `getrandom`, in esadecimale (64 caratteri), **prima riga dello standard input**, poi newline; mai in argomenti, file, variabili d'ambiente o log |
| Pronto | una riga JSON sullo standard output `{"ready":true,"port":N}` (N tra 1024 e 65535); altre righe prima sono ignorate (al massimo 64 righe e 16 KiB, 180 s) |
| Uscita prima del pronto | errore con il codice e le ultime righe dello standard error, **senza la chiave** |
| Chiamate | `Authorization: Bearer <chiave>`, `Host: 127.0.0.1:<porta>`, **nessun `Origin`**, nessun proxy: `POST /repo/prepare`, `POST /chat/completions/stream`, `GET /health`. Corpo: `repo_url` (la cartella del sorgente), `type=local`, `provider=ollama`, `model`, `language`, `messages` |
| Indicizzazione | SSE: l'evento `done` chiude bene, `error` chiude male (il testo dell'errore si mostra, tagliato), `progress`/`ready`/commenti si ignorano; tetto di tempo dato dal chiamante (di base 30 minuti) |
| Risposta | testo a pezzi, UTF-8, fino a 64 KiB; un `425` vuol dire «non indicizzato»; un 4xx o 5xx porta `{"error"}` o `{"detail"}` che si mostra tagliato |

La guardia rifiuta in ogni caso: provider diverso da `ollama`, un modello fuori elenco, un sorgente con link, una cartella fuori da `--read-root`.

## Rilevare

- **Ollama.** Indirizzo di base `http://127.0.0.1:11434`, o quello che l'utente ha detto. **Deve essere loopback** (`is_loopback`): un Ollama su un'altra macchina è codice che esce dal computer, e la decisione («la tua chiave», oppure vietato) è di Pampa (spec del motore, rischio 7, e piano, compito 1). **Qui è vietato**, con l'errore detto: `NotLocal`. Si guarda: Ollama risponde? (`GET /api/tags`, 5 s); per ogni modello fissato (`nomic-embed-text:latest`, `qwen3:1.7b`): c'è? il suo `digest` è quello atteso? `POST /api/show` non ha `remote_host` né `remote_model`? Esiti separati: `Ok`, `Missing`, `WrongDigest`, `Remote`. Un modello che non è `Ok` **blocca il compito**.
- **I digest attesi** sono due costanti, lette dal prototipo con `ollama pull` il 29 nov: `nomic-embed-text:latest` = `0a109f422b47e3a30ba2b10eca18548e944e8a23073ee3f3e947efcf3c45e59f`, `qwen3:1.7b` = `8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7`. Se la libreria di Ollama aggiorna quel tag, il modulo rifiuta finché non si cambia la costante: è voluto (un modello diverso dà spiegazioni diverse), ma è un costo e va detto all'utente.
- **Motore.** `engine_present(programma)`: il file esiste, è un file normale (non un link) ed è eseguibile (Unix). La ricetta di installazione del launcher non c'è ancora: il modulo non la presume.

## Le domande

Nove domande, tutte scritte da noi, versionate (`PROMPT_VERSION`), in inglese (la lingua dell'istruzione; l'uscita è bilingue):

| Parte | Base (non tecnico) | Avanzato (tecnico) |
|---|---|---|
| Logica | cosa fa e in che ordine, parole semplici | la catena delle parti e dei passaggi, con i nomi nel codice |
| Codice | di cosa è fatto, a grandi parti | cartelle, moduli, funzioni principali, dipendenze |
| Design system | come si presenta (colori, forme, schermate); se non c'è, lo dice | token, temi, file dove si definiscono; se non c'è, lo dice |
| **Domande frequenti** (solo base, 3) | 1. A cosa serve e a chi? 2. Che cosa serve per usarlo? 3. Manda dati fuori dal computer, o ne salva? | — |

**Formato di risposta chiesto al modello** (fissato dalla prova di qualità, sotto): blocchi di quattro righe `IT:`, `EN:`, `FILE:`, `LINE:`, separati da una riga vuota, più la riga `NONE: <motivo>` per il design system quando non c'è. Il modello **non** scrive intervalli di righe né citazioni nel senso del v2: scrive il file e **una riga copiata**; il numero di riga lo trova il modulo.

## Dal testo del modello alla voce v2

Il v2 (`docs/spiegazioni-ee.md`) è rigido: ogni affermazione ha `text` con `it` ed `en` (1–600 caratteri, solo testo), da 1 a 4 citazioni `{path, lines, quote, blob}` verificate sul commit, da 1 a 8 affermazioni per parte e livello, chiavi esatte. La risposta del motore è prosa di un modello da 1,4 GB. Il modulo **non fidandosi del modello** costruisce la voce così:

1. **Parse.** Ogni blocco `IT/EN/FILE/LINE` diventa una candidata. Un blocco malformato è scartato (motivo registrato).
2. **Testo.** Si applicano le regole di `text_errors` (v2): lunghezza, categorie Unicode `Cc/Cf/Co/Cs`, niente `<` `>`, niente link, niente sequenze che sembrano segreti, niente token lunghi. Il Markdown del modello (`**`, `#`) si toglie prima, perché il v2 vuole testo.
3. **Citazione.** `FILE` deve essere un percorso normale (regole di `path_errors`, v2) di un file che **esiste nel sorgente**, non è un link né binario e sta sotto i tetti. `LINE`, con gli spazi ridotti a uno, deve comparire **alla lettera** in una riga di quel file (da 12 a 160 caratteri veri). Il modulo trova la **prima riga** che la contiene e scrive `lines = "N"` (o `N-M` se la riga copiata è di più righe consecutive, al massimo 200), `quote` = la riga ridotta, `blob` = lo sha git del file. Una riga che non c'è = candidata **scartata**: il modello non può inventare una citazione.
4. **Livello avanzato.** Ogni nome tra apici inversi nel testo deve comparire nelle righe citate o nel percorso (regola v2); altrimenti scartata.
5. **Niente copiato.** Il testo `en` non ripete 10 parole di fila del README né delle righe citate (regola v2). Il README è letto dal sorgente.
6. **Assemblaggio.** Per ogni parte e livello da 1 a 8 candidate valide (le prime 8, senza testi uguali). **Se una parte e un livello restano a zero dopo i tentativi** (di base 2 per domanda) la voce **non si salva** e il risultato dice quale domanda e perché: nessuna spiegazione parziale presentata come completa (regola 15 di AGENTS.md). Unica eccezione: se tutte e due le domande del design system rispondono `NONE:` (o non hanno nessuna candidata valida e almeno una ha `NONE`), la parte `design` resta vuota con `design_none {it, en}` dal motivo del modello (passato dagli stessi controlli del testo).
7. **Controllo finale = regole del v2**, tutte quelle che non richiedono un clone: chiavi esatte, id, repo, release, tag, commit (40 esadecimali), data, modello, tetto di 32 KiB, sezioni e livelli, conteggi. **Sigillo** `checked {commit, content_sha256}`: stesso calcolo del Python (`json.dumps(sort_keys, separators=(",",":"), ensure_ascii=False)` della voce senza `checked`); provato contro una voce vera del lavoro Explain.

**Cosa il controllo prova e cosa no** (come per il v2): file, riga, frase e nomi esistono alla lettera a quel commit. **Non prova che la frase sia vera.** Con un modello da 1,4 GB la prova di qualità (sotto) dà il tasso di affermazioni vere su un repo; la spiegazione dice sempre il modello, e l'interfaccia dovrà dirlo.

**Campi della voce per un repo qualunque.** `id` = `<proprietario>--<repo>` in minuscolo, caratteri fuori da `[a-z0-9._-]` diventano `-`, al massimo 80. `repo` = `https://github.com/<proprietario>/<repo>`. `commit` come dato. `release` e `tag` = quelli dati dal chiamante, altrimenti i primi 12 caratteri del commit (il v2 li vuole e un archivio per commit non ha un tag). `generated_at` = data locale, `jiff` (regola 12). `model` = `qwen3:1.7b`. `mode` = `code`.

## Cosa il v2 non ha: la scheda locale

Il v2 rifiuta campi in più, e non ha né le domande frequenti né il motore né il digest. **Non si fa un secondo schema delle spiegazioni**: la voce resta v2 pura. Accanto va una scheda `<commit>.local.json` (formato `ee-local-1`, solo per questo computer, mai firmata, mai in un indice) con ciò che serve a «Release nuova, spiegazione rifatta» e alla fiducia (decisione 5 del ticket):

- `engine` (id e versione data dal chiamante), `model_digest`, `embedder_digest`, `prompt_version`, `mode` (`local` o, un giorno, `user-key`: **ora solo `local`**), `ollama_base`, `seconds` per domanda, le candidate **scartate con il motivo** (sono la misura della qualità);
- `faq`: le 3 domande frequenti del base, ciascuna `{question: {it,en}, answer: {it,en}, cites}` con **gli stessi tipi e controlli di un'affermazione v2** (stessa regola, stessa verifica sul sorgente).

**Da decidere dalla regia** (non blocca): il v2 non ha un posto per le domande frequenti del DESIGN («il livello base aggiunge 3 domande frequenti»). Proposta: un campo opzionale `faq` della voce nel formato 3, e fino ad allora la scheda locale. Il lavoro del catalogo (`origin/f/ee-spiegazioni-120`) non le genera.

## Dove si salva

`<dati>/explain-engine/explanations/<id>/<commit>.json` (voce) e `….local.json` (scheda), scritti con file temporaneo e rinomina, in questo ordine (voce prima: una scheda senza voce non conta). `<dati>` lo sceglie Explain; `<dati>/explain-engine/` è anche la radice di `home/` del motore (spec del motore, rischio 12). `forget(dati)` cancella `home/` e le spiegazioni: è il «Cancella i dati» del piano (C8) senza interfaccia. I testi della regola di Pampa (modalità locale, `{name} spiega solo codice pubblico`, `{name} non è un prodotto ArtCraft`) sono dell'interfaccia: qui sono costanti in inglese con `{name}`, nel catalogo `i18n` ci andranno con le schermate (regola 16: inglese come chiave; nessuna schermata in questo lavoro).

## Sicurezza e limiti

- **Solo loopback.** Un URL di Ollama o del motore che non passa `is_loopback` è un errore prima di ogni richiesta. Gli agenti `ureq` sono costruiti con `proxy(None)`: la chiave non passa da un proxy di sistema. Nessun reindirizzamento (`max_redirects(0)`).
- **La chiave** sta in un tipo il cui `Debug` non la stampa; nessun messaggio d'errore la contiene (un test lo cerca nel testo di ogni errore e nei log del modulo). `Drop` del motore: chiude lo standard input, aspetta 3 s, poi `kill`. Su Windows e Unix.
- **Il sorgente è dato.** Prima di ogni domanda il modulo percorre la cartella con `symlink_metadata`: un link, un file speciale o più di 100.000 voci = errore (la guardia lo ripete). I file si leggono solo dopo `symlink_metadata` regolare, con tetto di 1 MiB, dentro la cartella (percorso relativo normalizzato, mai `..`).
- **Le risposte del modello sono dato.** Non si eseguono, non si seguono link; l'uscita è solo testo (regole del v2), mai HTML.
- **Tempi.** Le domande durano da 77 a 93 s su hexyl con 2 CPU (spec del motore, prove 4 e 5): 9 domande e l'indicizzazione sono circa 16 minuti per 22 file. Il modulo non mette un tetto di orologio a una domanda più corto di 15 minuti, e riceve un `AtomicBool` per annullare; il motore non si dà per morto per una risposta lenta (piano C4).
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
