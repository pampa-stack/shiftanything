# Critica del piano (#14)

Fase 4/9, 29 novembre 2026.

**Modello vero usato:** Claude Sonnet 5.5 (`claude-sonnet-5-5`), agent `Plan` in una sessione nuova, sola lettura. Codex è senza quota fino al 3 dicembre 2026: manca la critica di un'altra famiglia (eccezione di Pampa del 23 novembre).

Premessa della critica, che condivido: chi gira con lo stesso utente può già scrivere `request.json` nella cartella del ponte (0700). La chiave difende da altri utenti del sistema e dai browser; l'approvazione nella finestra resta l'ultima difesa.

Esito: 3 High, 7 Medium, 8 Low.

| Punto | Verifica | Cosa cambia |
|---|---|---|
| H1 · il segreto in base64url contiene `_`, separatore della chiave | vero sulla specifica | Segreto in esadecimale (64 caratteri): niente `_` possibile. Il codice lo controlla in `parse` |
| H2 · il portachiavi letto durante una richiesta può aprire un avviso del sistema e bloccare il server; i comandi sincroni di Tauri girano sul filo principale | vero | Le chiavi elencate si caricano nel portachiavi una volta, all'accensione, fuori dal filo principale; una richiesta legge solo la memoria. Comandi Tauri `async` con `spawn_blocking` |
| H3 · i test di Host e Origin passerebbero anche senza il controllo (senza chiave valida rispondono 401 comunque); `take_request_in` non è pubblica | vero | I test mandano una chiave valida e vogliono esattamente 421 e 403. `take_request_in` diventa pubblica. Il test «nessun header CORS» resta solo come guardia, non come prova |
| M1 · profili diversi condividono servizio e porta | in parte | Una chiave vale solo se è nell'elenco del suo profilo, quindi una chiave di un profilo non apre un altro. Porta unica: il profilo isolato si prova da solo sulla macchina |
| M2 · tante richieste rifiutate cancellano il registro delle azioni con la rotazione | vero | Due file: `audit.jsonl` solo per richieste con chiave valida, `refused.jsonl` per i rifiuti senza chiave. Un'inondazione dal browser ruota solo il secondo |
| M3 · porta occupata da un altro processo che raccoglie le chiavi; `SO_EXCLUSIVEADDRUSE` su Windows | vero come rischio, fuori portata come codice | Scritto in `docs/local-api.md`: mandare la chiave solo con l'app aperta e l'API accesa. Su Windows un altro utente non può prendere la porta (sicurezza dei socket da Vista); lo stesso utente può già scrivere il ponte |
| M4 · porta occupata al riavvio dell'app salverebbe «spenta» per sempre | vero | Un errore di avvio non cambia l'impostazione: si mostra e si riprova a ogni lettura dello stato. Prima del riavvio il server si ferma |
| M5 · la finestra di approvazione non dice chi chiede | vero | Fuori da questo lavoro (cambierebbe il ponte dell'MCP). Il registro lega `request_id` all'id della chiave e le Impostazioni lo mostrano |
| M6 · quale portachiavi usa Linux con la feature `v1` | verificato in `keyring` 4.2.0 `src/v1.rs`: `zbus_secret_service_keyring_store` | Errore del portachiavi mostrato come «portachiavi non disponibile» |
| M7 · revoca con portachiavi bloccato | vero | La revoca toglie prima dalla memoria e dall'elenco, poi dal portachiavi: la chiave smette di valere anche se il portachiavi non risponde, e l'errore si mostra |
| Low · tempo massimo sugli header, tetto di connessioni | vero | `header_read_timeout` 10 s e massimo 32 connessioni insieme |
| Low · `Host` maiuscolo | vero | confronto senza maiuscole |
| Low · `/v1/requests/<id>:app` legge esiti di altre richieste | vero | l'id accetta solo lettere, cifre e `-` |
| Low · registro con il percorso grezzo | in parte | Il percorso si registra senza query e con i pezzi a forma di chiave tolti |
| Low · segreto stampabile con `{:?}` | verificato: nessun tipo con il segreto ha `Debug` | nessun cambio |
| Low · chiave nella cronologia della shell | vero | gli esempi usano una variabile d'ambiente |
| Low · `cancel` con il solo permesso `install` | accettato | scritto nella documentazione |
| Low · salvare solo l'hash del segreto | rifiutato | il mandato chiede che la chiave si veda nel portachiavi |
