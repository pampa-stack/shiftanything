# Primo lotto da ecosyste.ms (quinta corsia)

Il lotto aggiunge **228 schede Repo** al catalogo Repo, scelte da progetti che
ecosyste.ms collega a un repository GitHub. Nessuna scheda Installa: i candidati con un
pacchetto valido sono elencati in [con-pacchetto.json](con-pacchetto.json) per il lotto successivo.
`install_key_counts` non cambia: Mac 240, Linux 768, Windows 564 prima e dopo.

I metadati di ecosyste.ms sono [CC BY-SA 4.0](https://ecosyste.ms/pricing.x). Le descrizioni delle
schede sono testi originali scritti dalle regole di `tools/schede_repo.tsv` e
`tools/schede_repo_ecosistemi.tsv`; il confronto anticopia di `schede_importate.prevent_copy` è
attivo contro il README e la descrizione GitHub.

## Cosa espone ecosyste.ms

- `packages.ecosyste.ms` espone **homebrew** (le formule, non i cask), **snap** e **nixpkgs**.
  Non espone winget, scoop, chocolatey né flathub: l'importatore lo scrive nel rapporto
  (`indisponibile`) e per winget, Flathub e i cask continuano le fonti ufficiali. Scoop e
  Chocolatey non hanno una fonte propria in questo lotto.
- L'API arriva fino alla pagina 100 (10.000 righe) per ordinamento. L'importatore legge ogni
  registro in due versi (`created_at` crescente e decrescente): snap è letto per intero
  (14.158 righe), nixpkgs in parte (20.000 pacchetti su 160.024, saltando gli attributi annidati).
- `awesome.ecosyste.ms`: 14 liste di app desktop scelte per nome (`LISTE_AWESOME`), 6.087 progetti
  con repository GitHub.

## Candidati per fonte e sistema

Le colonne «Letti dopo il catalogo» contano i candidati rimasti dopo l'unione con `curated.json`.
«Con pacchetto valido» è l'esito di `controllo_automatico.py candidati` (release recente, licenza,
asset per sistema, digest) sui candidati con repository e licenza non presenti negli altri lotti
aperti. Un candidato può passare su più sistemi.

| Fonte | Letti dopo il catalogo | Con repository GitHub | Con licenza SPDX | Non in altri lotti | Con pacchetto valido | macOS arm64 | Linux x64 | Windows x64 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecosyste-awesome | 2422 | 2422 | 857 | 819 | 343 | 319 | 108 | 127 |
| ecosyste-homebrew | 8664 | 6308 | 6161 | 5953 | 1826 | 1305 | 1148 | 1389 |
| ecosyste-nixpkgs | 4317 | 2581 | 2391 | 2354 | 455 | 287 | 324 | 298 |
| ecosyste-snap | 12113 | 3103 | 2656 | 2586 | 754 | 397 | 648 | 523 |

Letti e scritti dall'importatore: 14.144 repository GitHub distinti, 12.064 con licenza.
Controllo automatico: 12.064 candidati, 3.466 con almeno un sistema che passa
(macOS arm64 2.376, Linux x64 2.286, Windows x64 2.395), 178 richieste GraphQL e 235 punti.

## Dalla fonte alla scheda

`schede_repo.py --candidati` legge i 14.414 repository dei candidati: 14.218 trovati su GitHub,
7.256 con 1.000 stelle o meno, 2.699 con licenza non ammessa, 775 archiviati o fork, 312 senza push
negli ultimi due anni. Poi esclude i repository già nel catalogo o negli altri lotti aperti
(#629, #630, #631, #634, #617, #618, #642), quelli con un pacchetto valido sul repository (360, per
l'Installa) e quelli senza una categoria riconoscibile. Restano **228**.
Il limite di 500 non è raggiunto: la regola delle 1.000 stelle del feed Repo e la tassonomia
delle descrizioni lasciano fuori il resto. Categorie: {'rete': 17, 'sviluppo': 146, 'agenti': 13, 'infra': 10, 'dati': 10, 'sic': 11, 'sistema': 17, 'ufficio': 3, 'video': 1}. Sei schede (FluidVoice, aiac, Pagekin, WeChatBridge, nv, autorestic) sono state tolte perché il lotto 3a della #642 le contiene già: le generate erano 234.

Candidati con pacchetto valido per l'Installa del prossimo lotto: 360
(macOS arm64 281, Windows x64 270, Linux x64 233).

## Verifica

[Il campione di 20](campione-verifica.json), scelto per hash dell'identità, è stato confrontato con
l'API ufficiale di GitHub: stelle sopra 1.000, licenza SPDX uguale a quella della scheda, non
archiviato, non fork, push dopo il 13 dicembre 2024. 20 su 20 coincidono. [campione.jsonl](campione.jsonl)
registra per ciascuno il confronto con l'indice ecosyste.ms.

## Rigenerazione

```sh
python3 tools/app_nuove_trending.py importa --cache CACHE --data 2026-12-13 --out CAND \
  --fonte ecosyste-awesome --fonte ecosyste-nixpkgs --fonte ecosyste-snap --fonte ecosyste-homebrew
python3 tools/schede_repo.py --date 2026-12-13 --cache CACHE_REPO --out OUT --count 500 \
  --candidati CAND/*.jsonl --escludi ALTRI_LOTTI.jsonl
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl data/repo/ecosystems-lotto-1/repo-verificati.jsonl > shift-repo-v1.json
```

`ALTRI_LOTTI.jsonl` contiene un `{"repo": ...}` per riga con i repository dei lotti aperti al
13 dicembre. I risultati dipendono dallo stato di GitHub e di ecosyste.ms in quel giorno.
