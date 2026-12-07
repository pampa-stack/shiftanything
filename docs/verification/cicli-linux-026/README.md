# Cicli Linux 0.26 — parte 1

Quattro AppImage ufficiali provate su Ubuntu 24.04 x64 in un guest dedicato: il backend nativo ha installato, aperto, aggiornato, riaperto e rimosso ogni app. Le prove usano metadati di release nella cache e non verificano il feed live. I referti indicano limiti e digest.

| App | Ciclo | Prova |
|---|---|---|
| LRCGET | 2.2.1 → 2.2.2 | [referto](lrcget/README.md) |
| ReadAny | 1.3.6 → 1.3.7 | [referto](readany/README.md) |
| Clypra | 1.9.0 → 1.9.1 | [referto](clypra/README.md) |
| Mimi | 1.7.15 → 1.7.16 | [referto](mimi/README.md) |

Koharu non è accreditata: la versione precedente, dopo installazione di GTK 4 nel guest, mostrava soltanto una finestra vuota in Xvfb senza rete ([#313](https://github.com/pampa-stack/shiftanything/issues/313)).
