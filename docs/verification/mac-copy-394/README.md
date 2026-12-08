# La copia delle app Mac conserva la firma — #394

OpenRA e Jellyfin superano la verifica sul DMG ufficiale, ma la copia senza attributi estesi perde firme annidate su file DLL. Il launcher rifiuta l’installazione prima dell’apertura. Le ricevute testuali sono nella PR #330; nessun sorgente delle app è stato letto e nessuna immagine Mac viene raccolta.

Correzione in preparazione: conservare attributi estesi e resource fork durante ogni copia del bundle, mantenendo la verifica profonda e stretta della firma, il Team ID, Gatekeeper e la sostituzione atomica solo dopo i controlli. La validità non deve dipendere da un elenco di nomi di app.

Verifica richiesta: fixture nostra con firma ad hoc annidata in attributi estesi e resource fork, regressione rossa con la copia attuale e verde dopo il fix. La firma ad hoc serve soltanto alla fixture, non autorizza installazioni prodotto. Seguono copie dei bundle ufficiali con `codesign --verify --deep --strict`; i nuovi cicli completi OpenRA e Jellyfin restano separati in #330.

Stato: bozza; nessuna correzione o verifica nuova dichiarata da questo commit.
