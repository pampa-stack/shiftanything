# Lotti del catalogo Repo

## Primo lotto (#626)

Il 13 dicembre 2026 la release `catalogo` conteneva i due feed App e
zero schede Repo pubblicate. Il primo lotto ha preparato
**1.000 schede pubblicabili** nel formato `shift-repo-v1` della #582.
Il payload della #626, ordinato per stelle, conteneva 682.854 byte e aveva SHA-256
`d5fa9ca897fe30434f3ff44ebf6b6fc8ff1e482ea21604e8414e34404b115583`.
La prova locale di firma e verifica ha usato una chiave Ed25519 effimera.
La firma di produzione e la distribuzione seguono il [ciclo del catalogo Repo](../../docs/catalogo-repo.md).

### Selezione del 13 dicembre 2026

- Progetti originali pubblici con più di 1.000 stelle GitHub e push dal
  13 dicembre 2024. La ricerca GraphQL ha usato fasce di stelle e topic per
  dare priorità a strumenti e librerie. Il giro finale ha esaminato 7.944
  repository distinti. Le letture di release e README ancora fuori cache
  hanno usato 66 richieste e 66 punti GraphQL, entro la quota oraria.
- Le pagine dell'indice generico di ecosyste.ms Repos non hanno restituito
  candidati con i requisiti nelle prime dieci pagine. L'endpoint di dettaglio
  ha invece confermato 1.000 identità su 1.000. Per 999 di queste anche la sua
  istantanea soddisfaceva entrambe le soglie. Il feed usa stelle e push di
  GitHub, la fonte primaria per entrambi i valori. [API ecosyste.ms Repos](https://repos.ecosyste.ms/docs/index.html)
- Il filtro esclude archiviati, fork, liste Awesome, contenuti per adulti e
  repository già nel catalogo App o nella lista dei canali Flathub verificati.
  Il codice del progetto è consultabile gratuitamente con una licenza SPDX
  riconosciuta. La scheda indica la gratuità del codice.
- Lo standard di main valuta la release di riferimento per macOS ARM,
  Linux x64 e Windows x64. Sono stati esclusi 117 repository con un
  candidato desktop che superava lo standard. I pacchetti solo mobili
  non superano questo controllo. Il lotto prende le prime 1.000 schede per
  stelle dalla selezione pubblicabile.
- Il testo italiano e inglese è originale. Le regole redazionali usano
  fatti dai metadati pubblici. La funzione `prevent_copy` di
  `schede_importate.py` confronta descrizioni e pubblico con il sommario
  GitHub e con i README individuati. Il lotto conserva il testo redazionale e
  gli identificativi delle fonti.

### Campione GitHub del primo lotto

Il [campione di 20](campione.jsonl) è ordinato per SHA-256 dell'URL GitHub
minuscolo. Il confronto indipendente con l'API REST ha verificato identità,
stato, stelle oltre soglia, ultimo push, linguaggio, licenza, tag e gli esiti
dei tre sistemi. I README REST sono stati confrontati di nuovo con le schede,
compreso il README di `whylabs/whylogs` con SHA diverso dalla lettura GraphQL.
[Revisione bilingue del campione](revisione.tsv)

## Secondo lotto (#578 e #579)

Il secondo lotto del 13 dicembre 2026 aggiunge **2.000 schede**. Il feed
completo contiene **3.000 repository distinti**. La raccolta ha esaminato
36.631 repository distinti dalle pagine GitHub GraphQL per fasce di stelle
e topic, comprese le pagine già disponibili dalla #626. I candidati sono
passati attraverso gli stessi filtri per licenza libera, attività, contenuti
per adulti, liste Awesome, fork e progetti archiviati. La selezione esclude
i repository del primo lotto, del catalogo App e dei canali Flathub verificati.

Il generatore ha controllato release e README con interrogazioni GraphQL
raggruppate e cache locale, entro la quota oraria. Il giro finale ha escluso
324 candidati con un pacchetto conforme per almeno
uno tra macOS ARM, Linux x64 e Windows x64. Le schede ammesse usano le
regole redazionali bilingui e il confronto anticopia con i testi di riferimento
della #626. Il feed presenta prima gli strumenti per le attività quotidiane
di una persona o una PMI. Le stelle ordinano le schede all'interno di
ciascuna fascia di utilità.

### Campione GitHub del secondo lotto

Il [campione di 20](campione-lotto-2.jsonl) usa l'ordine SHA-256 dell'URL
GitHub minuscolo. Il confronto con GitHub REST ha confermato 20 identità
pubbliche, non archiviate e non fork, le soglie di stelle e attività,
linguaggio e licenza, tag ed esito sui tre sistemi. I README accessibili
tramite REST sono stati usati per ripetere il confronto anticopia. La
rilettura redazionale ha precisato dodici testi e sostituito una raccolta
di riferimenti con il candidato successivo. [Revisione bilingue](revisione.tsv)

### Misure del feed da 3.000 schede

Il payload ha SHA-256 `7d8f284ec7a6fef86e5f9e1b3ac45d1b02327fc2c16417d3a5b5cdf5aa2268c0`.

Chromium 159.0.8154.6 su AX42, server HTTP locale, viewport da 1440 e
390 px, italiano e inglese. La firma usa una chiave Ed25519 effimera. Le due
edizioni sono servite dagli stessi frontend e usano pagine da 30 risultati.

| Schede | JSON | Firmato | Firmato con gzip |
|---:|---:|---:|---:|
| 1.000 | 682.854 B | 682.943 B | 57.570 B |
| 3.000 | 2.035.699 B | 2.035.788 B | 168.249 B |

| Vista | Apertura con 1.000 | Apertura con 3.000 | Riapertura con 3.000 |
|---|---:|---:|---:|
| `repo-en.html` a 1440 px | 413,56 ms | 94,6 ms | — |
| `repo-en.html` a 390 px | 74,3 ms | 85,7 ms | — |
| `repo-it.html` a 1440 px | 103,03 ms | 100,03 ms | — |
| `repo-it.html` a 390 px | 78,27 ms | 106,12 ms | — |
| `en.html` a 1440 px | 65 ms | 40,7 ms | 56,8 ms |
| `en.html` a 390 px | 45,2 ms | 51,6 ms | 55,9 ms |
| `it.html` a 1440 px | 53,2 ms | 47,1 ms | 56,4 ms |
| `it.html` a 390 px | 83,3 ms | 53,7 ms | 54,1 ms |

Per il web il tempo parte dalla navigazione. Per il frontend Tauri servito
nel browser parte dal clic sulla scheda Repo, dopo la navigazione alla pagina
principale. Entrambe le misure terminano al primo risultato visibile.
Le riaperture sono mediane di cinque cambi scheda con il feed già caricato.

## Riproduzione del feed completo

Per costruire il feed da tutte le [schede revisionate](repo-verificati.jsonl):

```sh
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl > shift-repo-v1.json
sha256sum shift-repo-v1.json
```

Per una nuova raccolta, usare una directory di uscita separata e una cache
riutilizzabile. `--github-pages` consente di ripartire da pagine salvate di
GitHub GraphQL Search, ciascuna con il campo `nodes`.

```sh
git show 980a502e:data/repo/repo-verificati.jsonl > /tmp/lotto-repo-1.jsonl
python3 tools/schede_repo.py --date 2026-12-13 --cache /tmp/cache-repo \
  --out /tmp/lotto-repo-2 --count 2000 --ecos-pages 0 \
  --exclude-existing /tmp/lotto-repo-1.jsonl --github-pages /tmp/pagine-github/*.json
python3 tools/bench_repo.py --payload shift-repo-v1.json
```

I metadati live possono cambiare dopo la raccolta. I riscontri REST nei
campioni documentano le revisioni indipendenti.

## Raccolte di prompt con avviso (14 dicembre 2026)

[`jailbreak-avviso.jsonl`](jailbreak-avviso.jsonl) contiene le 5 schede delle
raccolte di prompt per aggirare le protezioni dei servizi AI che Pampa ha
fatto passare da `fuori` a `avviso` in `strumenti-esclusi.tsv`. Il testo è
originale e i dati (stelle, licenza, ultimo push) vengono dall'API GitHub del
14 dicembre. Il feed aggiunge a descrizione e pubblico la frase d'avviso
(`AVVISO_COPIA` in `tools/decisioni_repo.py`), una volta sola. Si passa a
`tools/catalogo_repo.py` insieme agli altri file di schede.
