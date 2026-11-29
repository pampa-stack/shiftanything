# Prove per le coppie SH*FTER e le funzioni nuove (#85)

Prova del 29 novembre 2026 su VPS2 (Ubuntu 24.04 x86_64). «Prima» = commit `0701ff25` (ramo `f/pro-371-next-verification` dopo la #97).

## File

- `evidenze.json`: una riga per cella (profilo, app, funzione), 1.072 in tutto: **251 `supported`, 74 `partial`, 3 `unsupported`, 744 «non trovata»**. Le prove hanno pagina ufficiale dell'app, frase alla lettera, versione, data, impronta SHA-256 della pagina e chi l'ha letta: `haiku+sonnet` (255: i due lettori concordano; `second_source` e `second_quote` sono quelli del secondo) o `proposta-di-un-lettore+verifica` (73: un lettore ha proposto la prova, l'altro no, e il terzo lettore severo ha confermato la frase). `unverified` («non trovata») ha le pagine ufficiali lette (`pages_read`, `page_sha256`), nessuna frase, e `read_by` = `doppio-lettore` (655: nessuna prova su cui i lettori concordino o che il terzo lettore confermi), `script-prefiltro` (73: nessuna parola della funzione in nessuna pagina letta) o `...+verifica` (16: prova ritirata dal terzo lettore o da una revisione, con `ritirata` che dice stato e frase di prima).
- `log-disaccordi.jsonl`: le celle dove un lettore ha dato una prova e l'altro no o uno stato diverso (110 righe; 74 delle proposte sono state confermate dal terzo lettore, 1 poi ritirata; le altre restano «non trovata»). `log-ritirate.jsonl`: le 16 prove ritirate (15 dal terzo lettore sulle prove concordate, 1 dopo la terza revisione indipendente). Le letture complete dei lettori stanno nelle loro risposte, non nel repo.
- `coperture-cambiate.md`: le coperture mostrate nell'app che cambiano, una per una, con il motivo.
- `report-controlla-evidenze.json`: esito di `tools/verifica_fonti_funzioni.py controlla` sulle righe (riscarica le pagine e cerca la frase; una «non trovata» è `letta` se ogni sua pagina si riscarica con oltre 400 caratteri): 1.072 righe, 1.072 `letta`, 0 `frase-assente`. Al primo giro 39 righe erano `non-leggibile` per HTTP 503 e pagine non scaricate (GitHub e altri siti sotto carico): ritentate, tutte `letta` (campo `nota`). Il controllo è stato fatto prima del ritiro dell'ultima riga (VLC / registrazione schermo), che non cambia le altre.

## Come si rifà

`python3 tools/prove_coppie.py mancanti | dossier | consenso | prepara-verifica | applica-verifica | applica | conta` (vedi `docs/aggiornare-catalogo-shifter.md`). I lettori sono sotto-agenti Claude in sola lettura (Haiku 5.5 e Sonnet 5.5) che leggono un dossier per app e rispondono in JSON; lo script scarta ogni riga la cui frase non si ritrova alla lettera nella pagina. Dopo una prima revisione indipendente (3 righe su 40 non reggevano) un **terzo lettore** (Sonnet 5.5, severo) ha riletto tutte le 270 prove su cui i due lettori concordavano, vedendo solo la definizione della funzione e la frase: 15 ritirate (diventano «non trovata»), 63 note del modello sostituite dalla frase della pagina. Una seconda revisione ha trovato che i falsi «non trovata» stavano nelle celle dove un lettore aveva proposto una prova e l'altro no: lo stesso terzo lettore ha riletto le 99 proposte valide (frase nella pagina, parola della funzione, almeno 5 parole) e ne ha confermate 74; una terza revisione indipendente ne ha fatta ritirare una. Le pagine di agenti di terzi (`official: false` nella scheda) non contano come pagine ufficiali.

## Limiti dichiarati

- Una «non trovata» non dice che l'app non abbia la funzione: dice che le pagine ufficiali che lo script ha scaricato (README, sito, documentazione già citata dalla scheda e fino a 10 collegamenti della stessa documentazione) non lo dicono in modo chiaro. Per 33 app le celle che facevano calare coperture già mostrate sono state riviste con fino a 30 collegamenti (5 prove nuove su 61 celle).
- Il prefiltro a parole chiave manda «non trovata» senza lettore le celle senza nessuna parola della funzione nelle pagine (73 celle).
- Due lettori della stessa famiglia (Claude) e nessuna revisione di un'altra famiglia: Codex non risponde fino al 3 dicembre.
- Testo nascosto con CSS conta come visibile; DNS rebinding e User-Agent di curl su 403 sono quelli dello script della #97.
