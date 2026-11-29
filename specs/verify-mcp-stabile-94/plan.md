# Piano: `verify_mcp.py` stabile sotto carico (#94)

Spec: `spec.md` in questa cartella.

## Pezzi

| File | Cosa |
|---|---|
| `tools/verify_mcp.py` | La fase del ponte e quella del pacchetto diventano due funzioni (`bridge_checks`, `packaged_checks`), nello stesso punto del file e con le stesse righe. Nella fase del ponte, `call` ripubblica lo stato (`publish()`) subito prima di ogni chiamata, come fa il launcher vero, e rifà la chiamata (al massimo 3 volte) solo se la risposta è `launcher_unavailable_or_stale`. `params` si copia invece di modificarsi sul posto. Nessuna asserzione cambia. |
| `tools/tests/test_verify_mcp_ponte.py` | Due prove con il server vero su stdio, con un `fsync` fermo per 11 s: (a) la fase del ponte passa con il primo `fsync` e la prima `replace` fermi; (b) lo stato non ripubblicato, dopo la fermata, è «vecchio». Saltano con un messaggio se `mcp` non è installato (nell'immagine dei controlli non c'è: sta solo nel venv del passo `verifica-mcp`). |
| `docs/controlli-pr.md` | La riga «da aprire a parte» diventa la causa e la correzione. |

## Ordine

1. Test (a) rosso sul codice di oggi (fermata di 11 s).
2. Correzione, test verdi.
3. 20 prove in fila e 20 con 4 copie, nel contenitore.
4. Revisione, PR.

## Ritorno indietro

Solo file di prova e di documentazione: `git revert` della PR.
