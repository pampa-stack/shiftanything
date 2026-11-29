# Prove per le coppie e le funzioni nuove di SH*FTER (#85)

Partenza (commit `0701ff25`, ramo base `f/pro-371-next-verification`, dopo la #97): 118 profili SH*FTER, 489 funzioni,
371 coppie profilo+app, 1.587 celle (coppia × funzione del profilo). Hanno una prova 515 celle (`supported`, `partial` o `unsupported`; le 3 `unverified` con nota restano tra quelle da coprire). **Mancano 1.072 celle in 246 app e 117 profili**; 133 coppie
non hanno nessuna prova e 277 funzioni su 489 non hanno prova per nessuna app (restano «non verificate» per tutte).
I numeri si ricalcolano con `tools/prove_coppie.py conta` (vedi piano), non a mano.

## Cosa si consegna

1. Ogni cella ha **una riga di prova** in `docs/verification/prove-shifter-85/evidenze.json`:
   - `supported`, `partial`, `unsupported`: pagina ufficiale dell'app, frase copiata alla lettera, versione, data di lettura;
   - `unverified` («non trovata»): le pagine ufficiali dell'app lette, la data, e nessuna frase (la pagina non dice niente
     sulla funzione). Non è una prova che la funzione manchi: la copertura resta com'è.
2. `unsupported` solo se la pagina lo scrive alla lettera (non supportato, non disponibile, in programma ma non ancora
   rilasciato). «Non l'ho trovata» non è mai `unsupported`. Nessuna evidenza dedotta dal nome, dalla categoria o da un'altra app.
3. Le righe entrano nelle schede con `funzioni_catalogo.py assorbi` e i tre file letti dal programma (SH*FTER, Trova app,
   Kit) si rigenerano con `funzioni_catalogo.py genera`; la classifica con `cargo run -p artcraft-launcher-core --example classifica`.
   Nessun file generato si tocca a mano.
4. La PR riporta i numeri prima e dopo (coppie senza prova, celle senza prova, funzioni non verificate per tutte le app)
   e l'elenco delle coperture già mostrate che cambiano, con il motivo.

## Criteri di finito

1. Nessuna coppia di SH*FTER senza righe: ogni coppia ha, per ogni funzione del suo profilo, una riga di prova o «non trovata»
   (`prove_coppie.py conta` dà 0 celle scoperte, test che lo ripete).
2. Ogni riga `supported`/`partial`/`unsupported` ha la frase trovata alla lettera nel testo visibile della pagina riscaricata
   (`tools/verifica_fonti_funzioni.py controlla --fonti ...evidenze.json`: 0 `frase-assente`; le pagine che lo script non può
   leggere sono elencate a parte e riletture da un secondo lettore, come nella #97). Ogni riga `unverified` ha almeno una pagina
   letta (testo visibile oltre 400 caratteri) il cui indirizzo è nel file.
3. Le pagine sono ufficiali dell'app: stesso proprietario della repo o stesso sito della scheda (`repo`, `website`, `agent[].source`,
   fonti già citate nella scheda, Flathub dell'app). Mai blog, recensioni, pagine di confronto di terzi.
4. Il confronto con la base mostra: nessuna prova esistente cambiata (le 515 + 3 restano), coppie e profili invariati, Kit e
   Trova app cambiano solo come le regole del catalogo impongono (elencato), classifica rigenerata, `catalogo_remoto.py check` verde.
5. Le coperture mostrate nell'app con la selezione di default (`Profile::default_selection`) prima e dopo: ogni cambio è
   elencato con il motivo (una funzione nuova riceve la sua prima prova e passa da non spuntata a spuntata; un'app senza prove
   ne riceve e compare nel comando; ecc.).
6. Test verdi (fmt, clippy `-D warnings`, `cargo test --no-fail-fast` di core e crate toccati, test Python e node, `tools/verify_mcp.py`),
   con i fallimenti che c'erano già elencati a parte. Rigenerati tutti i generatori dopo aver unito di nuovo il ramo base.
7. Revisione di Claude in sessione nuova, sola lettura (eccezione di Pampa del 23 nov), con ricontrollo a campione di almeno
   20 fonti, incollata come commento nella PR.

## Fuori scopo

Nuovi profili, nuove funzioni, nuove app; `agent` e `release` delle schede; i 379 prodotti senza profilo; le evidenze della sentinella
(`aggiorna_release.py`). Se per una cella la pagina ufficiale non esiste (app senza documentazione), la riga è `unverified` con la repo letta.
