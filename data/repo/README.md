# Primo lotto del catalogo Repo

Il 13 dicembre 2026 la release `catalogo` conteneva i due feed App e
zero schede Repo pubblicate. [Il lotto](repo-verificati.jsonl) porta a
**1.000 le schede pubblicabili** nel formato `shift-repo-v1` della #582.
Il payload contiene 682.854 byte e ha SHA-256
`d5fa9ca897fe30434f3ff44ebf6b6fc8ff1e482ea21604e8414e34404b115583`.
La prova locale di firma e verifica ha usato una chiave Ed25519 effimera.
La firma di produzione e la distribuzione seguono il [ciclo del catalogo Repo](../../docs/catalogo-repo.md).

## Selezione del 13 dicembre 2026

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

## Campione GitHub

Il [campione di 20](campione.jsonl) è ordinato per SHA-256 dell'URL GitHub
minuscolo. Il confronto indipendente con l'API REST ha verificato identità,
stato, stelle oltre soglia, ultimo push, linguaggio, licenza, tag e gli esiti
dei tre sistemi. I README REST sono stati confrontati di nuovo con le schede,
compreso il README di `whylabs/whylogs` con SHA diverso dalla lettura GraphQL.
[Revisione bilingue del campione](revisione.tsv)

## Riproduzione

Per ricostruire gli stessi byte a partire dal lotto revisionato:

```sh
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl > shift-repo-v1.json
sha256sum shift-repo-v1.json
```

Per una nuova raccolta, usare una directory di uscita separata e una cache
riutilizzabile. `--github-pages` consente di ripartire da pagine salvate di
GitHub GraphQL Search, ciascuna con il campo `nodes`.

```sh
python3 tools/schede_repo.py --date 2026-12-13 --cache /tmp/cache-repo --out /tmp/lotto-repo
```

I metadati live possono cambiare dopo la raccolta. I riscontri REST nel
campione documentano la revisione indipendente di questo lotto.

## Raccolte di prompt con avviso (14 dicembre 2026)

[`jailbreak-avviso.jsonl`](jailbreak-avviso.jsonl) contiene le 5 schede delle
raccolte di prompt per aggirare le protezioni dei servizi AI che Pampa ha
fatto passare da `fuori` a `avviso` in `strumenti-esclusi.tsv`. Il testo è
originale e i dati (stelle, licenza, ultimo push) vengono dall'API GitHub del
14 dicembre. Il feed aggiunge a descrizione e pubblico la frase d'avviso
(`AVVISO_COPIA` in `tools/decisioni_repo.py`), una volta sola. Si passa a
`tools/catalogo_repo.py` insieme agli altri file di schede.
