# eSearch — Linux x64, 7 dicembre 2026

Guest Ubuntu x64 usa e getta, utente `ubuntu`, profilo dedicato e Xvfb :102 con una tray installata nel profilo guest senza privilegi. Nessun sorgente dell'app GPL è stato letto. Le immagini sono catture `xwd -id` delle sole finestre delle rispettive versioni, lette prima del commit; il testo mostrato è sintetico.

| Release stabile | AppImage ufficiale | Byte | SHA-256 |
|---|---|---:|---|
| [15.7.1](https://github.com/xushengfeng/eSearch/releases/tag/15.7.1) | eSearch-15.7.1-linux-x64.AppImage | 380012185 | `553e5ddb746bdf57a199e7fdee79acb4bdda1d6c832eb3be87538e678c7e59fb` |
| [15.8.0](https://github.com/xushengfeng/eSearch/releases/tag/15.8.0) | eSearch-15.8.0-linux-x64.AppImage | 381275079 | `6309f5e927aa27e4e45b17f30cb6b5541f4512f4d98eaf24b78a7313fd45855f` |

Le dimensioni e i digest delle pagine pubbliche GitHub coincidono con `sha256sum` di download separati e con i file scaricati dal backend. I metadati passati al probe sono ricostruiti dalle pagine pubbliche e contengono gli URL originali: non sono una risposta API live. Il probe di `docs/verification/cicli-linux-lotto-ax42/strumento/linux-cycle.rs` ha inserito nel cache le due release e usato `NativeBackend` e i comandi del launcher.

| Passo | Risultato osservato |
|---|---|
| Installa 15.7.1 | Rilevata 15.7.1; file e hash coincidono con la ricevuta. |
| Apri 15.7.1 | Richiesta accettata; dall'icona nella tray aperta la finestra principale, con testo sintetico ([cattura](01-15.7.1.png)). |
| Aggiorna 15.7.1 → 15.8.0 | Rilevata 15.8.0; file e hash coincidono con la ricevuta. |
| Apri 15.8.0 | Richiesta accettata; finestra principale aperta dalla tray ([cattura](02-15.8.0.png)). |
| Disinstalla | Rilevamento, record del launcher, collegamento desktop e AppImage installata assenti. |
| Dati | Documento sintetico in `Documents` conservato in un ciclo separato installa → aggiorna → rimuovi; SHA-256 `f6a8f05aa43d6fee269b4551eb18c2371052b8ca37a58e37f433a8bb40e02afc` dopo ogni passo. Non è una prova di ogni impostazione. |

Il [log del ciclo ripetuto](ciclo.txt) documenta installazione, aggiornamento, rimozione e hash del documento. Le aperture sono documentate dalle catture. La prova usa il backend del launcher, non la GUI Tauri né la consultazione live del feed; non verifica OCR o altri servizi esterni.

Le due catture hanno lo stesso SHA-256: la finestra principale mostra la stessa interfaccia e non rende visibile il numero di versione. Il passaggio di versione è documentato dal [log del ciclo](ciclo.txt), non deducibile dalle sole immagini.
