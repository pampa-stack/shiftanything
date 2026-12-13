# Controlli delle PR su VPS

Le GitHub Actions sono spente su questa repo, quindi le PR non mostrano nessun controllo. Un timer systemd su VPS2 li fa girare al loro posto e scrive l'esito sulla PR come commit status `vps/*`, con un link al log. Specifica e critica: [specs/controlli-pr-su-vps](../specs/controlli-pr-su-vps/spec.md). Ticket: #33 (test Python dell'agente) e #20 (codice Windows dell'aggiornamento).

## Cosa si vede su una PR

Undici voci sotto «Checks» del commit: `vps/test-python`, `vps/verifica-mcp`, `vps/rust-fmt`, `vps/rust-clippy`, `vps/rust-test`, `vps/wasm`, `vps/windows`, `vps/windows-clippy`, `vps/catture`, `vps/edizione` e il riassunto `vps/controlli`; più `vps/catture-storia`, che non entra nel riassunto (vedi sotto). Ognuna ha il link «Details» al log completo (un gist segreto: chi ha il link lo legge, quindi niente segreti nei test).

- **verde** con la scritta «già rotto sul ramo base: N» (non vale per `vps/edizione` e per i test del ponte MCP: lì un rosso è sempre rosso): il passo fallisce, ma con gli stessi errori che ci sono anche nel punto da cui la PR è partita. Non è colpa della PR.
- **rosso**: errori nuovi (la descrizione ne cita uno), o un passo che fallisce senza dire cosa.
- **error**: il passo non è stato eseguito (tempo scaduto, memoria, disco, preparazione fallita). Il giro dopo ci riprova, al massimo 3 volte per commit.
- **giallo (pending)** senza muoversi per più di un'ora: il giro è morto; il successivo lo rifà.

## Cosa controlla e cosa no

| Voce | Cosa fa | Limite |
|---|---|---|
| `test-python` | `unittest discover` su `tools/tests` con il limite di scritture di `tools/controlla_io_test.py` | con 0 test eseguiti è rosso; i test `.mjs` non girano (`unittest` non li trova; Node c'è per un test Python che controlla `catalog.js`). Nell'immagine restano saltati solo 13 test, ognuno col suo motivo: 8 che chiedono Chromium (`SHIFT_CHROME`), 4 che chiedono `mcp` (girano in `verifica-mcp`), 1 che chiede la cartella di design `doop-design`. Se manca `jsonschema`, `cryptography` o `node` il test `test_ambiente_prove` è rosso: uno skip nasconderebbe un'immagine rotta |
| `verifica-mcp` | `tools/verify_mcp.py` con le ruote fissate nel file, poi `tools/tests/test_verify_mcp_ponte.py` nello stesso venv (#99) | rosso se un test fallisce, **salta** o è segnato «atteso come rotto» (nel venv `mcp` c'è, quindi non deve saltare); se la PR non ha quel file, non succede niente |
| `rust-fmt`, `rust-clippy`, `rust-test` | `fmt --check`, clippy `-D warnings`, test con `--no-fail-fast`, su tutto il workspace (Linux) | |
| `wasm` | `cargo xtask wasm` e clippy per `wasm32` come il job `web` | non fa `packaging/web/package.sh` (serve `trunk`) |
| `windows` | clippy e `cargo test --no-run` del crate Tauri con `windows-lifecycle` per `x86_64-pc-windows-gnu` (ticket #20) | compila e collega, **non esegue** i test Windows; `gnu`, non `msvc` |
| `windows-clippy` | clippy di tutto il workspace per Windows (`gnu`) | |
| `catture` | `tools/controllo_catture.py albero` sull'albero della PR, con lo **script e l'elenco delle eccezioni del ramo principale** (sovrascritti dopo l'estrazione: una PR non li cambia per passare); regole e provenienza in [catture-immagini.md](catture-immagini.md) | rosso se c'è un'immagine a misura di schermo senza provenienza, con segni di macOS, con un nome da Mac, o illeggibile; non si confronta col ramo base; la descrizione nomina la prima |
| `edizione` | sul **risultato dell'unione** della testa con la punta del ramo base (#96): `catalogo_remoto.py check`, `test_catalogo_remoto.py` e `cargo test -p artcraft-launcher-core shift_catalog`: dati e schede validi, edizione ben fatta; **non** chiedono l'edizione aggiornata (si rigenera solo al rilascio, #344) | basta uno dei tre rosso; un filtro di cargo senza nessun test è rosso; ogni comando gira solo se il suo file c'è nell'albero unito; con conflitti l'esito è rosso e nomina i file; non si confronta col ramo base |

Il controllo delle scritture di `vps/test-python` usa lo script del ramo principale. Confronta i contatori di `/proc/self/io` con 176 MiB per `write_bytes` e 192 MiB per `wchar`, includendo i processi figli attesi. `wchar` include anche le scritture su `tmpfs` e sulle pipe. Se un limite è superato, il passo è rosso anche quando tutti i test passano. Per eseguirlo da Linux nella radice del progetto, usare `nice -n 15 ionice -c3 python3 -I -B tools/controlla_io_test.py`.

### `vps/catture-storia`

Un programma a parte (`tools/controlli_catture_pr.py`, lanciato da `deploy/controlli-pr.sh` dopo il giro principale, stessa copia dedicata e stesso blocco): guarda gli **oggetti che la PR porta rispetto al suo ramo base**, cioè anche un'immagine aggiunta e tolta in un commit successivo, che nell'albero non si vede. Usa lo script e l'elenco del ramo principale, gira sull'host con un ambiente ridotto, `RLIMIT_AS` 2 GiB e `RLIMIT_CPU` 300 s (un limite che il sistema non accetta, come `RLIMIT_AS` su macOS, si salta). Scrive lo status `vps/catture-storia` e non entra nel riassunto `vps/controlli`.

### L'edizione e il ramo base che si muove

La descrizione di `vps/edizione` comincia con `unione con <12 caratteri>:`, la punta del ramo base usata. Se dopo l'esito il ramo base si muove (come il 29 novembre: la #88 è entrata prima della #80, e la #80 era verde contro un ramo base senza la #88), al giro dopo si rifà **solo** `edizione` per ogni PR già finita (dopo le PR nuove, nei limiti di `CONTROLLI_MAX_PR`), si riscrive il suo status con la punta nuova e si ricalcola `vps/controlli` con gli esiti già scritti degli altri passi (il link del riassunto resta quello del giro intero, quello dell'edizione è un log a parte). Non si scrive mai `pending` sul riassunto. Se l'edizione finisce in `error` (tempo, disco, un guasto del ricontrollo) il riassunto diventa rosso («non eseguiti: edizione»: un verde non verificato sulla punta nuova non c'è) e si ritenta da sola al massimo 3 volte per la stessa punta, senza rifare la PR intera. Se il guasto avviene dopo i passi sulla testa di un giro intero, i loro esiti si pubblicano lo stesso e l'edizione è `error`. Serve git 2.38 o più (`git merge-tree --write-tree`): sotto, il giro esce con codice 7.

Non c'è: macOS, FreeBSD, Nix, SonarCloud, la prova PowerShell del file firmato, il controllo dei `.rs` non raggiunti da un `mod`.

## Chi viene controllato

Solo PR con ramo **dello stesso repo** (mai fork) e autore in `CONTROLLI_AUTORI` (predefinito `pampa-stack dependabot[bot]`). Il codice della PR gira solo in contenitori Docker: senza rete, senza segreti, senza capacità, filesystem in sola lettura tranne la sua cartella, `target` e la cache di cargo. Lo script e i comandi sono sempre quelli del ramo principale della copia dedicata.

## Cosa serve sulla macchina (VPS2)

1. Docker, con l'utente del timer (`ubuntu`) nel gruppo `docker`. L'immagine `shiftanything-controlli-pr` (4,0 GB, su `/`) si costruisce da sola alla prima volta e si ricostruisce ogni 7 giorni o quando cambia `deploy/controlli-pr/Dockerfile`: il Rust stabile resta aggiornato.
2. `gh` con il login dell'utente del timer. Bastano gli scope `repo` (status) e `gist` (log). Il login attuale ha anche `workflow`: un token ridotto è meglio.
3. Copia dedicata del repo, mai quella dei worktree di Orca: `gh repo clone pampa-stack/shiftanything /mnt/dati/lavori/shiftanything-controlli`.
4. Spazio: 10 GB liberi su `/mnt/dati` e 6 GB su `/` (dove Docker tiene l'immagine). Sotto soglia il giro esce con codice 6 e non tocca le PR.

## Installare (dopo l'unione della PR)

```bash
sudo cp /mnt/dati/lavori/shiftanything-controlli/deploy/shiftanything-controlli-pr.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now shiftanything-controlli-pr.timer
```

Il timer parte 5 minuti dopo l'avvio e poi 10 minuti dopo la fine di ogni giro. Per fermarlo: `sudo systemctl disable --now shiftanything-controlli-pr.timer`. Gli status già scritti restano.

## Provare a mano

```bash
# una sola PR, senza scrivere niente su GitHub
/mnt/dati/lavori/shiftanything-controlli/deploy/controlli-pr.sh --solo 80 --forza --dry-run
# davvero (scrive gli status e il gist)
/mnt/dati/lavori/shiftanything-controlli/deploy/controlli-pr.sh --solo 80 --forza
journalctl -u shiftanything-controlli-pr.service -n 80 --no-pager   # il giro del timer
```

Se un giro del timer è in corso, la prova a mano esce con codice 3. Codici di uscita: 2 copia mancante, 3 un altro giro in corso, 4 file assenti nel ramo, 5 copia modificata a mano, 6 poco spazio, 7 `gh`, `git` o `docker` non utilizzabili, 8 immagine non costruita.

## Dove sta lo stato

`/mnt/dati/lavori/controlli-pr-stato`: `target/head` e `target/base` (tetto 15 GB ciascuno), `cargo` (cache, tetto 6 GB), `log` (gli ultimi 30 log), `base` (risultati del ramo base, per commit e immagine), `lavoro` (sorgenti della PR in corso, cancellati a fine PR), `giro.lock`. Si può cancellare tutto: il giro dopo riparte a freddo.

## Come sapere se funziona

```bash
gh api repos/pampa-stack/shiftanything/commits/<SHA>/statuses --jq '.[] | "\(.context) \(.state) \(.description)"'
```

## Tempi e spazio misurati

Misurati il 29 novembre 2026 su VPS2 (8 CPU, 22 GB di memoria condivisi con altri servizi, carico fra 8 e 18), sulla PR 80 (34 file cambiati):

| Passo | Primo giro (compilazione quasi a freddo) | Secondo giro (a caldo) |
|---|---|---|
| `test-python` | 4 s | 6 s |
| `verifica-mcp` | 28 s | 30 s |
| `rust-fmt` | 2 s | 2 s |
| `rust-clippy` | 11 min 15 s | 1 min 34 s |
| `rust-test` | 14 min 10 s | 7 min 12 s (8 min 45 s nel terzo giro, con `LANG`) |
| `wasm` | 4 min 19 s | 1 min 32 s |
| `windows` | 11 min 55 s | 4 min 29 s |
| `windows-clippy` | 2 min 24 s | 1 min 46 s |
| Giro intero della PR (con i passi rifatti sul ramo base) | 74 min | 34 min |

Il «freddo» non è del tutto freddo: `target` conteneva già parte delle dipendenze delle mie prove. Una PR che cambia solo un file di un crate si ricompila in meno del secondo giro. Spazio dopo il primo giro: `target/head` 6,6 GB, `target/base` 4,4 GB, cache di cargo 0,3 GB (1,4 GB prima di cancellare i sorgenti estratti), immagine Docker 3,6 GB su `/`. La misura di `target` con `du` richiede fino a un minuto alla fine di ogni PR. Ricostruire l'immagine da zero (ogni 7 giorni) richiede 3-4 minuti con i pacchetti raggiungibili; il 29 novembre `archive.ubuntu.com` non rispondeva da VPS2 e la ricostruzione è passata da `CONTROLLI_APT_MIRROR=http://nova.clouds.archive.ubuntu.com/ubuntu`.

Tetti: 45 minuti per passo, 2 ore per PR, 3 ore per giro (`CONTROLLI_TEMPO_PASSO`, `CONTROLLI_TEMPO_PR`, `CONTROLLI_TEMPO_GIRO`); 4 CPU e 8 GB di memoria per contenitore. Un primo giro davvero a freddo può superare i 45 minuti su un passo: il passo va in `error`, ma `target` tiene il lavoro fatto e il tentativo dopo (fino a 3) continua da lì; per il primo giro dopo l'installazione conviene lanciare a mano con `CONTROLLI_TEMPO_PASSO=5400`.

## Cosa ha trovato nella prova dal vivo

- `vps/verifica-mcp` era instabile sotto carico (#94): in 5 prove nel contenitore passava 1 volta, e con 4 copie in parallelo 8 volte su 20 (le quattro copie passavano o fallivano insieme). Causa: il server MCP fa `fsync` di `request.json`, e sul disco dati di VPS2, saturo per le altre build, un `fsync` di 100 byte ha dato mediana 44 ms e massimo 15,6 s (su `/tmp` del contenitore, 0 ms). `tools/verify_mcp.py` scriveva lo stato del launcher una volta sola e il server lo chiama «vecchio» dopo 10 s: dopo una chiamata ferma 18,8 s, la successiva riceveva `launcher_unavailable_or_stale` al posto della risposta attesa. Il controllo ora ripubblica lo stato prima di ogni chiamata e rifà (al massimo 3 volte) solo la chiamata rifiutata come «vecchia»; asserzioni, soglia del server e tempi non cambiano. Prova: `tools/tests/test_verify_mcp_ponte.py` (richiede `mcp`; da lanciare con `uv run --with mcp==1.30.0 python -m unittest discover -s tools/tests -p test_verify_mcp_ponte.py`, nel passo `test-python` risulta saltato, perché lì `mcp` non c'è; ora gira nel venv di `vps/verifica-mcp`, dove un test saltato è un rosso: #99).
- `vps/windows-clippy`: senza la feature `windows-lifecycle`, clippy per Windows dà `launcher_update.rs:38: variants Checking, Available, Downloading, Restarting are never constructed`. C'è già sul ramo base. È il problema che il ticket #20 descrive: la CI Windows senza feature non vede il codice dell'aggiornamento e lo segna come codice morto.
- `vps/rust-test`: nel secondo giro 1 test falliva (anche sul ramo base), `process::tests::running_paths_are_matched_literally`, per un percorso con caratteri cinesi senza `LANG`. Con `LANG=C.UTF-8` nei contenitori, come sulla CI, passa: terzo giro 8 min 45 s, tutti i test verdi.
- `vps/windows` passa: il crate Tauri con `windows-lifecycle` compila, passa da clippy e si collega (eseguibili `.exe` prodotti con mingw, non eseguiti).

## Limiti da conoscere

- `vps/edizione` e i test del ponte MCP non si confrontano col ramo base: se il ramo base è rosso per l'edizione, ogni PR aperta diventa rossa finché non entra la correzione (una PR che la porta diventa verde).
- Due PR con la stessa testa e basi diverse si pestano lo status `vps/edizione` (è uno per commit): la punta scritta cambia a ogni giro e l'edizione si rifà a ogni giro.
- Se una PR cancella `test_verify_mcp_ponte.py` il passo non lo nota (senza file non succede niente); si vede nel diff e la regola 31 di `AGENTS.md` lo vieta.
- Dal 30 nov 2026 (#144) l'immagine ha `cryptography` (venv `/opt/test-venv`, versione fissa, la stessa di `tools/tests/requirements.txt`) e Node 24 LTS (tarball ufficiale con SHA-256 nel Dockerfile): i 33 test di firma (`SigningTests` e altri) girano davvero, e sono saltati solo i 13 del passo `test-python`. Prima erano 46, e il passo era verde senza averli fatti girare. Per aggiornare una versione si cambiano insieme le righe `ARG` del Dockerfile e `requirements.txt`.
- I test si isolano da soli dalla configurazione di git di chi li lancia (`tools/tests/isola_git.py`) e dalle soglie di disco dell'ambiente (`/tmp` dell'immagine è un tmpfs da 3 GB): lo stesso giro dà lo stesso esito sul Pro, su VPS1, su VPS2 e nell'immagine. Per un Mac o una macchina senza i pacchetti: `python3 -m venv .venv-test && .venv-test/bin/pip install -r tools/tests/requirements.txt` e si lancia `.venv-test/bin/python` (pip nel Python di sistema è rifiutato dalla PEP 668); senza, i test che li chiedono saltano col motivo scritto. Dopo l'unione di #144 l'immagine si ricostruisce da sola al primo giro (`--no-cache`: 5-10 minuti di rete, anche per Rust): se la build fallisce perché Node o PyPI non rispondono, `ensure_image` tiene l'immagine vecchia, che non ha Node né `cryptography`, e ogni PR è rossa su `test_ambiente_prove` finché una ricostruzione non riesce. È voluto: è l'allarme che dice «immagine vecchia», e non uno skip che nasconde 33 test.
- Ogni ricontrollo dell'edizione compila `core`: con il ramo base che si muove spesso e molte PR aperte costa una compilazione per PR a ogni mossa.
- Il confronto col ramo base usa righe-chiave dell'output (nome del test, messaggio di clippy senza riga). Un test già rotto sul base che ora fallisce per un motivo nuovo non si vede.
- Gli status `vps/*` li può scrivere chiunque abbia lo stesso token: non sono un controllo obbligatorio affidabile (e il ramo base non ne richiede).
- Il confine di fiducia è l'elenco degli autori: `pampa-stack` è anche l'identità degli agenti.
- La cache di cargo (`registry` e `git`) è condivisa fra le PR; dopo ogni giro dei passi si cancellano i sorgenti già estratti delle dipendenze, così uno sporcato da una PR non passa alla prossima. `CARGO_HOME` (con `bin` e `config.toml`) sta in memoria e muore col contenitore.
- Il test Windows non viene eseguito: compila, passa da clippy e collega, e basta.
