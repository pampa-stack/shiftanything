# Spec: `verify_mcp.py` stabile sotto carico (#94)

## Cosa

`tools/verify_mcp.py` passa 1 volta su 5 nel contenitore dei controlli delle PR (#86) e fallisce uguale sul ramo base.
Si trova la causa e si corregge, senza togliere controlli e senza alzare tempi.

## Pezzo → repo che lo fa già

| Pezzo | Repo | Stelle · ultimo commit · licenza | Dove |
|---|---|---|---|
| Client e server MCP su stdio | modelcontextprotocol/python-sdk (`mcp==1.30.0`, già fissato) | 25.003 · 17 nov 2026 · MIT | già nelle intestazioni di `verify_mcp.py` e `mcp_catalogo.py` |
| Contenitore e giro dei controlli | `tools/controlli_pr.py`, `deploy/controlli-pr/Dockerfile` (#86) | nostri | immagine `shiftanything-controlli-pr:latest` già costruita |
| Prova con `unittest` | libreria standard | — | `tools/tests/` |

Niente da rifare: la correzione è nel controllo.

## Causa (misurata il 29 nov 2026 su VPS2)

1. Il server (`tools/mcp_catalogo.py`, `request_action`) scrive `request.json` con `fsync` prima del `link()`.
2. La cartella di prova sta sul disco dati di VPS2 (`/dev/sdb`, ext4, 100 % di utilizzo, carico 15,7 su 8 CPU: le altre build). Un `fsync` di 100 byte lì dà mediana 44 ms e massimo 15,6 s su 100 prove; su `/tmp` del contenitore (tmpfs) 0 ms.
3. Il server dichiara «vecchio» uno stato più vecchio di 10 s (`snapshot()`), contato dal momento in cui `verify_mcp.py` lo ha scritto (`publish()`), una volta sola per gruppo di chiamate.
4. Misura: una chiamata `request_action update_all` ha impiegato 18,8 s (le altre 0,02-0,05 s); la chiamata dopo ha trovato lo stato vecchio di 19,5 s e ha risposto `launcher_unavailable_or_stale` al posto di `approval_queue_busy`. Gli altri errori visti (`request.json` non trovato) sono la stessa risposta letta altrove.

Non sono porte (stdio, nessuna porta), non è l'avvio del server (1ª fase 0,02 s a chiamata) e non è la memoria (8 GB, nessun OOM).

## Criteri di finito

1. `verify_mcp.py` passa 20 volte su 20 di fila nel contenitore dei controlli, comando e esito nella PR.
2. Passa 20 su 20 con almeno 4 copie in parallelo (stessi limiti del giro: 4 CPU, 8 GB, senza rete).
3. Nessun controllo tolto o indebolito: stesse asserzioni, stessi tempi del server (10 s di «vecchio» resta).
4. Un test fallisce senza la correzione: il server con il primo `fsync` (dentro una chiamata) e la prima `replace` di `client.json` (fra la scrittura dello stato e la lettura) fermi per 11 s ciascuno non deve far fallire la fase del ponte. Vale anche per la sola ripubblicazione senza ritentativo: la `replace` ferma la prima chiamata.
5. Un secondo test prova la premessa: dopo la fermata di un `fsync`, lo stato non ripubblicato è davvero «vecchio» (così, se il server cambia soglia, il primo test non passa a vuoto).
6. La causa è scritta nella PR e in `docs/controlli-pr.md` (che oggi dice «da aprire a parte»).

## Cosa non cambia

Il server MCP (`fsync` compreso: evita un `request.json` troncato dopo un arresto brusco), la soglia di 10 s, i controlli,
`tools/controlli_pr.py`, l'immagine Docker. Nessuna dipendenza nuova.

## La correzione

Nella fase del ponte, `call` ripubblica lo stato prima di ogni chiamata (come il launcher vero, che lo ripubblica di continuo) e,
se il server risponde `launcher_unavailable_or_stale`, rifà la chiamata al massimo 3 volte. Il server controlla lo stato prima
di fare qualsiasi cosa, quindi rifare è sicuro; nessun'altra risposta si ripete e nessuna asserzione della fase si aspetta «vecchio».
La sola ripubblicazione non basta: fra la scrittura dello stato e la lettura il server fa `mkstemp` e `replace` su disco
(`mark_client`), e una fermata lì consuma i 10 s (critica, punto 1; riprodotta dal test).

## Limite dichiarato

Tre fermate di oltre 10 s di fila nella stessa chiamata farebbero ancora fallire. Il test del contenitore e le 20+20 prove dicono quanto è raro.
I due test nuovi non girano nei controlli delle PR: `test-python` non ha `mcp`, `verifica-mcp` lancia solo `verify_mcp.py`. Aggiungerli al venv del passo è un lavoro a parte (ticket).
