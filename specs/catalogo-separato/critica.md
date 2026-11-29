# Critica del piano (fase 4)

Fatta da una sessione Claude nuova, sola lettura, modello **Claude Opus 5.5** (autore del piano:
Claude Sonnet 5.5; Codex senza quota fino al 3 dic). 14 punti. Cosa ne ho fatto:

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 1 | Alta | L'elenco decide `installable` (`session.rs:300`): con la chiave rubata si abilitano ricette mai provate | Accettato in parte: il file può ancora aggiungere (è lo scopo scelto da Pampa), ma solo id con ricetta compilata, e restano i controlli di asset, checksum e firma del produttore. Rischio scritto in chiaro nella spec. |
| 2 | Alta | Le schede possono cambiare campi oltre `id/name/repo/distribution` (`delivery`, `platform_support`, `logo`, catture da GitHub) | Risolto togliendo le schede dal file. |
| 3 | Alta | Le schede remote non si vedono (HTML scritto a build time) e un `website` nuovo rompe i link | Accettato: **le schede escono dal file v1**. Differenza dal mandato («schede + piattaforme verificate»): motivata, da confermare. |
| 4 | Media | `curated::apps()` è un `OnceLock` usato ovunque | Non serve più: niente schede remote, niente override. |
| 5 | Media | `catalog_snapshot` restituisce il JSON grezzo | Idem: invariato. |
| 6 | Media | «Stessa sequence, byte diversi» non verificabile contro l'incorporato | Accettato: `catalog-edition.json` porta lo sha256 del file di quella sequenza. |
| 7 | Media | Due file e 3 s sono stretti; JSON nuovo con firma vecchia | Accettato: un solo file (firma + JSON), una richiesta, agente con tempo globale di 3 s. |
| 8 | Media | Niente freschezza (freeze) | Accettato in parte: avviso «vecchio di N giorni» oltre 30; scadenza firmata rimandata (scritto nella spec). |
| 9 | Media | `format` 2 blocca le app vecchie | Accettato: campi sconosciuti ignorati, file con versione nel nome (`-v1`). |
| 10 | Media | La feature di prova può finire in produzione | Accettato: `compile_error!` in build di rilascio + test. |
| 11 | Bassa | Memoria non limitata con `Value` | Accettato: strutture tipizzate, tetti su sistemi/architetture/id/lunghezza. |
| 12 | Bassa | `counts` non protegge; la soglia vive nella cache | Accettato: scritto nella spec. |
| 13 | Bassa | Date con `jiff` | Accettato. |
| 14 | Bassa | Repo pubblico? `cryptography` sul Pro? | Repo pubblico: verificato (`gh repo view`). `cryptography`: da installare sul Pro (`pip install cryptography`), segnalato nella documentazione. |
