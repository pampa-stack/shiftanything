# Wasabi Wallet — Linux x64, 2.8.4 → 2.8.5

Il backend nativo ha installato l'AppImage [2.8.4](https://github.com/WalletWasabi/WalletWasabi/releases/tag/v2.8.4), l'ha aperta, aggiornata alla [2.8.5](https://github.com/WalletWasabi/WalletWasabi/releases/tag/v2.8.5), riaperta e rimossa in Ubuntu 24.04 x64. Ricevuta, `sha256sum` di un download separato e digest GitHub coincidono (`DIGESTS` in [ciclo.txt](ciclo.txt)). La sonda è il commit `a30189e4` (stesso albero della ricetta), SHA-256 dell'eseguibile nel log.

Dati sintetici: [SHA-256 prima](dati-sintetici-sha256.txt) e dopo apertura, aggiornamento, seconda apertura e rimozione sono identici (righe `DATA`). Finestra «Wasabi Wallet», schermata di benvenuto, letta prima del commit: [prima](previous.png) · [dopo](current.png). Lo sfondo è animato, perciò il log segna `NOT_STABLE` (nessuna serie di catture identiche) ma ogni cattura non è vuota.

Il 30 novembre la stessa app risultava «cattura vuota»: era la conversione delle catture XWD a 32 bit (#311, corretta in #319), non l'app. Nessuna rete all'apertura, nessun portafoglio creato, nessun servizio provato. Nessun sorgente dell'app letto.
