# Controllo totale Windows x64 — 7 dicembre 2026

Verifica in corso su Windows 11 x64 nella VM AX42, usando la build Release di `dffcff8aac54eb16bda907fc25526b3eb3a04bb2` (main), con `windows-lifecycle`. Il binario è stato compilato nel guest; [log della build](build.log). Le catture sono della sola finestra della VM e sono state lette. L'account della prova è amministratore.

| Funzione | Esito |
|---|---|
| Build Windows x64 di main | Riuscita in 5m49s ([log](build.log)) |
| Catalogo | 618 app mostrate ([cattura](01-catalogo.png)) |
| Filtri e ricerca | Ricerca KeePassXC: un risultato ([cattura](02-ricerca.png)); categoria Sicurezza difensiva: 46 risultati ([cattura](23-filtro-categoria.png)) |
| Installabili qui | Filtro attivo: 59 app nella sessione ([cattura](04-installabili.png)) |
| Installa | Tre MSI installati: KeePassXC 2.8.0 ([inventario](11-keepass-inventario.png)), Transmission 4.1.4 ([inventario](15-transmission-installata.png)) e Ksnip 1.10.1 ([inventario](19-ksnip-installata.png)). Installer EXE non supportati: [issue #267](https://github.com/pampa-stack/shiftanything/issues/267). |
| Aggiorna | Tre MSI aggiornati nella GUI: KeePassXC 2.7.12→2.8.0 ([prima](13-keepass-aggiornamento-disponibile.png), [dopo](14-keepass-aggiornata.png)), Transmission 4.1.3→4.1.4 ([prima](17-transmission-aggiornamento-disponibile.png), [dopo](18-transmission-aggiornata.png)), Ksnip 1.10.0→1.10.1 ([prima](21-ksnip-aggiornamento-disponibile.png), [dopo](22-ksnip-aggiornata.png)). Installer EXE non supportati. |
| Disinstalla | Tre MSI rimossi: KeePassXC ([cattura](12-keepass-rimossa.png)), Transmission ([cattura](16-transmission-rimossa.png)), Ksnip ([cattura](20-ksnip-rimossa.png)). Installer EXE non supportati. |
| Sezione AI | Catalogo aperto, 460 voci ([cattura](05-ai.png)); filtro MCP: 119 ([cattura](24-ai-filtro.png)). Installa su superpowers apre subito un errore per cartella vuota ([cattura](26-ai-dialogo-errore.png), [issue già esistente #262](https://github.com/pampa-stack/shiftanything/issues/262)); correzione già nella PR #260. Installazione AI non completata. |
| Preferiti | KeePassXC aggiunta ([cattura](03-preferiti.png)) e ancora presente dopo chiusura e riavvio ([cattura](25-preferiti-dopo-riavvio.png)) |
| Impostazioni | Apertura e cambio lingua inglese→italiano ([prima](06-impostazioni.png), [dopo](07-lingua.png)) |
| Aggiornamento automatico del launcher o controllo senza aggiornamenti | Non verificato: la build locale non firmata risponde `channel_disabled`, comportamento normale per questa configurazione ([log](canale-aggiornamento.log)); il MAIN prova l’aggiornamento dalla release. La schermata [Aggiornamenti](08-aggiornamenti.png) riguarda le app installate e non prova l'autoaggiornamento del launcher. |

Conteggio iniziale: 88 app Windows x64 con ciclo verificato (`python3 packaging/release-notes.py origin/main`); non sono ancora stati aggiunti cicli.

Per preparare gli aggiornamenti, le versioni precedenti sono state installate con `msiexec` fuori dal launcher dopo aver confrontato lo SHA-256 con la ricevuta nel codice; aggiornamento e rimozione sono stati richiesti dalla GUI. Il launcher su Windows seleziona MSI e ZIP portatili Craft, non installer EXE ([descrizione del perimetro](../../cicli-windows-lotto-ax42/README.md)): la parte EXE richiesta non è quindi superata. Le prove non dimostrano il comportamento con un utente standard.
