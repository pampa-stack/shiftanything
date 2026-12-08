# Cicli Linux 0.26 — parte 3

Tre pacchetti ufficiali di app con ID a–m provati su Ubuntu 24.04 x64 in un guest dedicato: il backend nativo ha installato, aperto, aggiornato, riaperto e rimosso ogni app. Il log per app registra il commit del codice della sonda e gli hash dei dati sintetici prima e dopo; non verifica il feed live. I referti espongono i limiti delle finestre e delle funzioni non provate.

| App | Formato | Ciclo | Prova |
|---|---|---|---|
| Blinko | AppImage | 1.8.8 → 1.8.9 | [referto](blinko/README.md) |
| Capptivo | AppImage | 1.0.3 → 1.0.4 | [referto](capptivo/README.md) |
| Frpc Desktop | DEB | 2.0.2 → 2.0.3 | [referto](frpc-desktop/README.md) |

Non accreditate: Game Save Manager, AppImage e DEB della versione precedente non si aprono ([#333](https://github.com/pampa-stack/shiftanything/issues/333)); Mouzi propone la home del guest come cartella osservata in modalità automatica ([#336](https://github.com/pampa-stack/shiftanything/issues/336)); EasyTier avvia un processo privilegiato e lascia cache non accessibile all'utente ([#337](https://github.com/pampa-stack/shiftanything/issues/337)).
