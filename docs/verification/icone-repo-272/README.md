# Icone delle 460 schede AI — #272

Le schede repo, MCP e skill usano il campo `logo` e il rendering locale delle
app: griglia, tabella e dettaglio. Il riquadro conserva le spiegazioni (#275).
La PR è destinata alla release successiva alla 0.25.

## Immagini e provenienza

- 30 loghi da file della repo a commit fisso su raw.githubusercontent.com.
- 430 avatar da github.com/<owner>.png; nessun ripiego generato necessario.
- 460 PNG ottimizzate 64×64: **2.405.273 byte**; **4.810.546 byte** includendo
  le copie identiche del frontend.
- [Manifest completo](../../../assets/ai-icons/SOURCES.json): URL, commit/data,
  hash originale e finale, autore, licenza dichiarata o assenza esplicita,
  trasformazione e tentativi falliti. La licenza del codice è separata e non
  viene attribuita al logo o all’avatar.
- Acquisizione: 460 letture di pagine per i metadati e 466 tentativi di immagine
  (6 loghi non utilizzabili, seguiti dall’avatar), una volta per fonte con pausa
  di 0,5 secondi. Nessuna API per le fonti, retry, polling, sorgente dei progetti
  o servizio a pagamento.

## Misura del timeout

[benchmark.json](benchmark.json) conserva risultati, versione del browser,
commit, hash HTML, byte, CPU, uscita e chiusura delle pipe. Tutte le prove usano
lo **stesso headless-shell 149.0.7827.55 sulla stessa VPS2**, in serie, con i flag
originali di `test_schede_dai_dati.py`. Nessun limite dei test è stato aumentato.

Ogni variante mantiene tutte le 460 voci e gli script originali della fixture;
solo le immagini oltre la quantità indicata vengono sostituite dalle iniziali.
La variante AI attiva la sezione con un click; quella App mantiene la vista
iniziale del test. Anche template, tabella e dettaglio seguono la stessa scelta.

| Icone uniche | AI lazy (s) | App lazy (s) | AI eager, controllo (s) |
| ---: | ---: | ---: | ---: |
| 0 | 18,867 | 10,647 | 10,878 |
| 50 | 18,311 | 11,476 | 13,925 |
| 200 | 19,613 | 11,210 | 16,792 |
| 460 | 14,914 | 10,752 | 14,708 |

Il controllo fresco della pagina di `origin/main` 5430731d senza icone termina
in **14,260 s**. Il precedente valore di 46,2 s comprendeva anche il parser
Python e apparteneva a una sessione diversa: non è una misura simultanea.
La pagina IT con le icone torna quindi entro quel riferimento senza cambiare
il timeout di **120 s**.

Le icone sono **file PNG separati**, non data URI nell’HTML. I 1.840 riferimenti
HTML riguardano 460 URL unici; il totale decodificato RGBA unico è 7.536.640 byte.
Tutte le immagini AI sono lazy, comprese quelle nelle viste nascoste. Il test
Node verifica zero richieste di icone AI nella vista App iniziale. Una prova
separata sul medesimo headless-shell forza `decode()` su tutte le 460 immagini:
**3,967 s, zero errori, tutte 64×64**. Questo tempo non è sommato al dump-dom.

**Il peso o il caricamento delle immagini non riproduce il timeout storico.**
Nemmeno la variante eager supera 17 s. Nelle prove tracciate il parser Python
richiede 2–3 s; non rimangono browser o pipe aperte. Lo scope ha quota di 2 CPU,
MemoryHigh 3 GiB, MemoryMax 4 GiB e SwapMax 1 GiB; durante la suite profilata
è stato osservato un picco complessivo di 3,62 GiB. I precedenti tentativi
eseguivano più verifiche pesanti contemporaneamente. La contesa di risorse è
un’ipotesi compatibile, **non una causa storica dimostrata**. Non attribuiamo il
verde alla sola modifica lazy: le misure in serie e la suite completa sono la
prova disponibile. Non sono stati indeboliti timeout, test o asserzioni.

Riproduzione, dalla radice del worktree (directory di output interne):

```sh
TMPDIR="$PWD/.cache-272/tmp" python3 tools/bench_ai_icone.py \
  --out .cache-272/bench-ai --view ai
TMPDIR="$PWD/.cache-272/tmp" python3 tools/bench_ai_icone.py \
  --out .cache-272/bench-app --view app
TMPDIR="$PWD/.cache-272/tmp" python3 tools/bench_ai_icone.py \
  --out .cache-272/bench-eager --view ai --loading-policy eager
TMPDIR="$PWD/.cache-272/tmp" python3 tools/bench_ai_icone.py \
  --out .cache-272/bench-main --source-ref origin/main --counts 0 --view app
```

Il programma salva HTML/DOM/stderr nel worktree, senza acquisire fonti o usare
API; termina con errore se Chromium fallisce o supera 120 s. Le misure usano
pipe drenate su file, distinguendo uscita Chromium e EOF. Il test originale,
con `subprocess.run(capture_output=True)`, è stato poi rieseguito nella suite
completa senza strumentazione: **732 test in 471,317 s, OK, 8 skip preesistenti**.
Per Python `TMPDIR` deve essere assoluto: alcune prove cambiano directory e un
percorso relativo rende irraggiungibile la directory temporanea.

## Prova Linux

Le PNG `ai-icons-linux-1440.png` e `ai-icons-linux-900.png` mostrano solo l’area
applicativa a 1440×1000 e 900×1000, su Linux VPS2 con Xvfb e Chrome 156 con
finestra. Gli alberi completi sono `*-accessibility.json.gz`;
`media-provenance.json` registra data, metodo e SHA-256. Le immagini e gli
alberi sono letti prima del commit. A 1440 px sono visibili tre colonne, a 900
due; tutte le immagini si decodificano. Il difetto preesistente dell’header a
900 px è segnalato separatamente in #296.

```sh
DISPLAY=:278 TMPDIR=.cache-272/tmp \
  XDG_CONFIG_HOME="$PWD/.cache-272/config" \
  XDG_CACHE_HOME="$PWD/.cache-272/cache" \
  AI_ICONS_PIPE=1 AI_ICONS_XVFB=1 REQUIRE_CHROME=1 \
  AI_ICON_CAPTURE_DIR="$PWD/docs/verification/icone-repo-272" \
  node --test tools/tests/test_sezioni_ai.mjs
```

CDP pipe serve perché il sandbox impedisce il listener TCP DevTools. Le risposte
arrivano dallo stesso server locale tramite `Fetch.fulfillRequest`, senza
cambiare permessi o codice applicativo. La cattura usa Chrome con finestra.
Il percorso TMPDIR relativo è limitato a questa invocazione Node, che mantiene
la directory corrente, per rispettare il limite delle Unix socket di Chrome.

## Controlli e rigenerazione

`ai_icone.py verify` verifica copertura, dimensioni, hash, fonti, commit fissi,
ripieghi dichiarati e copie frontend. I test Python coprono repo, MCP e skill
con logo e spiegazione. La regressione #275 è stata verificata rossa senza fix
e verde con fix. Il cleanup CDP su target già chiuso è corretto per #297.

Dopo il merge di main 5430731d sono stati rigenerati catalogo e pagine:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tools/export_tauri_proof.py \
  /mnt/dati/lavori/doop-design-09dbec27 --catalog-only
python3 tools/ai_icone.py verify
python3 tools/catalogo_remoto.py check
python3 tools/funzioni_catalogo.py verifica
```

Peso delle due PNG finali: **331.942 byte**; totale PNG aggiunte comprese
le due copie delle icone: **5.142.488 byte (4,90 MiB)**. Gli alberi accessibili
completi gzip aggiungono **1.205.736 byte**.

Restano 618 schede app e 460 voci AI. I risultati finali Node e Rust e il peso
delle prove sono registrati nel corpo della PR e nel rapporto al MAIN.
Nessun file Rust è cambiato; wasm non è stato compilato per questa modifica.
