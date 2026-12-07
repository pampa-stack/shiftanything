# Misura di fattibilità (29 nov 2026, 15:00 UTC)

Fatta prima di scrivere il codice, fuori dalla repo, con una query GraphQL a lotti di 60 su `gh`.
Il programma di misura è una bozza di `scopri` (non committata). Dati grezzi non committati.

| Passo | Numero |
|---|---|
| Link `github.com/proprietario/repo` distinti nelle tre liste (README letti dal blob git) | 5.408 |
| Repo risolti dall'API (gli altri sono pagine, repo cancellati o rinominati) | 5.325 |
| Oltre 1.000 stelle, ultimo commit del ramo principale dal 1° giu 2026, non archiviati, non fork | **242** |
| Da quale lista: MCP / Claude Code / agenti / due liste | 136 / 75 / 30 / 1 |
| Prime 150 per stelle: soglia di stelle dell'ultima | 3.009 (la 100ª ha 6.636) |
| Prime 150: da MCP / Claude Code / agenti | 77 / 49 / 23 (più 1 in due liste) |
| Licenze nelle 242 | MIT 128, Apache-2.0 57, non dichiarata (NOASSERTION) 23, AGPL-3.0 15, nessuna 6, GPL-3.0 5, MPL-2.0 2, LGPL-2.1 1, altre 5 |
| Copyleft (GPL, LGPL, AGPL) nelle 242 / nelle prime 150 | 21 / 14 |

Conseguenze scritte nella spec: il filtro dà **più** di 150 voci (242), quindi il tetto a 150 per
stelle serve davvero; 29 voci hanno licenza non dichiarata o assente e vanno mostrate come tali
(«nessuna licenza dichiarata»), non come libere. I limiti di velocità: 5.000 punti GraphQL all'ora,
la misura ne ha usati circa 170.

Trappole trovate: l'API «raw» del README taglia a 512.000 byte (il README di punkpeye è di
1.839.594 byte); `licenseInfo` è nullo per repo senza file di licenza.
