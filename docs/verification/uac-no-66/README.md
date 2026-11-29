# #66: il No alla richiesta di Windows non passa più in silenzio

Guest Windows 11 dell'AX42, 29 nov 2026, setup della beta costruito da questo ramo (`release-nsis.ps1`, non firmato) e installato come `ShiftQa50`, utente standard. Dettagli, ore e hash in [prova.log](prova.log).

| Passo | Cosa si vede |
|---|---|
| Install NAPS2, poi «No» alla richiesta che chiede nome e password di un amministratore | Windows Installer chiude con 1602; la scheda dice «Cancelled: Windows didn't get permission. Nothing changed.» e gli agenti ricevono `cancelled: permission declined` ([conferma](1-install-conferma.png), [richiesta](2-install-uac-solo-no.png), [dopo](3-install-dopo-no.png)) |
| Install, poi «Yes» | NAPS2 installato, pulsante «Open», nessun messaggio ([richiesta](4-install-uac-si.png), [dopo](5-install-dopo-si.png)) |
| Remove, poi «No» (ShiftQa50 già amministratore: consenso Sì/No, non la richiesta di credenziali) | Windows Installer chiude con 1603 ed errore 1730 nel log; prima della correzione la scheda taceva ([prima](0-prima-rimozione-1603-muta.png)), ora dice lo stesso messaggio ([richiesta](6-rimozione-uac.png), [dopo](7-rimozione-dopo-no.png)) |
| Remove, poi «Yes» | NAPS2 rimosso (nessuna voce in HKLM), pulsante «Install», nessun messaggio ([dopo](8-rimozione-dopo-si.png)) |

Il «Yes» chiede un amministratore. In questa VM l'unico amministratore è disattivato, quindi per i passi con «Yes» (e per il «No» della rimozione) `ShiftQa50` è stato messo nel gruppo Administrators per circa 28 minuti: la richiesta diventa un consenso Sì/No e non si è inserita nessuna credenziale. A fine prova è tornato utente standard (righe `ADMINS_*` nel log).

Dopo la revisione il testo inglese è diventato «… Nothing was changed.», uguale a quello di egui; le catture mostrano quello di prima.

Non provati dal vivo: l'aggiornamento (stessa chiamata a `msiexec /i` dell'installazione), il ritorno a una versione precedente (coperto dai test di `msi_downgrade`), la richiesta unica per più app (`msi_session`, una riga cambiata, senza test dedicato) e l'avviso dell'interfaccia egui (una riga, senza test dedicato).
