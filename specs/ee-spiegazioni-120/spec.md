# Spiegazioni EE: formato, file firmato, strumento e prime 20 app (#120)

Ticket: pampa-stack/shiftanything#120. Decisioni tecniche della regia, 29 nov 2026 (commento del ticket), e mandato di SHIFTANYTHING - MAIN. Questo lavoro fa **solo dati e strumenti**: nessuna schermata, nessun codice Rust. Le interfacce aspettano `specs/sezioni-nuove/DESIGN.md` (#119).

## Pezzi che esistono già (tabella «pezzo → repo che lo fa già»)

Stelle e date lette il 29 nov 2026 con `gh api`. Nessun sorgente GPL, LGPL o AGPL è stato letto.

| Pezzo | Repo che lo fa già | Stelle | Ultimo commit | Licenza | Scelta |
|---|---|---|---|---|---|
| Firma Ed25519, riga di firma + byte firmati, edizione che solo cresce, chiave incorporata | `tools/catalogo_remoto.py` (questa repo) | n/d | in `main` | MIT/Apache-2.0 | **Riusato in parte**: si importano `private_key`, `check_public_key`, `Refused`, `read_json` e il tetto di firma; `sign` e `verify` del catalogo non si possono riusare (controllano `verified_platforms` e `catalog-edition.json`), quindi lo strumento ha un proprio controllo del documento e scrive la stessa riga di firma. Stesso schema di firma, stessa chiave pubblica. |
| Chiave pubblica in `crates/core/assets/shift-catalog-public-key.pem`, controllo «la privata corrisponde alla pubblica incorporata» | stessa repo | n/d | in `main` | MIT/Apache-2.0 | **Riusata**. Una sola chiave per i due file firmati (decisione della regia: stesso schema e stessi strumenti). |
| Spiegazione di un repo generata da un modello, con pagine per file | [AsyncFuncAI/deepwiki-open](https://github.com/AsyncFuncAI/deepwiki-open) | 18.520 | 26 nov 2026 | MIT | **Non adottata per il catalogo**: è un servizio (server, embedding, RAG) senza versione fissata, senza due livelli, senza controllo che il file citato esista a quel commit. Resta la scelta per un repo qualsiasi sul computer dell'utente (decisione 1 del ticket, lavoro a parte). |
| Impacchettare un repo in un testo per un modello | [yamadashy/repomix](https://github.com/yamadashy/repomix) | 29.503 | 29 nov 2026 | MIT | **Non adottata**: sputa l'intero repo (milioni di token per Godot o Ollama). Qui serve un riassunto guidato (albero, manifest, file chiave) e il modello **legge da solo** i file che gli servono, in sola lettura. |
| Impacchettare un repo in un testo | [coderamp-labs/gitingest](https://github.com/coderamp-labs/gitingest) | 16.201 | 28 nov 2026 | MIT | **Non adottata**, stesso motivo. |
| Clonare a un commit | `git` | n/d | n/d | GPL-2.0 (solo come programma lanciato, il sorgente non si legge) | **Usato**: `git ls-remote`, `git clone --depth 1 --branch <tag>`. |
| Chiamare il modello | `claude` (Haiku 5.5), `codex`, GLM | n/d | n/d | — | **Parametro**: lo strumento lancia un comando con il nome del modello. Per Haiku si usano sotto-agenti in sola lettura dalla chat. |

## Criteri di finito

1. Formato `ee-spiegazioni` v2 (indice firmato + un file per app, approvato dalla regia il 29 nov al posto del file unico) descritto in `docs/spiegazioni-ee.md`, con tetti, e letto da uno schema controllato dallo strumento.
2. Indice firmato `shift-explanations-v2.signed` con **chiave di prova** (mai la produzione): riga di firma base64 + byte firmati, stesso formato di `shift-catalog-v1.signed`, più un file per app con l'sha256 fissato nell'indice; `verify --dir` lo accetta, e lo rifiuta se cambia un byte dell'indice o di un file, o se la firma è di un'altra chiave.
3. `tools/ee_spiegazioni.py`: per una voce del catalogo clona il repo al commit della release **dentro la cartella indicata**, prepara il materiale e il prompt, chiede la spiegazione a un modello scelto con `--modello`, poi controlla che **ogni file citato esista a quel commit** (e che le righe citate esistano). Rifiuta senza scrivere se un solo riferimento è falso.
4. Sentinella: `rifare` confronta la release di ogni spiegazione con quella della scheda; release diversa = spiegazione **da rifare**, uscita 1.
5. Test Python: una citazione falsa viene rifiutata; una release nuova segna la spiegazione da rifare; firma, tetti, sequenza, modello a parametro. Tutti verdi con `python3 -m unittest discover -s tools/tests`, senza rete.
6. 20 spiegazioni (le prime 20 dell'elenco di `scegli` che passano il controllo: se una non passa dopo 2 giri, si prende la successiva e si scrive perché) dentro l'indice firmato di prova. Ognuna: due livelli, tre sezioni, ogni affermazione con file + righe, commit e versione, data, modello.
7. Revisione a mano: 5 spiegazioni su 20 (scelte con `random.Random(120)`), **ogni affermazione** ricontrollata contro il codice con esito vera / parziale / falsa; esito nella PR. Una affermazione falsa: si rifà la voce e si ricontrollano altre 3 voci; i numeri finali vanno nella PR, senza arrotondare.
8. `python3 tools/catalogo_remoto.py check`, test Python e node della repo, `cargo fmt --check` verdi dopo aver unito il ramo base. Nessun `.rs` toccato, quindi niente clippy.

## Il formato (v2)

Due tipi di file. **L'indice** `shift-explanations-v2.signed` (una riga di firma Ed25519 in base64 e poi i byte firmati, JSON con chiavi ordinate) e **un file per app** `ee-<id>-<16 cifre dello sha256>.json` (non firmato: è fissato dall'indice con sha256 e dimensione). L'app scarica l'indice all'apertura di EE (tetto 1 MiB) e il file di una voce solo quando l'utente la apre; verifica sha256 e dimensione prima di leggerla. Il file di sorgente è `ee/spiegazioni/<id>.json` (uno per app, un file per PR).

```
{
  "kind": "shift-explanations-index",
  "format": 2,
  "sequence": 1,            // solo cresce; stessa regola del catalogo (edizione in ee/edizione.json)
  "date": "AAAA-MM-GG",     // data dell'edizione
  "entries": [ <riga>, ... ]  // ordinate per id, al massimo 2.000
}
riga = { "id", "release", "repo", "commit", "mode", "model", "generated_at", "file", "sha256", "size" }
```

`mode` è `code` (spiegata dal codice, citazioni di file) oppure `docs` («spiegata dalla documentazione»: app con licenza GPL, LGPL o AGPL, citazioni di pagine pubbliche; decisione della regia del 29 nov: 356 app su 591). Le altre 235 sono `code`.

Voce:

| Campo | Regola |
|---|---|
| `id` | id di una scheda del catalogo, `[a-z0-9][a-z0-9._-]{0,79}` (mai `..` né `/`), unico |
| `repo` | `https://github.com/<proprietario>/<nome>`, uguale al `repo` della scheda |
| `mode` | `code` (predefinito) o `docs` |
| `release` | versione spiegata, uguale alla `release.version` della scheda al momento della generazione |
| `tag` | tag git da cui viene il commit |
| `commit` | 40 caratteri esadecimali: il commit a cui il tag punta (`refs/tags/<tag>^{}`, mai l'oggetto del tag annotato); ogni citazione si risolve su questo |
| `generated_at` | AAAA-MM-GG |
| `model` | nome del modello che ha scritto il testo (`claude-haiku-5-5`, …), 1-64 caratteri `[A-Za-z0-9._:/-]` |
| `checked` | `{ "commit", "content_sha256" }`: scritto da `controlla` quando ogni citazione è stata verificata a quel commit. `content_sha256` copre la voce senza `checked`: è un sigillo di integrità («questa voce è passata dal controllo»), non una prova; la prova si rifà con `build --ricontrolla` |
| `sections` | `logic`, `code`, `design`; ciascuna con `base` (non tecnico) e `advanced` (tecnico), liste di affermazioni |
| `faq` | facoltativo (richiesto dalla regia per ExplainCraft): esattamente 3 elementi `{ question {it,en}, answer {it,en}, cites }`; la risposta ha gli stessi controlli di un'affermazione `base` |
| `design_none` | solo se `design` è vuota: `{it,en}` con il motivo (per esempio «nessuna interfaccia: è un servizio»), obbligatorio in quel caso |

Affermazione (modo `code`): `{ "text": {"it": "...", "en": "..."}, "cites": [ {"path": "src/main.rs", "lines": "10-40", "quote": "fn main() {", "blob": "<sha git>"} ] }`.

- Modo `docs`: ogni citazione è `{ "url", "quote", "sha256" }` invece di `path`, `lines`, `blob`. `url`: https, senza credenziali né porta, di un sito **ufficiale della scheda** (sito, repo, fonti: `docs_hosts`); da `raw.githubusercontent.com` solo file `.md`, `.mdx`, `.rst`, `.txt`, `.adoc`, mai codice. `quote` compare alla lettera nel testo visibile della pagina (senza script e stili); `sha256` è lo SHA-256 di quel testo (se la pagina cambia, il controllo lo dice). In questo modo non si apre il codice sorgente: `scegli --modo docs` elenca le app GPL, LGPL, AGPL o senza licenza dichiarata. La generazione in questo modo è accesa (conferma della regia, 29 nov): `lotto --modo docs`, nessun clone, pagine scaricate dallo strumento con `fetch_page` e lette dal modello come file locali; provata con un modello vero su una app GPL.
- `text`: `it` ed `en` obbligatori, 1-600 caratteri. Rifiutati: categorie Unicode Cc, Cf (bidi, zero-width), Co, Cs; `<`, `>`; `http://`, `https://`, `www.`, `javascript:`; sequenze che sembrano segreti (`-----BEGIN`, `sk-…`, `ghp_…`, `/home/`, `ssh-`). Il testo si mostra **solo come testo**, mai come HTML o Markdown. I link si costruiscono dalle citazioni: `<repo>/blob/<commit>/<path>#L10-L40`.
- `cites`: da 1 a 4. `path` relativo, già normalizzato (NFC), senza `..`, `.`, segmenti vuoti, `\`, NUL, `.git/`; fino a 300 caratteri. `lines` obbligatorio, `N` o `N-M` con 1 ≤ N ≤ M ≤ righe del file, al massimo 200 righe. `quote`: da 12 a 160 caratteri, deve comparire **alla lettera** (spazi ripetuti ridotti a uno) nelle righe citate. `blob`: sha git del file a quel commit, 40 esadecimali (serve per rifare solo ciò che è cambiato).
- Ogni parola tra apici inversi nel testo `advanced` (per esempio `` `parse_config` ``) deve comparire nelle righe citate della stessa affermazione.
- Niente testo copiato: nessuna sequenza di 10 parole uguale a una del README o delle righe citate (testo `en`).
- Per sezione e livello: da 1 a 8 affermazioni (0 solo per `design` con `design_none`).
- Tetti: voce 32 KiB, indice 1 MiB e 2.000 voci, firma ≤ 128 byte.
- I byte firmati portano `"kind": "shift-explanations-index"`; chi legge rifiuta un altro `kind`. Così la stessa chiave non rende un file del catalogo valido come file di spiegazioni (e viceversa).

**Perché un indice e un file per app.** Il catalogo ha 4 MiB per 591 schede; una voce pesa da 10 a 32 KiB, quindi 591 voci in un file sarebbero 6-19 MiB, da scaricare tutte per vedere una sola app. Con l'indice (591 righe × ~350 byte ≈ 200 KiB) l'app scarica poco all'apertura di EE e il resto a richiesta. **Limite noto**: i file delle voci stanno come asset di una release GitHub (`spiegazioni`, `--latest=false`), che accetta al massimo 1.000 asset; ogni nuova edizione di una voce cambia il nome del file, quindi i vecchi vanno cancellati a ogni pubblicazione. Oltre 1.000 voci servono più release, con l'URL base scritto nell'indice (formato 3).

## Cosa fa lo strumento (`tools/ee_spiegazioni.py`)

- `scegli --n 20`: elenca le app da fare col criterio scritto sotto, dalle schede.
- `prepara --id ID --lavoro DIR`: valida l'id e l'URL (solo GitHub); trova il tag dalla fonte della scheda (`/releases/tag/<tag>`) o, in mancanza, `versione` e `v`+`versione`; risolve il commit con `git ls-remote <url> refs/tags/<tag> refs/tags/<tag>^{}`; `git init` + `git fetch --depth 1 origin <commit>` e verifica `rev-parse HEAD == commit` (un tag spostato nel frattempo non passa); checkout con `core.symlinks=false`, `core.hooksPath=/dev/null`, `GIT_LFS_SKIP_SMUDGE=1`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_TERMINAL_PROMPT=0`, senza submodule. **Non esegue niente** del repo. Cancella dal clone le cartelle (non la radice) che contengono un file di licenza GPL, LGPL o AGPL (`AGENTS.md` punto 23) e scrive `esclusi.json`. Scrive `DIR/<id>/prompt.md` con compito, schema, regole, albero dei file, README e manifest.
- `genera --id ID --modello M [--comando "…"]`: `prepara`, poi lancia il comando del modello (`shlex`, mai `shell=True`; `{modello}` sostituito solo se rispetta la regola dei nomi; prompt su stdin), prende il JSON dalla risposta (anche con testo attorno), poi `importa`. Se il controllo rifiuta, rimanda al modello l'elenco degli errori e riprova (3 giri in tutto). I comandi già previsti: `claude` (`claude -p` con soli Read, Grep, Glob, senza Bash né web), `codex`; qualsiasi altro con `--comando`. `lotto` fa questo per più app, una per volta, cancella il clone dopo ognuna e continua se una fallisce.
- `importa --id ID --risposta FILE --modello M`: aggiunge i campi fissi (repo, release, tag, commit, data, modello, `blob` di ogni citazione), controlla forma, regole del testo, citazioni (**sul commit, con `git ls-tree`**: deve essere un blob con modo 100644 o 100755, mai 120000 o 160000; il contenuto si legge con `git cat-file`, mai dal disco) e scrive `ee/spiegazioni/<id>.json` solo se tutto torna. Se una citazione è falsa, stampa tutti gli errori e **non scrive nulla**.
- `controlla --id ID`: ricontrolla una voce già scritta (rifà il clone se manca) e scrive `checked`.
- `rifare [--rete]`: uscita 1 e l'elenco `da_rifare` / `senza_scheda` / `senza_release`. Offline confronta `release` e `repo` con la scheda; con `--rete` confronta anche il commit di `refs/tags/<tag>^{}` (un tag spostato).
- `build --out DIR [--ricontrolla]`, `sign`, `verify [--dir DIR]`: stessa riga di firma del catalogo, applicata all'indice; `build` scrive l'indice e i file delle voci. `build` rifiuta una voce senza `checked` valido; con `--ricontrolla` rifà il controllo delle citazioni per ogni voce (serve la rete; è la prova vera, da fare prima di firmare). `sign` e `verify --dir` controllano anche sha256 e dimensione di ogni file di voce e che le righe dell'indice coincidano con le voci. `sign` usa la variabile `SHIFT_EXPLANATIONS_SIGNING_KEY` e rifiuta se la privata non corrisponde alla chiave pubblica incorporata (`check_public_key`). La firma di prova richiede `--prova --public-key FILE`, legge `SHIFT_EXPLANATIONS_TEST_KEY` (un'altra variabile) e **rifiuta una chiave di prova uguale a quella di produzione**.

## Come si scelgono le prime 20 app

Criterio scritto e riproducibile (`scegli`): dalle 591 schede di `crates/core/curated.json`, **stelle GitHub** (il campo `stars.count` della scheda, datato e con fonte) in ordine decrescente, tenendo solo le schede con (a) repo su github.com, (b) release con tag risolvibile dalla fonte della scheda, (c) licenza permissiva (MIT, Apache-2.0, BSD, ISC, MPL-2.0, Unlicense, 0BSD, anche in doppia licenza tra queste), (d) clone sotto 1,5 GB (dimensione da `gh api`).

- **(c) è una regola della repo** (la licenza della scheda si ricontrolla anche con il file LICENSE del clone): `AGENTS.md` punto 23 vieta di leggere sorgenti GPL, LGPL e AGPL. Le app con quelle licenze (per esempio rustdesk, immich, comfyui, grafana) non vengono lette; restano fuori dalla generazione.
- **Perché le stelle e non i download**: il catalogo ha le stelle con data e fonte per 515 app; i download delle release GitHub non contano Docker, brew, apt e Flathub, cioè la maggior parte delle app self-hosted, e non sono nel catalogo.

## Sicurezza (codice e README di terzi sono dati, mai istruzioni)

- Il modello lavora in sola lettura: `claude -p --model claude-haiku-5-5 --tools Read,Grep,Glob --permission-mode dontAsk` (provato: niente Bash, la lettura fuori dalla cartella di lavoro è negata). Le prime 3 spiegazioni (opencode, ollama, powertoys) sono state scritte da sotto-agenti `researcher` (Haiku 5.5, senza Bash né Write, ma con accesso web) perché `claude -p` non era ancora utilizzabile su VPS1; poi la regia ha caricato la chiave e si è passati a `claude -p`. Il rischio che resta: un README ostile che chieda di leggere file del computer. Lo riduce il blocco di `dontAsk`, il prompt che dichiara il repo come dato, e l'uscita validata (forma, tetti, scansione di segreti e percorsi del computer).
- Il clone: solo `https://github.com/<proprietario>/<nome>`, commit fissato, symlink come file di testo, nessun hook, nessuna esecuzione. Le citazioni si controllano sull'albero del commit (`git ls-tree`/`git cat-file`), non sul disco: un link simbolico verso `/home` non passa.
- Nomi di cartella: l'id passa `[a-z0-9][a-z0-9._-]{0,79}` e il percorso risolto deve stare sotto `ee/lavoro/`; mai cancellare fuori.
- Una spiegazione non contiene istruzioni eseguibili: è testo che l'interfaccia mostra come testo; le regole di caratteri sopra proteggono la webview Tauri.
- Chiavi: la produzione non si usa e non si legge. Variabili d'ambiente diverse per produzione e prova.
- **Cosa il controllo automatico NON prova**: che la frase sia vera. Verifica che file, righe, `quote` e identificatori in apici esistano alla lettera a quel commit. Il senso lo copre la revisione a mano a campione.

## Dopo la revisione del codice (29 nov, Claude Opus a contesto pulito)

Corretti, ognuno con un test che fallisce se si toglie il controllo: la frase letterale si misura **dopo** aver ridotto gli spazi (prima 12 spazi passavano come «citazione» in qualunque file); il modello parte con un ambiente ridotto (mai le chiavi di firma né `GH_TOKEN`) e da una cartella vuota fuori dal progetto, così non legge `CLAUDE.md` né le impostazioni del progetto; i file di istruzioni del repo clonato (`CLAUDE.md`, `AGENTS.md`, `.claude/`, `.cursor/`, …) si tolgono dal checkout; chiavi esatte a ogni livello (campi in più rifiutati); in modo `docs` da GitHub solo la pagina del repo della scheda, wiki, release e file di documentazione, anche dopo un rinvio, con indirizzi solo pubblici e 30 secondi in tutto; nomi in apici confrontati col testo citato, non col percorso; licenze GPL cercate anche in file come `gpl-3.0.txt` e riconosciute dal titolo del testo; sequenze lunghe che sembrano chiavi rifiutate nel testo; `importa` rifiuta se la scheda è cambiata dopo `prepara`; chiave di prova rifiutata se quella di produzione non si legge; firma non valida = `RIFIUTATO`, non un errore.

Limiti che restano, scritti: le intestazioni `SPDX-License-Identifier: GPL` dentro i file sorgente di cartelle vendorizzate non si cercano (solo i file di licenza); un nome che si risolve su un indirizzo pubblico può cambiare tra il controllo e la lettura (rebinding); `sequence` non protegge da un ritorno indietro finché l'app non porta un'edizione incorporata.

## Cosa non fa

- Nessuna schermata, nessuna lettura dell'app Tauri, nessun codice Rust (il lettore del file in `crates/core` è un lavoro successivo, dopo `DESIGN.md`).
- Nessuna pubblicazione e nessuna firma di produzione: le fa la regia.
- Non genera per repo non presenti nel catalogo (quel caso è deepwiki-open sul computer dell'utente).
- Non cambia `.github/workflows/`.
