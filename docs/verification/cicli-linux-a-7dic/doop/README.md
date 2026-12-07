# Doop — Linux x64, 7 dicembre 2026

Guest Ubuntu x64 usa e getta, utente `ubuntu`, profilo dedicato, Xvfb :102 e sessione D-Bus. Nessun sorgente dell'app AGPL è stato letto. Le immagini sono catture `xwd -id` delle sole finestre delle rispettive versioni, lette prima del commit. Non sono stati inseriti account, password o dati reali: i puntini del campo password sono un segnaposto della schermata iniziale.

| Release desktop | AppImage ufficiale | Byte | SHA-256 |
|---|---|---:|---|
| [desktop-v0.15.1](https://github.com/doop-design/doop/releases/tag/desktop-v0.15.1) | doop_0.15.1_amd64.AppImage | 84290040 | `c64e6d8537eb83263e139337536002988fb803a93ab0eb60b2a0d9062c1bad14` |
| [desktop-v0.15.2](https://github.com/doop-design/doop/releases/tag/desktop-v0.15.2) | doop_0.15.2_amd64.AppImage | 84302328 | `cd11bafd0ae85df23299cce3d4d33bb4cca3c834523d38d87e4ff659be51e6db` |

Le dimensioni e i digest delle pagine pubbliche GitHub coincidono con `sha256sum` di download separati e con i file scaricati dal backend. I metadati passati al probe sono ricostruiti dalle pagine pubbliche e contengono gli URL originali: non sono una risposta API live. Il probe di `docs/verification/cicli-linux-lotto-ax42/strumento/linux-cycle.rs` ha inserito nel cache le due release e usato `NativeBackend` e i comandi del launcher.

| Passo | Risultato osservato |
|---|---|
| Installa 0.15.1 | Rilevata 0.15.1; file e hash coincidono con la ricevuta. |
| Apri 0.15.1 | Richiesta accettata; schermata di accesso visibile ([cattura](01-0.15.1.png)). L'app ha annunciato che un proprio aggiornamento era pronto; non è stato applicato da quel dialogo. |
| Aggiorna 0.15.1 → 0.15.2 | Il backend ha scaricato la release ufficiale e rilevato 0.15.2; file e hash coincidono con la ricevuta. |
| Apri 0.15.2 | Richiesta accettata; schermata di accesso visibile ([cattura](02-0.15.2.png)). |
| Disinstalla | Rilevamento, record del launcher, collegamento desktop e AppImage installata assenti. |
| Dati | Documento sintetico in `Documents` conservato in un ciclo separato installa → aggiorna → rimuovi, con hash riportato nel log. Non è una prova di ogni impostazione. |

Il [log del ciclo ripetuto](ciclo.txt) documenta installazione, aggiornamento, rimozione e hash del documento. Le aperture sono documentate dalle catture. La prova usa il backend del launcher, non la GUI Tauri né la consultazione live del feed; si ferma alla schermata di accesso e non prova l'editor, l'autenticazione o i servizi esterni. La issue [#290](https://github.com/pampa-stack/shiftanything/issues/290) registra il rifiuto dei tag desktop con prefisso; il riconoscimento è limitato al repository ufficiale.

Dopo il merge di `main` `deb9691a`, che ha aggiunto l'identità Doop usata anche su Mac, il ciclo è stato ripetuto con il backend 0.25.0 e la stessa coppia di file: [log](ciclo-merged.txt), [apertura 0.15.1](03-merged-0.15.1.png), [apertura 0.15.2](04-merged-0.15.2.png). Il probe ha verificato il collegamento desktop associato all'identità aggiornata; il documento sintetico è rimasto invariato. Le schermate restano limitate all'accesso e nessun account è stato usato.

Le due catture della 0.15.1 hanno lo stesso SHA-256: mostrano la stessa schermata nelle due aperture. I due log distinguono i cicli e la versione rilevata; la versione non si ricava dalla sola immagine.
