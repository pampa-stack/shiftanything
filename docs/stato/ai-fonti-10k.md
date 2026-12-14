# Fonti gratuite per la scheda AI: scoperta del 13 dic 2026 (PR 8, #578)

Comando: `python3 tools/ai_fonti.py scopri --out candidati.jsonl --ripresa ripresa.json` (3 ore con le pause; ricerca GitHub 30 richieste al minuto, GraphQL a lotti da 60).
Soglie di questa scoperta: almeno 100 stelle, ultimo commit dal 13 giu 2026, né archiviato né fork (ai.json resta a oltre 1.000 stelle e tetto 500 fino alla PR 7).

## Risultato: 49.873 candidati, 0 doppioni

| Fonte | Voci | Trovate solo qui | mcp | skill | repo |
|---|---|---|---|---|---|
| GitHub per topic (40 topic) | 14.064 | 12.605 | 3.911 | 2.003 | 8.150 |
| Registro MCP ufficiale | 36.180 | 35.273 | 36.155 | 25 | 0 |
| Liste awesome (12 liste, 6.606 link unici) | 1.115 | 194 | 662 | 257 | 196 |
| Hugging Face (Space `mcp-server`, 10+ like) | 304 | 304 | 304 | 0 | 0 |
| **Totale senza doppioni** | **49.873** | | 39.610 | 2.051 | 8.212 |

- 14.492 voci hanno un repo GitHub con stelle e data verificate (la base che porta oltre 10.000 anche senza il registro); 35.077 del registro e i 304 Space non hanno repo GitHub e quindi nessun filtro di stelle: la PR 7 decide se entrano.
- 1.497 voci stanno in più di una fonte e restano una sola. 215 sono segnalate «da rivedere» (parole come watermark, captcha, bypass, jailbreak): non sono escluse, le decide una persona.
- Il registro MCP ha 90.053 server attivi (ultima versione) e 1.337 non attivi; 54.975 dichiarano un repo GitHub.
- Prova a campione: 5 repo su 5 estratti a caso coincidono con GitHub dal vivo (stelle, ultimo commit, non archiviato, non fork).
- Non fatto qui: testi delle schede (restano nostri, in PR 7), conferma del tipo dai file del repo (il tipo è una stima da topic e nome), installazione.

## Come si ripete

Le chiavi sono uniche per costruzione: `owner/repo` minuscolo col nome canonico di GitHub, `registro:<nome>`, `hf:spaces/<owner>/<nome>`. `conta` ricalcola i numeri da un file di candidati e dà i doppioni (lista vuota = nessuno).
