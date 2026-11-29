# Revisione a mano delle spiegazioni (#120, criterio 7)

Fatta il 29 nov 2026 da Claude Sonnet 5.5 (chat del lavoro), non dal modello che ha scritto i testi (Haiku 5.5). Le 5 voci sono state scelte **prima** di leggerle, con `random.Random(120).sample(range(1, 21), 5)` = posizioni 3, 7, 8, 15, 17 nell'elenco di `scegli`: **powertoys, uptime, ragflow, gpt4all, coolify**. Per ognuna si è rifatto il clone al commit della voce, si sono lette le righe citate di **ogni** affermazione (95 in tutto) e, dove la frase diceva più di quanto le righe mostrassero, anche le righe intorno (uptime `theme.js`, gpt4all `llmodel.cpp` e `server.cpp`, coolify `docker-compose.yml` e `DESIGN.md`).

Esiti: **vera** = la frase è sostenuta dalle righe; **parziale** = il fatto è vero ma la citazione da sola non lo prova, o la frase è imprecisa; **falsa** = contraddetta dal codice.

| App | Affermazioni | Vere | Parziali | False |
|---|---|---|---|---|
| powertoys | 20 | 19 | 1 | 0 |
| uptime | 19 | 19 | 0 | 0 |
| ragflow | 19 | 18 | 1 | 0 |
| gpt4all | 18 | 17 | 1 | 0 |
| coolify | 19 | 18 | 1 | 0 |
| **Totale** | **95** | **91** | **4** | **0** |

## I 4 parziali

- **powertoys, code.base 1** («scritto in C++ e carica i moduli come file separati»): vero, ma le righe citate sono `#include "pch.h"` e il nome di una DLL, che non provano «C++» da sole.
- **ragflow, code.base 3** («le parti in background hanno un proprio ciclo di avvio»): cita solo `Scheduler.Run`; frase troppo generica per una sola riga.
- **gpt4all, design.base 1** («grigi, rossi chiari, verdi e gialli»): le righe mostrano `grayRed0`, un grigio-rossastro, non un rosso chiaro.
- **coolify, code.advanced 3** («`handle` esegue i controlli prima della build»): le righe mostrano il controllo di annullamento all'inizio di `handle`; «i controlli» è una sintesi più larga.

## Cosa questo non dice

- Cinque voci su venti non provano le altre quindici: 0 affermazioni false su 95 (95% di fiducia: il tasso vero di false può arrivare fino al 3% circa con questo campione). Il controllo automatico ha già fermato le citazioni inventate; la revisione cercava le frasi che citano il file giusto e dicono la cosa sbagliata, e non ne ha trovate.
- Chi ha rivisto ha letto estratti, non l'intero repo: una frase vera nelle righe citate ma contraddetta altrove nel codice non si vedrebbe.
- Le prime tre voci (opencode, ollama, powertoys) le ha scritte un sotto-agente `researcher` con l'alias `haiku` dello strumento Agent: il campo `model` dice `claude-haiku-5-5` perché è la versione corrente di quell'alias, **non verificata** dalla risposta. Le altre 17 sono uscite da `claude -p --model claude-haiku-5-5` con soli Read, Grep, Glob.
