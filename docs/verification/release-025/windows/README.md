# Release 0.25.0 — prove pubbliche Windows

Prove avviate il 7 dicembre 2026 nella VM Windows 11 x64 AX42, già accesa, sulla release pubblica. Il setup precedente è stato scaricato nel guest dalla [release 0.24.0](https://github.com/pampa-stack/shiftanything/releases/tag/v0.24.0): 47.826.123 byte e SHA-256 `53ed856aa4b191f8dd66d83e3d7bffe273b8e3b8a150c512876e6357af94ea41`, uguale alla pagina ufficiale. Il manifest pubblico anonimo risponde `0.25.0` e contiene l'URL Windows della release ([preparazione](prepare.log)).

Il setup 0.24.0 verificato è stato reinstallato in modalità silenziosa, con uscita zero; registro e proprietà dell'eseguibile mostrano 0.24.0 ([installazione](install-024.log)). Dopo la chiusura del solo processo di una build di prova precedente, l'eseguibile installato è stato avviato e identificato come 0.24.0 ([avvio](open-024.log)). La sua [finestra](01-024-update-available.png), acquisita nella VM e letta, mostra «Versione in uso: 0.24.0», l'offerta 0.25.0 e il pulsante «Installa». L'albero UI Automation letto nella stessa fase riporta nove elementi ([log](uia-024.log)).

I [comandi sudo sul relay](sudo.log) usati nella fase iniziale sono registrati. La PR resta in bozza.

## Prova dell'updater pubblico

Dopo l'accesso QMP autorizzato per `ubuntu`, il pulsante «Installa» della 0.24.0 è stato premuto con `qclick.py`. Il [setup avviato dall'updater](02-updater-installer.png) ha installato e riaperto l'app. Il [registro e le proprietà del binario](after-update.log) indicano 0.25.0; la [finestra App installate di Windows](03-installed-apps-025.png) mostra ShiftAnything 0.25.0.

## Download e reinstallazione con Edge

Nella pagina pubblica v0.25.0 è stato selezionato il setup Windows. [Edge ha segnalato che il file è poco scaricato](04-edge-download-warning.png): nel menu del download sono stati scelti «Keep» e poi «Keep anyway». Il [file scaricato](edge-hash.log) è di 47.952.554 byte, SHA-256 `61c638ac9a91c0d19abb75355393a0e5bf3dd8868af506457011ce9853849a77`, uguale all'asset pubblicato. Da «Open file» si è aperto il [setup](05-edge-setup-welcome.png), senza una separata finestra SmartScreen di Windows; quindi non è stato possibile osservare «Ulteriori informazioni → Esegui comunque» del sistema. Scelta la reinstallazione della 0.25 già presente, il setup ha chiesto di chiudere l'app e ha indicato [installazione completata](06-edge-setup-complete.png). «Finish» ha riaperto la [finestra dell'app](07-edge-launch.png); [registro e processo](after-edge.log) confermano 0.25.0.

Le catture sono state lette prima del commit; la [provenienza](media-provenance.json) riporta i digest e il metodo. Il relay e QMP sono stati usati senza sudo dopo le ACL concesse dalla regia; QMP solo per input e catture.
