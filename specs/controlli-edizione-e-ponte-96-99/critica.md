# Critica del piano (fase 4)

Data: 29 novembre 2026. Piano criticato: `plan.md` della prima stesura.

## Chi ha criticato

- **Claude, sessione nuova in sola lettura** (agente `Plan`, famiglia Claude, eccezione di Pampa del 23 novembre). Ha letto spec, piano, `controlli_pr.py`, i test e la documentazione.
- **Codex**: non consultato, la guardia BIL-488 blocca `codex exec` fino al 3 dicembre 2026. La critica di un'altra famiglia resta da fare dopo quella data, prima dell'unione.

## Cosa hanno trovato e cosa ho fatto

| # | Problema | Gravità | Decisione |
|---|---|---|---|
| 1 | Il ricontrollo ripetuto accumula `pending` e `decide` può dare «troppi tentativi» a un risultato buono | alta | **Accolto.** Mai `pending` sul riassunto; ricontrollo solo se il riassunto è `success`/`failure`; `decide` non cambia. |
| 2 | Un ricontrollo che fallisce si ripete a ogni giro | alta | **Accolto.** Il segno `unione con <punta>:` sta in tutti gli stati; `error` ritentato al massimo 3 volte per punta; le PR nuove vengono prima. |
| 3 | Nel ricontrollo non c'è cartella estratta; `Cargo.lock` unito non controllato; cartella `unione` non cancellata | alta | **Accolto.** Si estrae sempre un albero nuovo (anche quando coincide con la testa: i passi sulla testa possono averlo cambiato), `inspect_tree` anche sull'unione, `unione-<n>` nel `finally`. |
| 4 | Nomi di ramo passati a `git merge-tree` | alta | **Accolto.** Solo SHA da 40 caratteri esadecimali (testa, punta, albero); la punta si legge una volta. |
| 5 | `target/head` condiviso con le altre PR | media | **Respinto, scritto.** Il codice della stessa PR gira già lì nei passi sulla testa; un `target` a parte costerebbe a freddo 2 min 52 s di `core` a ogni PR (misurato). Stesso livello di fiducia di prima. |
| 6 | Test saltati che diventano verdi per il confronto col ramo base | media | **Accolto.** Il salto è un motivo senza confronto (`SENZA-CONFRONTO`), mai righe-chiave. Conteggio con `result.skipped`, non con la stringa. |
| 6b | Una PR che cancella `test_verify_mcp_ponte.py` resta verde | media | **Respinto, scritto in documentazione.** Il passo gira nel contenitore senza `.git`; si vede nel diff e la regola 31 di `AGENTS.md` lo vieta. |
| 7 | `unittest` senza test esce 5; file assenti su un ramo base vecchio | media | **Accolto.** Ogni comando dell'edizione gira solo se il suo file c'è. Filtro cargo: serve almeno una riga con `N passed`, N > 0 (la regex lo richiede riga per riga). Il nome del test della #88 non è richiesto: un rinominato darebbe un rosso per niente. `cryptography` assente: scritto. |
| 8 | Una base rossa rende rosse tutte le PR; un ricontrollo per PR a ogni mossa del ramo base | media | **Accolto in parte.** Il rosso su base rossa è voluto (scritto). Rifare solo se il diff tocca certi percorsi: non fatto, costo scritto nei limiti (si misura dal vivo). |
| 9 | Riassunto ricalcolato dagli status | media | **Accolto.** Ultimo status per contesto, solo se tutti i passi sono finiti; log dell'edizione a parte, link del riassunto invariato. |
| 10 | `judge` per i passi sull'unione; conflitti senza nomi | bassa | **Accolto.** Motivo senza confronto; `--name-only` per i file in conflitto. |
| 11 | `refs/pull/N/merge` di GitHub come alternativa | bassa | **Scartato:** si aggiorna in ritardo e non dice la punta usata. |

## Revisione del codice (fase 7)

Claude, sessione nuova in sola lettura, sul codice finito. Nessun problema grave. 10 punti, 9 accolti:

| # | Problema | Decisione |
|---|---|---|
| 1 | Ricontrollo: se un altro passo è `error` il riassunto non si ricalcola e resta un rosso falso | **Accolto.** Il riassunto si ricalcola anche con passi in `error`. |
| 2 | Un guasto di `base_tip` dopo 40 minuti di passi manda tutto in `error` e svuota `target/head` | **Accolto.** Solo l'edizione va in `error`; i risultati sulla testa si pubblicano. |
| 3 | Eccezione nel ricontrollo: nessuno status, tentativi non contati, `target/head` svuotato | **Accolto.** Scrive `error` con la punta, conta come tentativo, nessuno svuotamento. |
| 4 | Test «le PR nuove vanno prima» non lo provava | **Accolto.** Riscritto con una PR nuova vera. |
| 5 | Due PR con la stessa testa si pestano gli status | **Accolto in parte.** Status riletti prima di decidere; il caso a basi diverse resta un limite scritto. |
| 6 | `ls-remote` con un nome che finisce uguale restituisce il ramo sbagliato | **Accolto.** Si accetta solo il nome esatto. Test con un ramo `a/main`. |
| 7 | Riga morta in `edition_due`; edizione in `error` lascia il riassunto verde | **Accolto.** Riga tolta; l'edizione non eseguita rende il riassunto rosso. |
| 8 | `expectedFailure` nasconde un ponte rotto; cancellare il file del ponte toglie il controllo | **Accolto il primo**, il secondo è un limite scritto. |
| 9 | `SENZA-CONFRONTO` vale per ogni passo | **Accolto.** Solo `verifica-mcp` e `edizione`. |
| 10 | `merge-tree --write-tree` richiede git 2.38 | **Accolto.** Controllo a inizio giro (uscita 7). |

## Revisione ufficiale (fase 7, ordine della regia del 29 novembre)

**GLM 5.4** (`opencode run -m zai-coding-plan/glm-5.4`, un'altra famiglia, sola lettura, sul diff e sul file). Nessun problema grave né buco di sicurezza. 6 rilievi e 3 note sui test:

| # | Rilievo | Cosa ho fatto |
|---|---|---|
| 1 | `statuses()` legge una pagina sola (100): dopo molti ricontrolli i 9 passi escono dalla pagina e il riassunto resta verde con l'edizione rossa | **Fatto.** `--paginate` e unione delle pagine; se un passo non si legge e l'edizione è rossa il riassunto va a rosso lo stesso. Test su 2 pagine e sul riassunto con status mancanti. |
| 2 | Edizione in `error` al primo giro: riassunto `error`, la PR si rifà intera fino a 3 volte; un ricontrollo a fine giro consuma un tentativo | **Fatto.** Se l'unico `error` è l'edizione il riassunto è `failure` e l'edizione si ritenta da sola; «tempo del giro scaduto» non scrive niente. Test su entrambi. |
| 3 | Una PR che cancella `test_verify_mcp_ponte.py` ha `verifica-mcp` verde | **Non fatto, scritto** in `docs/controlli-pr.md`: il passo gira nel contenitore senza `.git`; si vede nel diff e `AGENTS.md` regola 31 lo vieta. |
| 4 | L'uscita di cargo va in un file e si stampa alla fine: su timeout o memoria il log dell'edizione è vuoto | **Fatto.** `tee`, uscita di cargo da `PIPESTATUS`. |
| 5 | I nomi dei file in conflitto con accenti escono fra virgolette e diventano `?` | **Fatto.** `merge-tree -z`. Test con `novità.txt`. |
| 6 | Un guasto di `gh` dopo `base_tip` consuma un tentativo e perde il link al log | **Non fatto:** al massimo 3 tentativi per punta limitano il danno; un guasto di `gh` è raro e il giro dopo riprova. |
| T | Test che provano meno di quanto dicono (sottostringhe dello script, uscita «saltati» scritta a mano) | **In parte.** Il comportamento vero dei due script è provato in `test_controlli_pr_passi.py` con programmi finti, e dal vivo nel contenitore (ponte: verde sul ramo sano, rosso sul rotto). |
