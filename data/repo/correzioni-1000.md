# Correzione delle descrizioni delle 1.000 schede pubblicate

Dopo la segnalazione del MAIN (`Evil0ctal/Douyin_TikTok_Download_API` descritto
come «convertire il parlato in testo» ma downloader di TikTok e Douyin) le 1.000 schede di
`repo-verificati.jsonl` (PR #626) sono state ricontrollate con le regole di
classificazione di oggi (PR #642: nomi di piattaforme e parole generiche non bastano più) usando
`tools/correggi_schede_repo.py`, che confronta la categoria della scheda con la
descrizione e gli argomenti letti da GitHub (GraphQL, 13 dicembre 2026):

```sh
cd tools && python3 correggi_schede_repo.py ../data/repo/repo-verificati.jsonl \
  --nodes <pagine GraphQL> --date 2026-12-13 --out <schede corrette> --report <rapporto>
```

Una scheda cambia categoria solo se la sua categoria non ha alcun sostegno nel
testo del progetto o se la nuova è citata almeno 100 caratteri prima. Su 1.000
schede ne risultano **11 corrette** (89 mostravano una categoria diversa con le
regole di oggi, ma con un sostegno equivalente: lasciate). Il filtro «strumenti
dannosi» e quello per adulti, applicati alle stesse 1.000 schede, non escludono nessuna scheda.

| Repository | Prima | Dopo |
|---|---|---|
| `juspay/hyperswitch` | infra | ecommerce |
| `Evil0ctal/Douyin_TikTok_Download_API` | voce | video |
| `Jakeschincariol/instagram-agent-skill` | sviluppo | agenti |
| `dataelement/bisheng` | infra | agenti |
| `testcontainers/testcontainers-java` | infra | sviluppo |
| `HariSekhon/DevOps-Bash-tools` | sviluppo | infra |
| `zegl/kube-score` | sviluppo | infra |
| `iart-ai/motion-skills` | sviluppo | agenti |
| `Astro-Han/karpathy-llm-wiki` | sviluppo | agenti |
| `testcontainers/testcontainers-node` | infra | sviluppo |
| `thomseddon/traefik-forward-auth` | infra | sic |

Solo categoria, descrizione e pubblico cambiano; stelle, licenza, data e ordine restano. Il feed pubblicato va ricostruito con `tools/catalogo_repo.py` e rifirmato dal MAIN.
