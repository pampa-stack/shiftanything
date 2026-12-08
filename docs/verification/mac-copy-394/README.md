# La copia delle app Mac conserva la firma — #394

OpenRA e Jellyfin superano la verifica sul DMG ufficiale, ma la copia senza attributi estesi perde firme annidate su file DLL. Il launcher rifiuta l’installazione prima dell’apertura. Le ricevute testuali sono nella PR #330; nessun sorgente delle app è stato letto e nessuna immagine Mac viene raccolta.

Correzione: conservare attributi estesi e resource fork durante ogni copia del bundle, mantenendo la verifica profonda e stretta della firma, il Team ID, Gatekeeper e la sostituzione atomica solo dopo i controlli. La validità non deve dipendere da un elenco di nomi di app.

Verifica sull’Air: due fixture nostre, firma ad hoc annidata negli attributi estesi e conservazione separata del resource fork. Entrambe falliscono con la copia originale ([rosso](copy-red.txt)) e passano con il fix ([verde](copy-green.txt)). Il bundle originale passa `codesign --verify --deep --strict`; la copia originale perde la firma della DLL, quella corretta la conserva. Una modifica successiva al payload invalida ancora la firma. Il fork viene conservato, ma il bundle volutamente non valido resta rifiutato dal controllo firma. La firma ad hoc serve soltanto alla fixture, non autorizza installazioni prodotto. Seguono copie dei bundle ufficiali con `codesign --verify --deep --strict`; i nuovi cicli completi OpenRA e Jellyfin restano separati in #330.

Le due vecchie prove sui selettori FreeCAD e DMG revisionati sono sostituite dalle due regressioni che eseguono la copia reale: la nuova policy conserva gli attributi per tutte le app, quindi le negazioni basate sui vecchi nomi non descrivono più il comportamento. Restano i test completi sui controlli di integrità, Team ID, notarizzazione e mancata sostituzione di una copia precedente quando la verifica fallisce.

fmt e clippy native all-targets con `-D warnings` verdi. Suite native completa:727 unitari+18 integrazione+3 esempio verdi,8ignored preesistenti. Nessuna app terza avviata dai test sintetici. Stato: bozza in attesa della copia ufficiale OpenRA/Jellyfin e delle verifiche finali prima di pronta.
