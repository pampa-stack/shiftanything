# Prove per le coppie SH*FTER e le funzioni nuove (#85)

Prova del 29 novembre 2026 su VPS2 (Ubuntu 24.04 x86_64). «Prima» = commit `0701ff25` (ramo `f/pro-371-next-verification` dopo la #97).

## File

- `evidenze.json`: una riga per cella (profilo, app, funzione), 1.072 in tutto. `supported`, `partial`, `unsupported` hanno pagina ufficiale dell'app, frase alla lettera, versione, data, impronta SHA-256 della pagina e chi l'ha letta (`haiku+sonnet`, con `second_source` e `second_quote` del secondo lettore). `unverified` («non trovata») ha le pagine ufficiali lette (`pages_read`, `page_sha256`), nessuna frase, e `read_by` = `doppio-lettore` (i due lettori non hanno concordato su una prova) o `script-prefiltro` (nessuna parola della funzione in nessuna pagina letta).
- `log-disaccordi.jsonl`: le celle dove un lettore ha dato una prova e l'altro no o uno stato diverso (109 righe; diventano «non trovata»). Le due letture complete stanno nelle risposte dei lettori, non nel repo.
- `coperture-cambiate.md`: le coperture mostrate nell'app che cambiano, una per una, con il motivo.
- `report-controlla-evidenze.json`: esito di `tools/verifica_fonti_funzioni.py controlla` sulle righe (riscarica le pagine e cerca la frase; una «non trovata» è `letta` se ogni sua pagina si riscarica con oltre 400 caratteri): 1.072 righe, 1.072 `letta`, 0 `frase-assente`. Al primo giro 23 righe erano `non-leggibile` per HTTP 503 e pagine non scaricate (GitHub sotto carico): ritentate, tutte `letta` (campo `nota`).

## Come si rifà

`python3 tools/prove_coppie.py mancanti | dossier | consenso | applica | conta` (vedi `docs/aggiornare-catalogo-shifter.md`). I lettori sono due sotto-agenti Claude in sola lettura (Haiku 5.5 e Sonnet 5.5) che leggono un dossier per app e rispondono in JSON; lo script scarta ogni riga la cui frase non si ritrova alla lettera nella pagina.

## Limiti dichiarati

- Una «non trovata» non dice che l'app non abbia la funzione: dice che le pagine ufficiali che lo script ha scaricato (README, sito, documentazione già citata dalla scheda e fino a 10 collegamenti della stessa documentazione) non lo dicono in modo chiaro. Per 33 app le celle che facevano calare coperture già mostrate sono state riviste con fino a 30 collegamenti (5 prove nuove su 61 celle).
- Il prefiltro a parole chiave manda «non trovata» senza lettore le celle senza nessuna parola della funzione nelle pagine (73 celle).
- Due lettori della stessa famiglia (Claude) e nessuna revisione di un'altra famiglia: Codex non risponde fino al 3 dicembre.
- Testo nascosto con CSS conta come visibile; DNS rebinding e User-Agent di curl su 403 sono quelli dello script della #97.
