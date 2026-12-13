# Lotto 3 del catalogo Repo (+3.000 schede, in sei lotti da 500)

Il lotto 3 aggiunge 3.000 schede Repo a quelle già pubblicate (1.000 su `main`)
e a quelle del lotto 2 (+2.000, PR #629, non ancora unita). Il catalogo
arriva a 6.000 schede. Questa PR porta il **lotto 3a** (500 schede) e gli
strumenti; i lotti 3b–3f seguono in PR separate, ciascuna con il proprio file
`schede-3x.jsonl` e `campione-3x.jsonl` in questa cartella.

## Selezione (13 dicembre 2026)

- Fonte: le pagine GraphQL Search già raccolte per il lotto 2 (36.631
  repository distinti con più di 1.000 stelle e push dopo il 13 dicembre
  2024) più 23 repository trovati per argomento (`uncensored`, `abliteration`,
  `local-llm`, `ollama`, `llama-cpp`, `gguf`, …). Il confronto con l'indice di
  ecosyste.ms Repos non è stato rifatto: il lotto 2 aveva già mostrato che le
  prime pagine non aggiungono candidati.
- Stessi filtri del lotto 2: non archiviato, non fork, licenza gratuita
  riconosciuta scritta sulla scheda, nessuna lista Awesome o raccolta di
  link, nessun pacchetto conforme su macOS ARM, Linux x64 o Windows x64
  secondo lo standard di `main`. Sono esclusi i 3.000 repository già nelle
  schede di `main` e del lotto 2 e quelli che compaiono nelle PR aperte
  #617, #618, #630, #631, #634 e #639 (nessuna sovrapposizione residua).
- Il filtro contenuti per adulti esclude solo i contenuti sessuali espliciti
  (`nsfw`, `hentai`, `porn`, `xxx`, `adult content`, flag GitHub): «uncensored
  AI» non è più un termine escluso (come nella PR #639). Le AI senza
  censura, gli strumenti di abliterazione e i modelli e frontend locali
  passano per primi nel lotto 3a (`--prima`).
- Le schede sono ordinate per utilità e poi per stelle, come nel lotto 2.
  Il lotto 3 sceglie in quest'ordine le prime 3.000 pubblicabili.
- Testi: nuove regole in `tools/schede_repo_lotto3.tsv`. Le regole generiche
  («di riserva», categoria con `~`) leggono solo la descrizione del progetto;
  quelle specifiche leggono anche gli argomenti. Nessun testo è copiato:
  `prevent_copy` confronta ogni scheda con descrizione e README.

## Campione di 20

[`campione-3a.jsonl`](campione-3a.jsonl): 20 schede ordinate per SHA-256 dell'URL
minuscolo, confrontate con l'API REST di GitHub (stelle, licenza, linguaggio,
ultimo push, archiviato, fork, ultima release) e con la valutazione dello
standard su tre sistemi. Esito: **20 su 20 coerenti**, nessuna con un pacchetto
conforme. Alcune schede mostrano file di archivio (`.zip`, `.tar.gz`) nella
release: lo standard li scarta (senza hash pubblicato o per un sistema
sbagliato); il motivo per sistema è nel campo `standard`.

## Limite noto

La classificazione è automatica, su regole sul testo breve del progetto.
Nel controllo a campione di 30 schede la categoria era ragionevole in circa
quattro su cinque; le altre hanno una categoria o una frase più generica del
dovuto (per esempio «libreria» per un modulo di formati). Non c'è riverifica a
mano, come da regole del 13 dicembre.

## Misura con 5.999 schede

`catalogo_repo.py` costruisce il feed da `main` (1.000) + lotto 2 (2.000) +
sei lotti 3 (3.000): **5.999 voci** (una scheda del lotto 2, `LinwoodDev/Butterfly`,
è già nel catalogo App di `main` e `build` la scarta). Peso: 4.085.030 B, firmato
4.085.119 B, con gzip 320.147 B (con 3.000 schede: 2.035.788 B e 168.249 B nel
lotto 2). Chromium 159.0.8154.6 su AX42, viewport 1440 e 390 px, chiave Ed25519
effimera, `tools/bench_repo.py --payload`; [misure complete](misure-6000.log).

| Vista | Apertura (ms) |
|---|---:|
| `repo-en.html` 1440 / 390 px | 107,1 / 102,1 |
| `repo-it.html` 1440 / 390 px | 128,5 / 134,3 |
| `en.html` apertura della sezione 1440 / 390 px | 59,5 / 66,2 |
| `it.html` apertura della sezione 1440 / 390 px | 66,4 / 66,3 |

Ricerca, scorrimento e cambio pagina restano tra 7 e 36 ms.

## Riproduzione

```sh
PYTHONPATH=tools python3 tools/schede_repo.py --date 2026-12-13 --cache <cache> \
  --out <uscita> --count 3000 --ecos-pages 0 --exclude-existing <schede già nel catalogo> \
  --github-pages <pagine.json> <nodi-ai.json> \
  --prima 'uncensored|abliterat|decensor|refusal|local[- ]?llm|local[- ]ai|ollama|llama[-.]?cpp|gguf|koboldcpp|open-webui|lm-studio|self-hosted-ai|jailbreak[-_ ]llm'
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl <schede-lotto-2> data/repo/lotto-3/schede-3*.jsonl > shift-repo-v1.json
```

I metadati live cambiano dopo la raccolta; il campione documenta lo stato del
13 dicembre.
