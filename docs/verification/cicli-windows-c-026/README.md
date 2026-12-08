# Cicli Windows C (0.26)

Cicli sulla VM Windows A, a partire dalle candidate con MSI o ZIP del [censimento](candidate.md). I setup `.exe` restano fuori finché il launcher non ha una ricetta per installarli.

## Spazio liberato nella VM A

Prima di cominciare il disco `C:` della VM aveva 1,48 GB liberi. Con l'autorizzazione del MAIN ho cancellato, per percorso esatto e senza glob, solo ciò che avevano messo i cicli precedenti e il lavoro di release (elenco in questo file; la rimozione è registrata dalla VM con le dimensioni):

| Cosa | GB |
|---|---|
| Cartelle di build NSIS della 0.25 (3) e della 0.26 (2): `C:\sq\nsis025-deb9691a-20261207214120`, `…214247`, `…214414`, `C:\sq\nsis026-72ad5684-20261208051553`, `C:\sq\nsis026b-a13ec7cf-20261208060217` | 8,84 |
| Cartelle di preparazione dell'aggiornamento 0.26 e prova 0.25: `C:\sq\upd026-20261208062419`, `…062458`, `…062641`, `C:\sq\rel025-proof` | 0,19 |
| Archivi sorgente già usati dai cicli A, copiati dal relay: 8 file `base*.tar.gz` in `C:\sq\ct026-third`, `base.tar.gz` in `C:\sq\ct026-second`, `a-base.tar`, `duplicati-base.tar`, `main.tar`, `main.tar.gz` in `C:\sq\ct025` | 1,56 |
| Pacchetti MSI dei cicli A già chiusi in `C:\sq\ct025`: KeePassXC 2.7.12, ksnip 1.10.0, Transmission 4.1.3 | 0,07 |

Liberati in tutto **10,09 GB**; dopo la pulizia `C:` ha **11,58 GB** liberi. Non ho toccato cartelle di sistema, altri profili, il launcher 0.26.0 installato, né `C:\sq\target`, `C:\sq\w50` e le cartelle `*-probe`. Sull'host, le copie `c026-*` in `relay/files` si tolgono quando il ciclo relativo è chiuso; ogni ciclo cancella il proprio pacchetto nella VM alla fine.

## Prime misure

I due MSI di GanttProject (3.3.3330 e 3.4.3400) hanno **UpgradeCode diversi** (`{6B0B9CEF-…}` e `{A628A08B-…}`) e non sono firmati: il passaggio da una versione all'altra non è un aggiornamento di Windows Installer. Da verificare nel ciclo, probabile esclusione. I due MSI di Nuclear hanno lo stesso UpgradeCode, produttore `nuclearplayer`, non firmati.
