# Piano: il modulo Explain che usa il motore (#120, compito 4)

Fase 3/9, 29 novembre 2026. Spec: [spec.md](spec.md). Base `f/pro-371-next-verification`. Stima in dimensione relativa (S/M/L), non in giorni.

## Pezzo → repo che lo fa già

La tabella è nella [spec](spec.md#pezzo--repo-che-lo-fa-già). Riuso: `is_loopback` e il modo di costruire gli agenti `ureq` di `crates/native/src/http.rs`; `getrandom`, `sha2`, `tempfile`, `jiff`, `serde` già dipendenze; il formato e le regole v2 da `origin/f/ee-spiegazioni-120` (portate in Rust, il Python resta il riferimento). **Nuovo:** il lettore Rust del v2, il client del motore (POST e flusso), l'avvio con stdin in pipe, il collegamento fra risposta e citazione. **Una dipendenza nuova:** `sha1`.

## Dove sta il codice

```
crates/core/src/explain/        puro e wasm-safe (nessun I/O; il sorgente si legge da un trait)
  mod.rs        NAME, ENGINE_ID, PROMPT_VERSION, costanti dei modelli e dei digest
  voce.rs       tipi del v2 (serde, chiavi esatte) + regole di forma + sigillo `checked`
  domande.rs    le 9 domande, i prompt, la lingua
  risposta.rs   parse dei blocchi IT/EN/FILE/LINE e di NONE
  citazioni.rs  trait `Sorgente`; dal blocco alla citazione (riga, quote, blob), regole di testo e di nomi
  assembla.rs   candidate → voce (o il motivo per cui non si può) + scheda locale
  ollama.rs     parse di /api/tags e /api/show, giudizio sul modello (Ok/Missing/WrongDigest/Remote)
crates/native/src/explain/      desktop
  ollama.rs     detect (loopback, GET /api/tags, POST /api/show)
  motore.rs     EngineLaunch, avvio (env da zero, chiave su stdin, riga di pronto), client, Drop
  sorgente.rs   cartella del sorgente: controllo link e tetti, lettura sicura (impl di `Sorgente`)
  corsa.rs      la corsa: indicizza, 9 domande, tentativi, annullamento, avanzamento
  salva.rs      <dati>/explain-engine/explanations/<id>/<commit>.json + .local.json, `forget`
crates/native/examples/explain_fake_engine.rs     il motore finto (processo vero, solo std)
crates/native/examples/explain_try.rs             la prova di qualità: si attacca a un motore già acceso
crates/native/tests/it/…        contratto (Ollama finto in-process, motore finto come processo)
crates/core/tests/fixtures/ee-v2/…                voci vere del lavoro Explain (provenienza scritta)
specs/explaincraft-modulo-ee/prova/               script e risultati della prova di qualità
```

`core` non dipende da nessun crate del workspace e compila per wasm (`cargo xtask wasm`): non c'è nulla di I/O. `native` usa `core`. `ui-egui` non è toccato.

## Pezzi

**1. Tipi e regole del v2 (core, M).** `Voce`, `Sezioni`, `Livelli`, `Affermazione`, `Testo {it,en}`, `Citazione {path, lines, quote, blob}` con `deny_unknown_fields` (le chiavi in più sono un errore, come il Python). `valida(&Voce) -> Vec<String>`: tutte le regole che non toccano un clone (id, repo, release, tag, commit, data, modello, tetto di 32 KiB, sezioni, livelli, conteggi 1–8, design vuota con `design_none`, testo, citazioni 1–4, forma di `lines`, di `quote`, di `path`). `sigilla(&mut Voce)` e `sigillo_ok`. Test: le voci vere del lavoro Explain (due committate; il corpus intero a mano) si leggono, passano e **riproducono lo stesso `content_sha256`**.

**2. Domande e prompt (core, S).** Le 9 domande con testo inglese e il blocco di formato; `PROMPT_VERSION`. Il contenuto si fissa con la prova di qualità (pezzo 9) *prima* di congelarlo.

**3. Dal testo alla citazione (core, M).** `parse_risposta`, `Sorgente` (trait: `leggi(&str) -> Result<Vec<u8>,_>`, `readme()`), `ancora_la_riga`, regole di testo e di nomi in apici, niente copiato. Tutta pura, testata con un sorgente in memoria.

**4. Assemblaggio (core, S).** Candidate per domanda → voce completa o `Incompleta { domanda, motivi }`; `design_none`; scheda locale con le candidate scartate. Nessun file salvato se incompleta.

**5. Ollama (core S + native S).** Il giudizio sul modello è puro (testato con JSON fissi); il client `GET`/`POST` va a `127.0.0.1` con `proxy(None)`.

**6. Motore (native, M).** `EngineLaunch`; `Engine::start` → `Command` con `env_clear`, `stdin`/`stdout`/`stderr` in pipe, chiave su stdin, lettura della riga di pronto su un thread con tetto di righe, byte e tempo; `Engine` ha `prepare`, `ask`, `health`, `stop`; `Drop` ferma il processo. Un thread legge e butta lo standard error in un buffer circolare (ultime 20 righe, senza la chiave) perché non si riempia la pipe. `ureq` senza proxy, senza reindirizzamenti, con `http_status_as_error(false)`.

**7. Sorgente e salvataggio (native, S).** `symlink_metadata` a ogni voce; tetto 100.000 voci; lettura sotto 1 MiB; `blob` = sha1 git (`"blob <n>\0" + dati`). Salvataggio atomico (`tempfile::persist`), voce prima della scheda.

**8. La corsa (native, M).** `explain_repo(&Config, &Sorgente, progress, cancel) -> Result<Salvata, Errore>`: rileva Ollama; avvia il motore; controlla il sorgente; `prepare`; per ognuna delle 9 domande, fino a 2 tentativi, un `ask`, parse, citazioni; assembla; salva; ferma il motore. Errori tipizzati con la causa vera (Ollama spento, modello mancante, motore morto con l'ultimo stderr, indicizzazione fallita, nessuna affermazione verificabile). `Errore` non contiene la chiave. Il motore si ferma se resta senza lavoro per 10 minuti (`Engine::idle_for`, `stop_if_idle`): l'interfaccia lo chiamerà.

**9. Prova di qualità (fuori dal repo, poi i risultati dentro).** Nel worktree, `lavoro-prova/p/` (non committata): motore al commit `327da973` dietro la guardia, Ollama v0.40.19, `qwen3:1.7b` e `nomic-embed-text`, hexyl al commit di prova. Primo giro: esperimenti a mano con un piccolo script Python per trovare un formato di risposta che il modello segua (spec, «Formato di risposta»); poi **`explain_try`** (l'esempio Rust) esegue il **modulo vero** contro quel motore: tasso di candidate valide e scartate, motivo di ogni scarto, tempo per domanda; controllo a mano di ogni affermazione tenuta contro il sorgente (vera / parziale / falsa). Si ripete fino a che il formato regge o si conclude che non regge (esito onesto in `risultati/`). Il prototipo non entra nel repo.

**10. Documenti e consegna.** `docs/` (una pagina breve del modulo e del contratto con il motore, in `docs/explain-module.md`), `ATTRIBUTION.md` e `NOTICE` se la fixture lo richiede, `Cargo.lock`. PR con base `f/pro-371-next-verification` e «Refs #120».

## Cosa si prova come

| Rischio | Prova |
|---|---|
| La chiave finisce in argv, in un file o in un log | motore finto che legge `/proc`-free: stampa i propri argomenti e le proprie variabili d'ambiente (nomi) su `GET /health`; il test controlla che la chiave non ci sia; un test cerca la chiave nel `Debug` e in ogni messaggio d'errore |
| L'ambiente dell'utente entra nel motore | test: variabili `HTTPS_PROXY`, `OPENAI_API_KEY`, `OLLAMA_HOST` messe nel processo di test, il motore finto riporta i nomi che vede: solo l'elenco previsto |
| Si parla con un host che non è loopback | test: indirizzo `http://192.0.2.1:1` e `https://…` rifiutati prima di aprire un socket |
| Il modello inventa una citazione | test su sorgente in memoria: riga che non c'è, file che non c'è, file fuori sorgente, nome in apici assente, `<` nel testo → scartate; una voce con una sola affermazione scartata resta valida se ne restano altre |
| Il formato v2 diverge dal lavoro Explain | fixture vere: stesso sigillo; nessun campo in più |
| Salva una voce incompleta | test: una domanda a zero affermazioni → nessun file |
| Il motore resta acceso | test: `Drop` e `stop`; un processo figlio che ignora la chiusura dello stdin viene ucciso entro il tempo |

## Rischi del piano

1. **La qualità può non reggere il formato rigido.** Un modello da 1,4 GB potrebbe non copiare righe alla lettera. Se la prova di qualità lo dice, l'esito è «il modulo non produce voci v2 con questo modello» e si riporta alla regia con i numeri; non si abbassano le regole del v2 per far passare le voci.
2. **Tempi.** 9 domande, circa 16 minuti per 22 file con 2 CPU (spec del motore). Il modulo dà avanzamento e si annulla; la stima da dire all'utente è dell'interfaccia.
3. **Il contratto con il motore è mio finché il pacchetto non esiste.** Il programma d'avvio vero (piano A) può differire: il contratto è scritto in `docs/explain-module.md` e nella spec; l'esempio-adattatore del prototipo lo dimostra una volta.
4. **Un solo test su Windows e macOS mancherà.** I percorsi di Windows (`APPDATA`, `SYSTEMROOT`) sono codice scritto e non provato: lo dico nella PR.
5. **I digest dei modelli sono costanti**: un `ollama pull` più recente può cambiare `qwen3:1.7b`.
6. **Scarico e estrazione del sorgente restano da fare** (rischio 10): senza, il modulo non è raggiungibile da un utente.
