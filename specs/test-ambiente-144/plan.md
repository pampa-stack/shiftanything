# Piano (#144)

## Pezzo → repo che lo fa già

| Pezzo | Cosa c'è già | URL · stelle · ultimo commit · licenza | Dove |
|---|---|---|---|
| Saltare un test se manca un programma | `unittest.skipIf` (libreria standard di Python, `SigningTests` lo usa già) | docs.python.org/3/library/unittest.html | già in uso |
| Isolare git dalla configurazione dell'utente | `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_NOSYSTEM` (git 2.32+, documentazione ufficiale `git-config`); `test_ee_spiegazioni.py` li usa già in `GIT_ENV` | git-scm.com/docs/git-config | già in uso, si generalizza |
| Node nell'immagine | Tarball ufficiale con SHA-256 da `SHASUMS256.txt` | github.com/nodejs/node · oltre 100.000 stelle · release 10 nov 2026 · MIT | non clonata: si scarica nel build |
| `cryptography` nell'immagine | Pacchetto `cryptography` | github.com/pyca/cryptography · oltre 7.000 stelle · release 30 set 2026 · Apache-2.0 OR BSD-3-Clause | non clonata: `pip` a versione fissa |
| `jsonschema` per i test | `python3-jsonschema` (già nell'immagine) e `pip` altrove | github.com/python-jsonschema/jsonschema · oltre 4.000 stelle · MIT | già nell'immagine |

Niente codice nuovo che rifaccia ciò che una repo fa già. Il nostro codice è colla: un modulo di 20 righe, `skipIf`, righe di Dockerfile.

## Scelte

1. **Isolamento git: un modulo, importato da ogni test che usa git** (`tools/tests/isola_git.py`). All'import imposta per tutto il processo `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_TERMINAL_PROMPT=0`, `XDG_CONFIG_HOME` in una cartella temporanea vuota (git legge anche `~/.config/git/ignore`), e toglie le variabili `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` (che un test lanciato dentro un hook di git eredita). Non si cambia `HOME`: `test_schede_dai_dati` cerca Chromium in `~/.cache/ms-playwright`, e con `GIT_CONFIG_GLOBAL` impostato `~/.gitconfig` non si legge. Motivo della differenza dal mandato: `HOME` temporaneo in tutto il processo cambierebbe l'esito di un altro test, e qui si cerca l'effetto opposto. Alternativa scartata: passare `env=` a ogni `subprocess.run` (oltre 40 punti, e gli script bash lanciati dai test tornerebbero a leggere la configurazione globale).
2. **Disco**: nei test si sostituiscono le soglie (`ee.MIN_FREE_BYTES` a 0 nella `Fixture`; `CONTROLLI_LIBERO_STOP_GB=0` in `run_cycle`), come già si fa per `CONTROLLI_LIBERO_DATI_GB`. Un test nuovo prova che `prepara` rifiuta con poco disco. Il codice di produzione non cambia.
3. **`cryptography`**: `skipIf` col motivo anche su `test_verify_con_firma_rotta_alza_refused`; l'immagine la installa (`pip`, versione fissa) così i 33 saltati girano.
4. **`jsonschema`**: dipendenza dichiarata in `tools/tests/requirements.txt` (non del prodotto: lì `agente_schema.py` la importa solo quando valida) e, dove manca, skip col motivo e il comando `pip install -r tools/tests/requirements.txt`. Motivo di tenere entrambi: un Mac senza il pacchetto vede «saltati: 29» con il comando per rimediare, e l'immagine, dove il pacchetto c'è, non salta niente. Fonte: documentazione di `pip` (requirements files) e di `unittest` (skipping).
5. **`node`**: `skipIf` con motivo in `test_sezioni_tauri` (e dove si lancia `node`); l'immagine installa Node 24 LTS (tarball ufficiale, SHA-256 controllato).
6. **Immagine**: ARG con le versioni (`NODE_VERSION`, `NODE_SHA256`, `CRYPTOGRAPHY_VERSION`) in un ultimo strato, dopo `python3-jsonschema`, (`ensure_image` costruisce con `--no-cache`, quindi un cambio di versione rifà comunque anche Rust: 5-10 minuti). Un test confronta la versione di `cryptography` del Dockerfile con `tools/tests/requirements.txt`.
7. **Prova nell'immagine**: immagine costruita con un nome di prova (`shiftanything-controlli-pr-prova144`), mai col nome del timer. Il giro a mano usa `tools/controlli_pr.py` del mio ramo con `IMAGE` e `LABEL` sostituiti da un piccolo script fuori dal repo, uno stato e una copia propri: `remove_orphans` toglie i contenitori con l'etichetta del timer, e un giro mio con la stessa etichetta ucciderebbe quello in corso.
8. **windows-clippy**: dead_code di `Status::{Checking,Available,Downloading,Restarting}` e `record_check` quando manca `cfg(signed_updates)` (Windows senza `windows-lifecycle`). Correzione in PR a parte, `cfg` sulle varianti e sul metodo (niente `allow`, AGENTS.md punto 13), provata con `cargo clippy` per `x86_64-pc-windows-gnu` nell'immagine.
9. **german**: lanciato su VPS2 (`CARGO_TARGET_DIR` nel worktree, 3 lavori); si classifica dall'asserzione che fallisce.

## Ordine

1. Fase 5a: isolamento git + test (rosso→verde provato col `core.hooksPath` finto).
2. 5b: soglie disco, skip di `cryptography`, `node`, `jsonschema`, `requirements.txt`.
3. 5c: Dockerfile + documentazione + test di coerenza.
4. Prova: giro completo DOPO (fuori, povero, immagine con le modifiche, giro a mano `--solo --dry-run`).
5. PR di #144; poi PR a parte di windows-clippy.

## Rischi

- Il Dockerfile cambia: al primo giro dopo l'unione l'immagine si ricostruisce (stesso meccanismo settimanale; 5-10 minuti di rete). Se Node o PyPI non rispondono (e l'immagine vecchia, senza Node né `cryptography`, resta in uso: ogni PR è rossa su `test_ambiente_prove` finché una build riesce), l'immagine non si costruisce e i controlli si fermano con l'uscita 8, come già accade con `apt`. Mitigazione: tentativi di `curl` e `pip` come nel resto del file.
- `isola_git` agisce per processo: un test che voglia la configurazione dell'utente deve toglierla da sé (nessuno oggi la usa; si verifica con il giro completo).
- Chromium nell'immagine (8 test) non si aggiunge: circa 300 MB e scaricamenti da un'altra rete; ticket a parte.

## Come si prova (criteri → prova)

| Criterio | Prova |
|---|---|
| C1 | giro con `GIT_CONFIG_GLOBAL` che ha `core.hooksPath` verso un `pre-push` vero: PRIMA 6 rossi, DOPO 0 |
| C2 | giro dentro l'immagine con `/tmp` da 3 GB: PRIMA 8 rossi di disco, DOPO 0 |
| C3 | giro «povero» (`jsonschema` e `cryptography` finti assenti): PRIMA 36 rossi, DOPO 0 e saltati col motivo |
| C4 | giro dentro l'immagine nuova: saltati per `cryptography` e `node` = 0 |
| C8 | `controlli_pr.py --solo <n> --dry-run` con il mio ramo, e `docker images` che mostra intatta l'immagine del timer |
