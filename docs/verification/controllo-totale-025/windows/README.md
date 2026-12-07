# Controllo totale Windows x64 — 7 dicembre 2026

Verifica in corso su Windows 11 x64 nella VM AX42, usando la build Release di `dffcff8aac54eb16bda907fc25526b3eb3a04bb2` (main), con `windows-lifecycle`. Il binario è stato compilato nel guest; [log della build](build.log). Le catture sono della sola finestra della VM e sono state lette. L'account della prova è amministratore.

| Funzione | Esito |
|---|---|
| Build Windows x64 di main | Riuscita in 5m49s ([log](build.log)) |
| Catalogo | 618 app mostrate ([cattura](01-catalogo.png)) |
| Filtri e ricerca | Ricerca KeePassXC: un risultato ([cattura](02-ricerca.png)); altri filtri da verificare |
| Installabili qui | Filtro attivo: 59 app nella sessione ([cattura](04-installabili.png)) |
| Installa | KeePassXC 2.8.0 MSI installata ([scheda](10-keepass-installata.png), [inventario](11-keepass-inventario.png)); altre app ed EXE da verificare |
| Aggiorna | Da verificare |
| Disinstalla | KeePassXC rimossa, inventario tornato vuoto ([cattura](12-keepass-rimossa.png)); altre app ed EXE da verificare |
| Sezione AI | Catalogo aperto, 460 voci ([cattura](05-ai.png)); altre operazioni da verificare |
| Preferiti | KeePassXC aggiunta e mostrata in Preferiti ([cattura](03-preferiti.png)); persistenza da verificare |
| Impostazioni | Apertura e cambio lingua inglese→italiano ([prima](06-impostazioni.png), [dopo](07-lingua.png)) |
| Aggiornamento automatico del launcher o controllo senza aggiornamenti | Da verificare. La schermata [Aggiornamenti](08-aggiornamenti.png) riguarda le app installate e mostrava zero app, non prova l'autoaggiornamento del launcher. |

Conteggio iniziale: 88 app Windows x64 con ciclo verificato (`python3 packaging/release-notes.py origin/main`); non sono ancora stati aggiunti cicli.
