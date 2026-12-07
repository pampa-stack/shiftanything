# GanttProject — Linux x64, 7 dicembre 2026

Guest Ubuntu x64 usa e getta, utente `ubuntu`, profilo dedicato e Xvfb :102. Nessun sorgente dell'app GPL è stato letto. Le due immagini sono catture `xwd -id` delle sole finestre delle rispettive versioni, lette prima del commit.

| Release stabile | AppImage ufficiale | Byte | SHA-256 |
|---|---|---:|---|
| [ganttproject-3.3.3330](https://github.com/bardsoftware/ganttproject/releases/tag/ganttproject-3.3.3330) | ganttproject-3.3.3330.AppImage | 184543736 | `313050ed8224c9b9d04433d35872cb2ebf867de16d0e732ba863578a642f8872` |
| [ganttproject-3.4.3400](https://github.com/bardsoftware/ganttproject/releases/tag/ganttproject-3.4.3400) | ganttproject-3.4.3400.AppImage | 170699256 | `2f63b46ef6bf76772fed19b3e05cff4ef695b2abcbe4dfd6124ec4d084a496fd` |

Le dimensioni e i digest delle pagine pubbliche GitHub coincidono con `sha256sum` di download separati e con i file scaricati dal backend. I metadati passati al probe sono stati ricostruiti dalle pagine pubbliche e contengono gli URL originali: non sono una risposta API live. Il probe di `docs/verification/cicli-linux-lotto-ax42/strumento/linux-cycle.rs` ha inserito nel cache le due release e usato `NativeBackend` e i comandi del launcher.

| Passo | Risultato osservato |
|---|---|
| Installa 3.3 | OK; rilevata 3.3.3330, file e hash coincidono con la ricevuta. |
| Apri 3.3 | OK; richiesta accettata e finestra visibile ([cattura](01-3.3.png)). |
| Aggiorna 3.3 → 3.4 | OK; rilevata 3.4.3400, file e hash coincidono. Il primo tentativo con app ancora aperta è stato rifiutato, poi l'app è stata terminata e l'aggiornamento ripetuto. |
| Apri 3.4 | OK; richiesta accettata e finestra visibile ([cattura](02-3.4.png)). L'app ha mostrato un proprio avviso di aggiornamento, chiuso prima della cattura; rete non isolata. |
| Disinstalla | OK; rilevamento, record del launcher, collegamento desktop e AppImage installata assenti. |
| Dati | Un documento sintetico in `Documents` mantiene SHA-256 `5b067d7ca45e12585a2e9c0cd4b0ae789aa78fd83e420d052837fc6dceadedd9` in un secondo ciclo installa → aggiorna → rimuovi. Non è una prova di ogni impostazione dell'app. |

La issue [#286](https://github.com/pampa-stack/shiftanything/issues/286) registra il rifiuto dei tag con prefisso; il riconoscimento è limitato al repository ufficiale e coperto dal test del feed. La prova usa il backend del launcher, non la GUI Tauri né la consultazione live del feed.

Il [log del ciclo ripetuto](ciclo.txt) documenta installazione, aggiornamento, rimozione e hash del documento; le aperture sono documentate dalle catture.
