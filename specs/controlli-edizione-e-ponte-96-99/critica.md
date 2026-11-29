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
