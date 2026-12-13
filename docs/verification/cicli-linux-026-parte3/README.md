# Cicli Linux 0.26 — parte 3

Tre pacchetti ufficiali di app con ID a–m provati su Ubuntu 24.04 x64 in un guest dedicato: il backend nativo ha installato, aperto, aggiornato, riaperto e rimosso ogni app. Il log per app registra il commit del codice della sonda e gli hash dei dati sintetici prima e dopo; non verifica il feed live. I referti espongono i limiti delle finestre e delle funzioni non provate.

| App | Formato | Ciclo | Prova |
|---|---|---|---|
| Blinko | AppImage | 1.8.8 → 1.8.9 | [referto](blinko/README.md) |
| Capptivo | AppImage | 1.0.3 → 1.0.4 | [referto](capptivo/README.md) |
| Frpc Desktop | DEB | 2.0.2 → 2.0.3 | [referto](frpc-desktop/README.md) |

Non accreditate: Game Save Manager, AppImage e DEB della versione precedente non si aprono ([#333](https://github.com/pampa-stack/shiftanything/issues/333)); Mouzi propone la home del guest come cartella osservata in modalità automatica ([#336](https://github.com/pampa-stack/shiftanything/issues/336)); EasyTier avvia un processo privilegiato e lascia cache non accessibile all'utente ([#337](https://github.com/pampa-stack/shiftanything/issues/337)).

### Mouzi e la scelta della cartella iniziale

Nel profilo Ubuntu 24.04 della prova [#336](https://github.com/pampa-stack/shiftanything/issues/336), senza una cartella Download preesistente, Mouzi 0.2.0 ha mostrato la home come cartella sorvegliata in modalità automatica. Con la 0.2.1, dopo l'aggiornamento, la coda ha proposto spostamenti dalla home. I due file sintetici sono rimasti intatti. La [documentazione di Mouzi](https://github.com/hsr88/mouzi/blob/v0.2.1/README.md) descrive lo spostamento automatico nelle cartelle sorvegliate, ma non chiarisce la scelta iniziale quando manca la cartella Download.

Il controllo di disponibilità e SHA-256 dell'AppImage è riuscito. L'offerta automatica Linux resta sospesa, anche per un aggiornamento che partirebbe da un esito precedente. Per riabilitarla serve ripetere il ciclo in Ubuntu 24.04 con una release corretta, un profilo nuovo senza Download e uno aggiornato dalla versione precedente. In entrambi i profili occorre controllare che la home non sia selezionata né usata per proporre spostamenti, e confrontare percorsi e SHA-256 dei file sintetici prima e dopo.
