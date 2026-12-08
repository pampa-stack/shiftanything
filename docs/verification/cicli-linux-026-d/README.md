# Cicli Linux 0.26 — lotto D, parte 1 (#329)

Due app con ciclo di pacchetto verificato su Ubuntu 24.04 x64 (backend nativo: installa la versione precedente, apre senza rete, aggiorna, riapre, rimuove; dati sintetici con SHA-256 identico prima e dopo ogni passo, righe `DATA`; commit della sonda in `ciclo.txt`). Metadati release in cache, non feed live.

| App | Ciclo | Referto |
|---|---|---|
| Beekeeper Studio | 6.3.4 → 6.3.5 | [referto](beekeeper-studio/README.md) |
| AnythingLLM | 1.19.0 → 1.20.0 | [referto](anythingllm/README.md) |

Non verificate: [Game Save Manager](non-verificate/game-save-manager/README.md) (non si apre: file system in sola lettura), [EasyTier](non-verificate/easytier/README.md) (nessuna voce installabile). Elenco completo delle 286 schede non verificate su Linux e della loro classificazione (55 con un pacchetto Linux x64 stabile; 4 GUI provabili; 9 già provate o escluse altrove; 30 server senza finestra; 12 archivi o zip che il launcher non installa): nel rapporto di lavoro, riassunto nella PR.
