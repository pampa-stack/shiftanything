# Spec: la classifica dei Kit leggibile dagli agenti (#26)

## Cosa

Un tool MCP di sola lettura, `kit_rankings`, che dà a un agente la stessa classifica che la finestra
mostra nella pagina Kit → Classifica: la scheda «Alternative libere confermate» (una riga per
software a pagamento, con il numero di alternative confermate e le app) e i tre sondaggi pubblicati
(Design · Italia, Architettura · AIBD, Aziende · spesa rilevata).

## Criteri di finito

1. Il numero e l'ordine di ogni riga vengono da `Dataset::confirmed_alternatives` (core). Nessuna
   seconda classifica in Python o altrove.
2. La finestra disegna la scheda e i sondaggi dallo stesso rapporto del core (`classifica::report`).
3. Il tool legge `classifica.json`, generato dal core (`cargo run -p artcraft-launcher-core --example classifica`).
   Un test del core fallisce se il file non è quello che il core calcola adesso.
4. Un test della finestra legge i nomi accessibili sullo schermo e fallisce se numeri o ordine
   differiscono dal file che il tool serve.
5. `tools/verify_mcp.py` chiama il tool vero sul trasporto stdio e confronta con il file.
6. Il risultato dice, per ogni classifica, se è `computed` (scheda generata dal core) o `published` (sondaggio esterno copiato dai dati curati).
7. Il tool è di sola lettura (`readOnlyHint`), non scrive nulla, non prende percorsi né URL.
8. Prova dal vivo: output della chiamata vera nella PR.

## Cosa non cambia

Nessuna evidenza, nessun profilo, nessun numero della classifica. Nessuna nuova dipendenza.
La classifica conta alternative documentate: non misura popolarità né qualità (frase nel risultato).
