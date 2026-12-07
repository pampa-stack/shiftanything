# Critica del piano (fase 4)

Data: 29 novembre 2026. Piano criticato: `spec.md` e `plan.md` della prima stesura (contenitore Docker, `cargo fetch` e ruote in preparazione, `target` condiviso, confronto per righe-chiave, gist per i log).

## Chi ha criticato

- **Claude, sessione nuova in sola lettura, con occhio di sicurezza** (agente `Plan`, modello della famiglia Claude, eccezione di Pampa del 23 novembre). Ha letto spec, piano, `ci.yml`, `xtask`, il crate Tauri e la sentinella; ha misurato sulla macchina `/` al 92 %, 0 GB di RAM libera, 49 contenitori, accesso al servizio metadata dall'host.
- **Codex (`codex-consultant`)**: non è partito. La guardia BIL-488 blocca `codex exec` fino al 3 dicembre 2026. L'agente ha ripiegato su una lettura propria (modello piccolo, Haiku), non su Codex: va contata come una seconda lettura Claude, **non come critica di un'altra famiglia**. La critica di un'altra famiglia resta da fare dopo il 3 dicembre, prima dell'unione.

## Cosa hanno trovato e cosa ho fatto

| # | Problema | Gravità | Decisione |
|---|---|---|---|
| 1 | La preparazione con rete non diceva dove gira; sull'host darebbe esecuzione di codice (rustup `rust-toolchain.toml`, `rustc-wrapper`, `credential-provider`, `[source]` in `.cargo/config.toml`) | alta | **Accolto.** Si prepara in un contenitore; `.cargo/` della PR sostituito con quello del ramo principale; `rust-toolchain*` cancellato; `RUSTUP_TOOLCHAIN=stable`. |
| 2 | `Cargo.lock` può puntare a qualunque URL (metadata `169.254.169.254`, rete dei contenitori degli altri servizi) | alta | **Accolto.** Solo crates.io e `github.com/storytold/` (regola 10 di AGENTS.md); altro → `failure` senza eseguire. Regole di rete a livello di host (`DOCKER-USER`) **non** fatte: toccano la macchina, le propongo a parte. |
| 3 | Cache di cargo e `target` condivisi: una PR sporca i sorgenti per le PR dopo e per il confronto col base | alta | **Accolto in parte.** `target` separato testa/base; sorgenti estratti della cache cancellati dopo ogni giro. `cargo vendor`, cache in sola lettura e copia per PR provati e scartati (vedi spec, Sicurezza). |
| 4 | Date dei file: `git archive` dà la data del commit, cargo riusa artefatti di un'altra PR e clippy risulta verde senza controllare | alta | **Accolto.** `git checkout-index` (data di adesso), `CARGO_INCREMENTAL=0`. |
| 5 | Confronto col base per righe senza riga/colonna: un secondo avviso identico sparisce; stesso nome di test con causa diversa; uscita anomala che non stampa nulla | alta | **Accolto in parte.** Insiemi con conteggio, messaggio intero, uscita anomala come chiave, passo senza chiavi → sempre `failure`. Il caso «stesso test, causa nuova» resta dichiarato come limite. L'uscita JSON strutturata di clippy è meno leggibile nel log: non adottata. |
| 6 | Testa che cambia durante il giro; status sul SHA sbagliato | alta | **Accolto.** SHA fissato, `refs/pull/<n>/head` verificato prima di estrarre, estrazione per SHA. |
| 7 | `error` trattato come finale: un primo giro a freddo con tempo scaduto blocca la testa per sempre | alta | **Accolto.** `error` e `pending` si rifanno, fino a 3 tentativi contati dalla storia degli status. |
| 8 | Spazio: Docker scrive su `/` (93 %), log del demone senza limite, nessun tetto durante il passo | alta | **Accolto.** Soglie su `/` e su `/mnt/dati`, `--log-driver none`, controllo ogni 20 s durante il passo. Un file ext4 a dimensione fissa per lo stato: non fatto (richiede root e un mount). |
| 9 | `Nice`/`IOSchedulingClass` dell'unità non arrivano al contenitore; 6 GB di swap già usati | media | **Accolto.** `--cpu-shares` basso, `--memory` = `--memory-swap`, `--oom-score-adj`. |
| 10 | Dockerfile senza i pacchetti di Tauri: il workspace non compila su Linux (verificato: `glib-sys`) | alta | **Accolto e provato.** Aggiunti i pacchetti di Tauri 2. |
| 11 | La gamba Windows di `ci.yml` fa clippy e test di tutto il workspace; i 4 avvisi di `crates/native` del ticket #20 mascherano i nuovi | media | **Accolto.** Aggiunto `vps/windows-clippy` (workspace, `gnu`); il confronto col base separa i 4 avvisi vecchi. |
| 12 | Mancano `clippy` per wasm32 e `packaging/web/package.sh` | media | **Accolto in parte.** Clippy wasm32 aggiunto; `package.sh` (serve `trunk`) dichiarato non coperto. |
| 13 | Il test sulla sentinella usa `git`, `flock`, `bash`: potrebbe fallire uguale sul base per sempre | media | Verificato nella prova dal vivo; nell'immagine ci sono `git` e `flock`. |
| 14 | Il timer con solo `OnUnitInactiveSec` non parte mai se il servizio non è mai stato avviato; unità senza `User=` gira come root | media | **Accolto.** `OnBootSec=5min`, `User=ubuntu`. |
| 15 | Contenitori orfani dopo un timeout dell'unità | media | **Accolto.** Etichetta `controlli-pr`, pulizia a inizio giro. |
| 16 | `git archive` rispetta `export-ignore` della PR (toglie i test e `unittest` esce 0) | media | **Accolto.** `checkout-index`; 0 test eseguiti = `failure`. |
| 17 | Gist «segreto» è pubblico per chi ha il link; log scelto dalla PR | media | **Accolto.** ANSI e percorsi tolti, troncato, dichiarato pubblico. |
| 18 | `pampa-stack` è l'identità di tutti gli agenti: il filtro per autore non è una persona | media | Rischio accettato e scritto in spec. |
| 19 | Status `vps/*` falsificabili da chi ha lo stesso token | media | Dichiarato: non è un controllo obbligatorio affidabile; il ramo base non ha protezione (verificato). |
| 20 | Token `gh` troppo largo (scope `workflow`) | media | Consigliato un token ridotto in `docs/controlli-pr.md`; non imposto. |
| 21 | Base = punta del ramo, non il punto da cui parte la PR | media | **Accolto.** Si usa il `merge-base`. |
| 22 | Alternativa: runner self-hosted di GitHub | alta (Codex-Haiku) | Valutata con fonte: oggi gratis, ma richiede Actions accese, `runs-on` cambiato (PR a parte), macchina Windows e lascia il codice delle PR senza isolamento. Non adottato; scritto in spec. |
| 23 | Alternativa: isolamento con systemd invece di Docker | media | Valutata, non adottata: richiede toolchain e mingw sull'host. |
| 24 | `ci.yml` del worktree è quello di craft-launcher, non di shiftanything | alta (Codex-Haiku) | Respinto: è il `ci.yml` della repo shiftanything (Tauri compreso); l'`AGENTS.md` descrive lo standard Craft ereditato. |
| 25 | HMAC sugli status | bassa | Respinto: sproporzionato. |
| 26 | uid alto non uguale a `ubuntu` per il contenitore | media | Respinto per ora: richiede `chown` da root. Il contenitore non ha capacità e non monta nulla dell'host oltre alle sue cartelle. |

## Aperto

- Critica di un'altra famiglia (Codex) da rifare dopo il 3 dicembre 2026, prima dell'unione.
- Regole di rete a livello host e file ext4 a dimensione fissa: richiedono root, da proporre a Pampa dopo l'unione.
