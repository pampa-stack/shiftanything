# Cicli Linux 0.26 — lotto C, parte 1 (app dall'«n» alla «z»)

Tre app con ciclo di pacchetto verificato su Ubuntu 24.04 x64: il backend nativo ha installato la versione precedente, l'ha aperta, aggiornata, riaperta e rimossa; un file e un'impostazione sintetici hanno lo stesso SHA-256 prima e dopo ogni passo (righe `DATA` in `ciclo.txt`). Ogni `ciclo.txt` riporta anche il commit della sonda. I metadati release sono stati scaricati una volta (`gh api`) e dati alla sonda in cache: non è una prova del feed live.

| App | Ciclo | Referto |
|---|---|---|
| Wasabi Wallet | 2.8.4 → 2.8.5 | [referto](wasabi-wallet/README.md) |
| Koharu | 0.116.3 → 0.117.0 | [referto](koharu/README.md) (ipotesi sulla causa di #313) |
| ueli | 9.29.1 → 9.29.2 | [referto](ueli/README.md) (con scorciatoia) |

Non verificate: [Open DroneLog](non-verificate/open-dronelog/README.md) (build che chiede glibc 2.43), [Outline](non-verificate/outline-vpn/README.md) (solo build del 2023). Già documentate altrove, non riprovate e non contate come verificate: Sioyek, Restic Browser, Open Brush, Nimbalyst, v2rayA, Zoraxy, Magpie (vedi [cicli Linux B](../cicli-linux-B-7dic/README.md)). Il resto delle schede «n–z» è server, app Windows/Mac o ha formati che il launcher non installa. [Strumento](strumento/README.md).
