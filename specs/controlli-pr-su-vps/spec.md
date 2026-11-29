# Controlli delle PR su VPS al posto delle Actions

Ticket: pampa-stack/shiftanything#33 (test Python dell'agente) e #20 (codice Windows dell'aggiornamento). Le GitHub Actions sono spente su questa repo per scelta (minuti a pagamento): le PR mostrano «no checks» e nessun controllo gira. Come per la sentinella (#16), il giro sta in un timer systemd su VPS (`deploy/`), deciso dalla regia. Critica del piano e cosa è cambiato dopo: `critica.md`.

## Pezzi che esistono già

Letti il 29 novembre 2026 (stelle e ultimo commit dalla API di GitHub).

| Pezzo | Repo che lo fa già | Stelle | Ultimo commit | Licenza | Scelta |
|---|---|---|---|---|---|
| Far girare i workflow del repo in locale | [nektos/act](https://github.com/nektos/act) | 72.821 | 27 nov 2026 | MIT | Non adottato. `ci.yml` richiama `storytold/craft-common-actions/.github/workflows/gate.yml@main` (più di 30 input, azioni di setup e cache di GitHub); act non fa girare il job Windows e non scrive status. Servirebbe comunque uno script per scegliere le PR, scrivere gli esiti e distinguere i fallimenti del ramo base. |
| Runner self-hosted di GitHub | [actions/runner](https://github.com/actions/runner) | 6.430 | 27 nov 2026 | MIT | Non adottato. Oggi i runner self-hosted non costano (GitHub ha annunciato 0,002 $/minuto e poi rimandato, [changelog 16 dic 2025](https://github.blog/changelog/2025-12-16-coming-soon-simpler-pricing-and-a-better-experience-for-github-actions/); da riverificare sulla pagina dei prezzi prima di fidarsi), ma servono le Actions accese, `runs-on` cambiato in `.github/workflows/` (regola 17 di AGENTS.md: PR a parte), una macchina Windows per la gamba Windows, e sulla repo pubblica il codice di una PR gira sul runner senza isolamento. Sulla stessa VPS girano già runner di altre repo (altro account): nessuno di questa. |
| Isolare con systemd (`PrivateNetwork`, `DynamicUser`, `ProtectSystem`) | systemd (già sulla macchina) | n/d | n/d | LGPL-2.1+ (non letto il sorgente) | Valutato, non adottato: richiede toolchain Rust, mingw e bersaglio Windows installati sulla macchina e meno separazione dal resto. Pro: niente immagine da 3,6 GB su `/`. |
| Chiamate GitHub (PR, status, gist) | [cli/cli](https://github.com/cli/cli) (`gh`) | 47.315 | 27 nov 2026 | MIT | Adottato, come la sentinella. |
| Isolare il codice della PR | Docker Engine 29.8.1 (già sulla macchina) e immagine ufficiale `ubuntu:24.04` | n/d | n/d | Apache-2.0 (Engine) | Adottato: rete spenta, nessun segreto, nessun file della macchina. |
| Toolchain Rust nell'immagine | [rust-lang/rustup](https://github.com/rust-lang/rustup) | 7.147 | 28 nov 2026 | Apache-2.0 / MIT | Adottato. L'immagine `rust` ufficiale ha una repo con 542 stelle: sotto soglia, non usata. |
| Compilare per Windows da Linux | [rust-cross/cargo-xwin](https://github.com/rust-cross/cargo-xwin) | 673 | 26 nov 2026 | non dichiarata | Scartato: sotto le 1.000 stelle. Basta il bersaglio `x86_64-pc-windows-gnu` di rustup con `gcc-mingw-w64-x86-64` (pacchetto Ubuntu). |
| Compilare per Windows da Linux | [cross-rs/cross](https://github.com/cross-rs/cross) | 8.367 | 31 ott 2026 | Apache-2.0 | Non adottato: lancia a sua volta Docker dentro Docker e non serve a un `cargo check`. |
| Cache di compilazione | [mozilla/sccache](https://github.com/mozilla/sccache) | 8.023 | 28 nov 2026 | Apache-2.0 | Non adottato: un `target` con tetto di spazio basta e ha meno parti. |
| Il modello dei controlli | `ci.yml` e `gate.yml` (`storytold/craft-common-actions`, 103 stelle, pubblica) | n/d | n/d | n/d | Non è una dipendenza: si leggono i comandi e si rifanno nello script. |
| Giro con timer e blocco | `deploy/sentinella-giornaliera.sh` e le sue unità (questa repo) | n/d | in `f/pro-371-next-verification` | MIT/Apache-2.0 | Stesso stile: `flock`, copia dedicata del ramo, uscite con codici. |

Nessun sorgente GPL, LGPL o AGPL è stato letto.

## Cosa fa

Un solo giro, lanciato da un timer: 5 minuti dopo l'avvio della macchina e poi 10 minuti dopo la fine di ogni giro. Il giro:

1. Porta la copia dedicata del repo al ramo principale. Lo script, i comandi dei passi e l'immagine vengono da lì, **mai dalla PR**.
2. Elenca le PR aperte e tiene solo quelle con: ramo dello stesso repo (`head.repo.id` uguale a `base.repo.id`, mai fork) e autore (`user.login`) nell'elenco `CONTROLLI_AUTORI` (predefinito: `pampa-stack dependabot[bot]`).
3. Decide per testa, leggendo gli status del commit (nessun database, lo stato è su GitHub). Si salta se `vps/controlli` ha già `success` o `failure`. Si rifà se manca, se è `pending` (giro morto) o se è `error`, fino a 3 tentativi per testa (contati dalla storia degli status); al quarto si scrive `error` «troppi tentativi» e ci si ferma.
4. Per ogni PR da fare (al massimo `CONTROLLI_MAX_PR`, predefinito 4, le più recentemente aggiornate prima):
   - scrive `pending` su ogni contesto;
   - fissa lo SHA letto all'inizio; scarica `refs/pull/<n>/head` e controlla che sia quello (altrimenti la salta: il giro dopo vede la testa nuova);
   - estrae lo SHA con `git read-tree` + `git checkout-index` (ignora `.gitattributes` e filtri della PR; tutti i file hanno la data di adesso, così cargo non riusa artefatti vecchi), poi **sostituisce `.cargo/` con quello del ramo principale** e cancella `rust-toolchain*`: la PR non può cambiare come cargo e rustup girano;
   - toglie i collegamenti simbolici che escono dall'albero o non portano a niente (sull'host e nel contenitore devono dire la stessa cosa), poi controlla `Cargo.lock`, letto come TOML, sul **commit della PR e sul punto di partenza**: sono ammessi solo `registry+https://github.com/rust-lang/crates.io-index` e `git+https://github.com/storytold/` (regola 10 di AGENTS.md). Altro → `failure` su tutti i passi Rust con la riga della sorgente non ammessa;
   - **prepara** in un contenitore con rete, senza segreti e senza eseguire codice della PR: `cargo fetch --locked` nella cache condivisa di cargo e `pip download --only-binary=:all:` delle ruote fissate in `tools/verify_mcp.py` (solo righe `nome==versione` che iniziano con una lettera o una cifra, senza opzioni di pip);
   - **esegue** i passi in contenitori Docker senza rete, senza segreti, senza capacità, con la cache di cargo scrivibile (vedi Sicurezza);
   - per ogni passo fallito rifà lo stesso passo sul punto da cui la PR è partita (il `merge-base` fra testa e ramo base), con un `target` suo; il risultato si salva per SHA e immagine, così lo stesso punto non gira due volte;
   - scrive gli esiti come commit status con un link al log completo (gist segreto).
5. Pulisce: cartelle sorgente, copia della cache e ruote della PR; e se `target` o la cache di cargo superano il tetto, le svuota.

### I passi

| Contesto | Comando (nel contenitore) | Chiude |
|---|---|---|
| `vps/test-python` | `python3 -m unittest discover -s tools/tests -p 'test_*.py'`; con 0 test eseguiti è `failure` | #33 |
| `vps/verifica-mcp` | `python3 tools/verify_mcp.py` in un venv con le ruote preparate | #33 |
| `vps/rust-fmt` | `cargo fmt --all --check` | |
| `vps/rust-clippy` | `cargo clippy --workspace --all-targets --locked --message-format=short -- -D warnings` | |
| `vps/rust-test` | `cargo test --workspace --locked --no-fail-fast --message-format=short` | |
| `vps/wasm` | `cargo xtask wasm`, poi `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-web --target wasm32-unknown-unknown --locked -- -D warnings` (come il job `web` di `ci.yml`) | |
| `vps/windows` | `cargo clippy -p shiftanything-tauri-proof --all-targets --features windows-lifecycle --target x86_64-pc-windows-gnu --locked -- -D warnings`, poi `cargo test --no-run` con le stesse opzioni (compila e collega) | #20 |
| `vps/windows-clippy` | `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu --locked -- -D warnings` (la gamba Windows di `ci.yml`, con `gnu` al posto di `msvc`) | #20 |
| `vps/controlli` | riassunto: `success` solo se ogni passo è `success` | |

Cosa i passi Windows provano e cosa no: compilano, passano da clippy e collegano (con mingw) il codice dietro `cfg(signed_updates)` per Windows, cioè `installed_path()`, `finish()`, il ramo Windows di `install()` e `Staged`. **Non eseguono** i test Windows (servirebbe una macchina Windows) e usano `gnu`, non `msvc`: `cfg(target_env = "msvc")` non passa di qui. Il ticket #20 lo dice.

Non coperto rispetto a `ci.yml`: `packaging/web/package.sh` (serve `trunk`), il controllo dei `.rs` non raggiunti da alcun `mod`, i prova PowerShell del file firmato (`CRAFT_NIGHTLY_SIGNED_FIXTURE`), i test `.mjs` di `tools/tests`, macOS, FreeBSD, Nix, SonarCloud.

### Fallimenti già presenti sul ramo base

Per ogni passo fallito si estraggono righe-chiave dal log, contate: nome dei test falliti (`test x ... FAILED`, `FAIL: test_x (…)`), diagnostiche (`percorso: livello: messaggio intero`, senza riga e colonna), file con differenze di `fmt`, terminazioni anomale (`process didn't exit successfully`). Si confrontano come insiemi con conteggio: una chiave che compare più volte sulla testa che sul base è nuova.

- Nessuna chiave nuova e la testa ha almeno una chiave → `success`, descrizione «già rotto sul ramo base: N».
- Almeno una chiave nuova → `failure`, con il numero e la prima chiave.
- Il passo fallisce senza nessuna chiave (compilazione, uscita anomala) → `failure`, e la descrizione dice se anche il base fallisce.
- Contenitore che non parte, tempo scaduto, memoria esaurita (codice 137), disco sotto soglia → `error`, mai `failure`.

Limiti scritti: un test già rotto sul base che ora fallisce per un motivo nuovo non si vede; l'output stampato dalla PR è testo che la PR sceglie, quindi un esito `success` «già rotto» è un'informazione, non una garanzia.

## Sicurezza

- Solo PR dello stesso repo e autori in elenco. Un fork non viene mai estratto. Nome del ramo, titolo e testo della PR non entrano in nessun comando: si usano `refs/pull/<numero>/head`, SHA da 40 caratteri esadecimali e liste di argomenti, mai `shell=True`.
- Il confine di fiducia è l'elenco degli autori, e `pampa-stack` è l'identità di tutti i nostri agenti. Rischio accettato e scritto: un agente manipolato che apre una PR passa il filtro; il contenitore limita ciò che il suo codice può fare.
- Il codice della PR gira solo nel contenitore: `--network none`, `--read-only` con `/tmp` in memoria a dimensione fissa, `--cap-drop ALL`, `--security-opt no-new-privileges`, utente non root, `--memory` uguale a `--memory-swap`, `--cpus`, `--pids-limit`, `--oom-score-adj`, `--log-driver none` (i log del demone non riempiono `/`). Ambiente passato voce per voce (nessun `GH_TOKEN`, nessun `OP_*`). Nessun socket Docker. Montati solo: sorgente della PR, dipendenze (sola lettura), `target`.
- La preparazione (rete accesa) non esegue codice della PR: legge `Cargo.toml` e `Cargo.lock` con la configurazione di cargo del ramo principale, scarica solo da crates.io e da `github.com/storytold/`, e scarica da PyPI solo ruote già compilate.
- Nel contenitore `CARGO_HOME` sta in memoria (con `bin` e `config.toml`, che muoiono col contenitore); della cache di cargo (1,4 GB, condivisa) si montano scrivibili solo `registry` e `git`. Scrivibili dai passi perché perché le alternative non reggono (provato il 29 nov: `cargo vendor` fallisce per le patch di `egui` non usate; la cache montata in sola lettura fa fallire le dipendenze git; copiarla per ogni PR costa minuti su questo disco; un volume overlay è stato negato dai permessi). Mitigazione: dopo ogni giro di passi (testa e base) lo script cancella `registry/src` e `git/checkouts`, cioè i sorgenti già estratti, che cargo rifà dai file `.crate` e dai depositi git scaricati dalla preparazione: un sorgente di dipendenza sporcato da una PR non arriva alla prossima. Resta scoperta la corruzione dei `.crate` e dei depositi git, che richiede una PR dell'elenco già ostile.
- `target` è separato per la testa e per il base. Un `build.rs` malevolo può ancora sporcare il `target` della testa per le PR dopo: ogni passo fa ripartire cargo con date dei sorgenti nuove e `CARGO_INCREMENTAL=0`, e il `target` della testa si svuota quando il giro di una PR si interrompe per un guasto interno o supera il tetto (un tempo scaduto non lo svuota: la compilazione già fatta serve al tentativo dopo).
- Il token di `gh` resta sull'host. Si usa il login dell'utente che lancia il timer (scope `repo` e `gist` bastano; il login attuale ne ha di più: un token ridotto è consigliato, non imposto qui).
- Il log pubblicato è testo scelto dalla PR e il gist «segreto» si apre con il link, che sta nello status di una repo pubblica: va considerato pubblico. Prima di pubblicarlo si tolgono i codici ANSI e i percorsi della macchina, e si tronca a 120 KB per passo.
- Gli status `vps/*` possono scriverli anche altri con lo stesso token: non sono un controllo obbligatorio affidabile e la repo non li richiede (il ramo base non ha protezione, verificato il 29 nov 2026).

- Il log di un passo tiene l'inizio e la fine (8 MB e 8 MB): le righe che decidono stanno in fondo. Ogni riga si taglia a 2.000 caratteri prima di cercare le chiavi, così una riga ostile non rallenta l'analisi.
- Le cartelle della PR si cancellano senza seguire collegamenti e rimettendo i permessi (`chmod`) che il suo codice ha tolto; se qualcosa resta, il giro lo dice invece di andare avanti.
- Il risultato del ramo base si riusa 7 giorni al massimo e solo per lo stesso comando del passo.
- L'immagine si ricostruisce da zero (`--no-cache`, `--pull`) ogni 7 giorni, così il Rust stabile e i pacchetti si aggiornano davvero.

## Limiti e pulizia

- Un solo giro alla volta (`flock`; secondo giro: codice 3). A inizio giro si eliminano i contenitori rimasti con l'etichetta `controlli-pr`.
- Tempo: ogni passo `CONTROLLI_TEMPO_PASSO` (predefinito 45 min), ogni PR 2 ore, il giro 3 ore (`TimeoutStartSec=4h`). Scaduto: contenitore fermato con `docker kill`, stato `error`.
- Spazio: a inizio giro servono 10 GB liberi su `/mnt/dati` e 6 GB su `/` (dove sta Docker, oggi al 93%), altrimenti codice 6 senza toccare le PR. Durante ogni passo si controlla lo spazio ogni 20 secondi: sotto i 4 GB liberi il contenitore si ferma e il passo è `error`. I tetti di `target` (15 GB per ruolo) e cache di cargo (6 GB) si applicano a fine PR. I numeri veri misurati stanno in `docs/controlli-pr.md`.
- Un `target` condiviso per la testa e uno per il base, con la sorgente sempre montata su `/work`.
- CPU e RAM: 4 CPU e 8 GB per contenitore, `--cpu-shares` basso: gli altri servizi della macchina vincono quando c'è contesa.

## Cosa non fa

- Non tocca `.github/workflows/` (regola 17) e non riaccende le Actions.
- Non approva, non unisce, non commenta, non chiude PR. Scrive solo status e un gist segreto per PR.
- Non installa il timer: lo installa Pampa dopo l'unione.

## Criteri di finito

1. Una PR dello stesso repo con autore in elenco e testa nuova riceve gli status `vps/*` con link al log, prima `pending` poi l'esito.
2. Una PR da fork, o con autore fuori elenco, non viene mai estratta e non riceve status.
3. Stessa testa, secondo giro: nessun controllo rifatto.
4. Un test volutamente rotto nella PR → `vps/test-python` `failure` con il nome del test; lo stesso test rotto sul ramo base → `success` «già rotto sul ramo base»; una seconda copia dello stesso messaggio di clippy → `failure`.
5. Nel contenitore non c'è rete e non c'è `GH_TOKEN`; il filesystem è in sola lettura fuori da `/work`, `/target`, `/tmp`.
6. Due giri insieme: il secondo esce con codice 3. Disco sotto soglia: uscita 6, nessuno status cambiato. Testa cambiata durante il giro: nessuno status sul SHA sbagliato.
7. `Cargo.lock` con una sorgente non ammessa → `failure` senza eseguire niente.
8. Prova dal vivo su una PR aperta: gli status compaiono nella pagina della PR (cattura letta).
9. #33 e #20 aggiornati con la strada scelta e con ciò che resta fuori (test Windows non eseguiti, passi non coperti).
