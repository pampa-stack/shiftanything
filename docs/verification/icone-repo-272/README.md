# Icone delle 460 schede AI — #272

Repo, MCP e skill usano il campo `logo` e il rendering locale delle app, nella
griglia, tabella e dettaglio. Le spiegazioni restano disponibili (#275).
La PR è destinata alla release successiva alla 0.25; integra main `0c6b1c3f` (0.25.0).

## Immagini e provenienza

- 30 loghi da file della repo a commit fisso, via raw.githubusercontent.com.
- 430 avatar da github.com/<owner>.png; nessun ripiego generato necessario.
- 460 PNG ottimizzate 64×64: **2.406.873 byte (2,30 MiB)**; **4.813.746 byte**
  comprese le copie identiche nel frontend.
- [SOURCES.json](../../../assets/ai-icons/SOURCES.json) registra ogni URL,
  commit/data, autore, hash originale e finale, dimensioni, byte, trasformazione,
  tentativi e licenza dichiarata o assenza esplicita. La licenza del codice è
  separata e non viene attribuita al logo o all’avatar. Uso di identificazione
  autorizzato dal ticket; nessuna approvazione dei proprietari è implicata.
- Acquisizione iniziale: 460 pagine di metadati e 466 tentativi di immagine
  (6 loghi non utilizzabili, seguiti dall’avatar), una volta per fonte con pausa
  di 0,5 s. Al merge Hindsight cambia da vectorize-io a hindsightai: una nuova
  pagina e un nuovo avatar sostituiscono la vecchia voce; le altre 459 usano la
  cache. Nessuna API per le fonti, retry, polling, sorgente dei progetti letto
  o servizio a pagamento.

## Misura del timeout

Ultimo allineamento a main `0c6b1c3f`, commit di integrazione `d166cd82`:

| Icone AI | Dump della vista AI (s) |
| ---: | ---: |
| 0 | 12,061 |
| 50 | 11,675 |
| 200 | 12,819 |
| 460 | 19,942 |

Il controllo main nella stessa vista AI, senza icone, richiede **13,932 s**;
nella vista App iniziale richiede **11,003 s**. La vista AI
include anche il costo di apertura e filtraggio della sezione; il confronto
0/460 della tabella usa invece la stessa vista. Tutte le varianti sono sotto
il riferimento di 46 s e il limite del test resta 120 s. La decodifica delle 460
PNG attuali sullo stesso headless-shell 149 richiede **1,491 s**, zero errori.

Sulla nuova base sono verdi fmt, clippy core e **419 unitari + 2 integrazioni**
(un ignored già esistente); Python standard **739 test, 8 skip, 553,038 s**.
I controlli di sensibilità seguenti appartengono alla base precedente c6341d74;
AIjson, CSS/JS e immagini AI non cambiano nell’ultimo aggiornamento di main.

[benchmark-final.json](benchmark-final.json) contiene le misure sull’ultima
base; [benchmark.json](benchmark.json) conserva quelle precedenti. Stesso
**headless-shell 149.0.7827.55 sulla stessa Linux VPS2**, prove in serie, stessi
flag CLI del test e limite **120 s invariato**. Il benchmark isola il gruppo
processi per poterlo terminare al timeout; il driver unittest resta originale.

Le varianti mantengono tutte le 460 voci; le immagini oltre N diventano iniziali,
anche in template e viste nascoste. AI aggiunge un click sulla sezione; App
mantiene la vista iniziale del test. La prima matrice usa la fixture baseline
senza schede remote. L’ultima colonna ripete la misura con le due schede remote
e la patch Handy del setup originale di `PageTests`.

| Icone | AI lazy (s) | App lazy (s) | AI eager (s) | AI con schede remote (s) |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 21,320 | 22,691 | 20,258 | 15,824 |
| 50 | 20,606 | 19,457 | 18,522 | 12,941 |
| 200 | 20,015 | 17,888 | 18,772 | 14,986 |
| 460 | 24,350 | 21,932 | 19,663 | 14,038 |

Il controllo fresco di main `c6341d74` senza icone termina in **25,709 s**.
Il vecchio riferimento 46,2 s comprendeva anche il parser Python e apparteneva
a una sessione diversa. Tutte le varianti IT restano entro quel riferimento.

Le icone sono **file PNG separati, senza data URI AI**: 1.840 riferimenti HTML,
460 URL unici, 7.536.640 byte RGBA unici. Tutte le viste AI sono lazy, comprese
quelle nascoste. Il test Node verifica zero richieste di icone AI nella vista
App iniziale e controlla prima che l’API abbia osservato risorse reali.
La decodifica forzata delle 460 PNG attuali sul medesimo headless-shell 149
richiede **2,833 s**, senza errori; tutte risultano 64×64.

**Il peso o il caricamento delle PNG non riproduce il timeout storico.**
Nemmeno eager o le schede remote lo riproducono nelle matrici. Il timeout è
ricomparso una volta nella suite standard completa: 731 test, 977,121 s, un errore
nel setup di `PageTests` a 120 s. È tracciato in **#305**. Non attribuiamo una
causa storica certa, né presentiamo lazy come soluzione provata di quell’errore.

Sono state osservate attese I/O globali elevate (some avg10=57,71%). Lo scope ha
quota 2 CPU, MemoryHigh 3 GiB, MemoryMax 4 GiB e SwapMax 1 GiB; picco cumulativo 3,62GiB,
nessun OOM-kill o superamento PIDsmax. La scansione delle immagini attraversava
anche lo scratch generato: cargo clean ha rimosso 1.001,6MiB e la cache è stata
spostata sotto `target/`. Nessuna immagine del progetto è stata spostata o esclusa.
La contesa è compatibile con la variabilità, **non una causa storica dimostrata**.

Dopo la pulizia, la suite profilata è verde:739 test, 8skip, 558,254 s; sei dump
Chromium 11,845–15,038 s, parser pochi secondi, nessun browser residuo. Il comando
standard senza strumentazione è poi verde: **739 test, 8skip preesistenti,
562,154 s**. Nessun test o timeout è stato indebolito. Un precedente rilancio
aveva tutti i casi Chromium verdi e un solo confronto di percorsi fallito,
perché TMPDIR passava da un symlink: **#310**, fuori perimetro. Usare il percorso
fisico assoluto risolve l’invocazione senza cambiare l’asserzione.

Riproduzione (creare prima le directory tmp/config/cache sotto `target/ai272`):

```sh
TMPDIR="$PWD/target/ai272/tmp" python3 tools/bench_ai_icone.py \
  --out target/ai272/bench-ai --view ai
TMPDIR="$PWD/target/ai272/tmp" python3 tools/bench_ai_icone.py \
  --out target/ai272/bench-app --view app
TMPDIR="$PWD/target/ai272/tmp" python3 tools/bench_ai_icone.py \
  --out target/ai272/bench-eager --view ai --loading-policy eager
TMPDIR="$PWD/target/ai272/tmp" python3 tools/bench_ai_icone.py \
  --out target/ai272/bench-sample --view ai --cards sample
TMPDIR="$PWD/target/ai272/tmp" python3 tools/bench_ai_icone.py \
  --out target/ai272/bench-main --source-ref c6341d74 --counts 0 --view app
```

Il programma salva HTML/DOM/stderr nel worktree, senza acquisizioni o API, e
fallisce se Chromium fallisce o supera 120 s. Registra uscita ed EOF separatamente.
Per la suite Python usare TMPDIR fisico assoluto nel worktree, perché alcune
prove cambiano directory o confrontano percorsi risolti.

## Catture Linux e accessibilità

Le due catture storiche, a 1440×1000 e 900×1000, sono state rimosse nella #338
perché mostravano gli avatar con ritratti. Gli alberi completi
`*-accessibility.json.gz` restano come evidenza della #272. Sono stati letti
assieme alle catture su Linux VPS2 con Xvfb e Chrome 156.0.8078.73 con finestra.

Tre colonne a 1440 px, due a900; loghi allineati e spiegazioni conservate. Gli
alberi hanno 30.608/30.312 nodi, il focus resta su AI e cinque regioni espongono
`live: polite`. Il riepilogo è `accessibility-summary.json`. Il difetto dell’header
osservato sulla base precedente è segnalato in #296; con Creator attivo dal main
integrato non compare nelle nuove catture IT.

```sh
DISPLAY=:284 TMPDIR=target/ai272/tmp \
  XDG_CONFIG_HOME="$PWD/target/ai272/config" \
  XDG_CACHE_HOME="$PWD/target/ai272/cache" \
  AI_ICONS_PIPE=1 AI_ICONS_XVFB=1 REQUIRE_CHROME=1 \
  AI_ICON_CAPTURE_DIR="$PWD/target/ai272/capture" \
  node --test --test-name-pattern='tutte le icone AI sono locali' tools/tests/test_sezioni_ai.mjs
```

CDP pipe serve perché il sandbox impedisce il listener TCP DevTools; le risposte
arrivano dallo stesso server locale tramite `Fetch.fulfillRequest`, senza cambiare
permessi o codice applicativo. TMPDIR relativo è limitato a Node, che mantiene la
directory corrente, per rispettare il limite delle Unix socket di Chrome.

Peso storico delle due PNG: **329.082 byte**. Totale PNG aggiunte nella #272, comprese le due copie
delle icone: **5.142.828 byte (4,90 MiB)**. Gli alberi gzip aggiungono **1.213.844 byte**.

## Generatori e controlli

Dopo il merge sono stati rigenerati catalogo e pagine, mantenendo 618 app/460 AI:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tools/export_tauri_proof.py \
  /mnt/dati/lavori/doop-design-09dbec27 --catalog-only
python3 tools/ai_icone.py verify
python3 tools/catalogo_remoto.py check
python3 tools/funzioni_catalogo.py verifica
```

`verify` controlla copertura, PNG/dimensioni, hash, fonti, commit fissi,
ripieghi dichiarati e copie frontend. I test Python coprono repo, MCP e skill
con logo e spiegazione; la regressione #275 è rossa senza fix e verde col fix.
Il cleanup CDP su target chiuso è corretto per #297.

Rust: fmt workspace, clippy core all-targets con `-D warnings`, cargo test core
`--no-fail-fast`: **419 unitari + 2 integrazioni verdi**, un ignored già su main.
Nessun file Rust proprio modificato; wasm non compilato per questa modifica.
Node finale: **9 casi IT + 10 EN/catalogo guasto**, zero skip, eseguiti in due
processi consecutivi sotto Xvfb; **23 unitari** su numeri, ricerca e attese.
Le altre suite browser Node non sono state eseguite per questa modifica.

L’ultima integrazione mantiene verdi i 19 casi Node (9 IT + 10 EN/catalogo guasto),
zero skip, e i 23 unitari. Le nuove catture e gli AX sono stati riletti dopo
quest’ultimo merge. Il target Rust è pulito; gli HTML/DOM grezzi dei benchmark
restano compressi con hash nello scratch ignorato sotto target/, senza file temporanei aggiunti alla PR.
