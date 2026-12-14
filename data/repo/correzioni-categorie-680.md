# Categorie delle schede Repo: misura e correzione (#680)

Il 14 dicembre 2026 la issue #680 ha segnalato che circa 1 scheda Repo su 10 stava
nella categoria sbagliata. Questo documento descrive come l'errore è stato misurato,
che cosa è cambiato nelle regole e che cosa è cambiato nelle 1.000 schede di
`repo-verificati.jsonl`. **L'obiettivo «meno di 2 su 100» non è raggiunto sulle schede
mai viste dalle regole** (vedi «Risultato»).

## Come si misura

- **Universo**: 4.000 schede. Sono le 1.000 di `repo-verificati.jsonl`, le 2.000 dei
  lotti 3a, 3b, 3c e 3f (già su `main`: le PR #642, #643, #644 e #647 sono unite) e
  le 1.000 dei lotti 3d e 3e (PR #645 e #646 ancora aperte, lette con `git show`
  senza toccare i rami).
- **Campioni**: le schede sono ordinate per URL minuscolo e pescate con
  `random.Random(seme).sample`. **A+B**: seme `680`, 400 schede (le prime 200 sono A, le altre
  200 B). **C**: seme `6800` su ciò che non è in A+B. **D**: seme `6801` su ciò che non è in A, B, C.
- **Metadati**: descrizione e argomenti letti da GitHub (GraphQL) il 14 dicembre 2026.
- **Criterio scritto**: una scheda è *sbagliata* se l'etichetta che l'utente vede (per
  esempio «Sistema e file», «Audio, video e animazione») non descrive lo scopo
  principale del progetto, letto solo da descrizione e argomenti. Non conta come errore
  il caso in cui un'altra etichetta si adatta altrettanto bene: la scheda ha allora
  più categorie accettabili e nessuna delle due è sbagliata. I giochi non hanno una
  categoria propria: per loro valgono «Design e 3D» e «Sistema e file». Le schede
  cambiate dalle nuove regole sono state rigiudicate una per una; chi ha deciso è una
  persona sola (l'agente che ha costruito la PR), quindi il giudizio non è indipendente.

## Risultato

| Campione | Schede | Sbagliate prima (feed pubblicato) | Sbagliate dopo | Note |
|---|---|---|---|---|
| A (seme 680) | 200 | 39 (19,5 %) | 6 (3,0 %) | usato per scrivere le regole |
| B (seme 680) | 200 | 38 (19,0 %) | 5 (2,5 %) | usato per scrivere le regole |
| C (seme 6800) | 200 | 31 (15,5 %) | 7 (3,5 %) | usato in parte per scrivere le regole |
| **D (seme 6801)** | 200 | **17 (8,5 %)** | **14 (7,0 %)** | **mai visto prima delle regole**; al primo passaggio erano 15 |

Le regole nuove correggono bene i campioni su cui sono state scritte, ma su D, che non
conoscevano, la riduzione è piccola: 17 → 14 su 200. Il 3 % degli altri campioni è
quindi una stima ottimistica; la stima onesta è tra il 7 e il 9 %. Il campione D è
stato pescato prima delle ultime due correzioni (immagini e consolle, 15 → 14).

L'errore «prima» cambia da campione a campione (8,5–19,5 %) perché la mano che giudica
non è stata uguale: il confronto prima/dopo vale dentro un campione, non fra campioni.

## Che cosa è cambiato nelle regole

- `tools/schede_repo.py`, `classify`: non vince più la prima regola che combacia nel
  testo. Per ogni categoria si sommano la regola citata nella descrizione (peso 4, 3 o 2
  secondo la posizione: la prima frase pesa più di un elenco di funzioni), gli argomenti
  GitHub distinti che la nominano (anche scritti con il trattino: `video-generation` vale
  «video generation»), la forma dichiarata nelle prime parole («libreria», «SDK», «driver
  del kernel»…). Le regole di riserva valgono 1,5 sulla descrizione e metà sugli argomenti.
  Gli argomenti su sviluppo (react, docker…) nominano di solito lo strumento, non lo scopo, e
  pesano la metà; accessibilità e backup da soli, senza la descrizione, pure.
- `tools/schede_repo_categorie.tsv`: regole nuove per nomi di oggetti e attività (video:
  interpolazione, doppiaggio, testi di canzoni, anime; didattica: corsi, sfide di codice,
  schede di studio; sic: keystore, ambienti vulnerabili; progetti: Jira…).
- Regole vecchie corrette: `erp`, `cms` e `inventory management` non sono più e-commerce;
  `wiki`, `bookmarks` e `newsletter` non bastano più per «note»; `drivers? for` non basta più per
  «sistema»; `\bs3\b` non nomina più Amazon S3 nel nome di un chip ESP32; i nomi di
  piattaforme hardware (`esp32`, `raspberry pi`, `robotics`) e di consolle valgono solo come riserva; gRPC è
  codice, non rete; le estensioni del browser non sono più regola primaria.
- `tools/correggi_schede_repo.py`: la scheda cambia quando la nuova categoria è diversa
  (prima serviva un margine di 100 caratteri). Se il testo della nuova categoria ripete la
  descrizione di GitHub la scheda resta com'è e il rapporto lo dice. Nuova opzione `--keep`
  per le schede riviste a mano.

## Schede pubblicate (`repo-verificati.jsonl`)

Con le regole nuove 102 schede su 1.000 avrebbero cambiato categoria. Le 102 sono state
lette a mano: circa 32 correggono un errore, circa 53 passano a una categoria altrettanto buona e
17 peggiorano (per esempio `go-delve/delve` in «re», `pingcap/tidb` in «agenti»,
`aws/aws-sdk-go-v2` in «infra»). Quelle 17 sono in [lasciate-680.txt](lasciate-680.txt) e restano come
erano. **Cambiano 85 schede**; il rapporto è in [correzioni-categorie-680.jsonl](correzioni-categorie-680.jsonl).

Il feed costruito da `python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl`
pesa ora 682.935 byte e ha SHA-256
`3b0af53d85b34ca31aeaa5935e054ba4661606c81d3af3db01acc097e14939db`.

```sh
cd tools && python3 correggi_schede_repo.py ../data/repo/repo-verificati.jsonl \
  --nodes <pagine GraphQL> --date 2026-12-14 --keep ../data/repo/lasciate-680.txt \
  --out <schede corrette> --report <rapporto>
```

## Lotti 3: quante schede cambierebbero

I lotti non sono rigenerati in questa PR. Con le stesse regole, sulle stesse
letture GitHub del 14 dicembre (nessuna revisione a mano):

| Lotto | PR | Stato | Schede | Cambierebbero |
|---|---|---|---|---|
| 3a | #642 | unita | 500 | 144 |
| 3b | #643 | unita | 500 | 115 (una resta com'è: il testo nuovo ripete la descrizione GitHub) |
| 3c | #644 | unita | 500 | 109 |
| 3d | #645 | aperta | 500 | 126 |
| 3e | #646 | aperta | 500 | 123 |
| 3f | #647 | unita | 500 | 76 |

Dopo la revisione a mano di `repo-verificati.jsonl` circa il 17 % dei cambi peggiorava la scheda;
per i lotti conviene la stessa lettura prima di rigenerare.

## Che cosa non è risolto

- Mancano categorie: i giochi, la domotica (openHAB in «Sistema e file»), gli eventi
  (alf.io). Nessuna regola può metterli «nella categoria giusta» se la categoria non c'è.
- Le descrizioni dei downloader e dei player come «player generici», l'avviso del
  rischio per il dispositivo (me_cleaner, gpu-unlock-ada) e la tolleranza dei referti
  «20 su 20» sono testo, non categoria: non toccati qui.
- Gli errori che restano su D non hanno una causa sola (un allineatore vocale, un
  gestore di volumi cifrati, un modello di cartoni animati, un gestore di bot di
  gioco). Per scendere sotto il 2 % servono revisione a mano o una regola «non classificare
  se la differenza fra le prime due categorie è piccola», cioè schede lasciate fuori dal feed.
