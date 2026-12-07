# KoboldCpp — Linux x64, 7 dicembre 2026

Guest Ubuntu x64 usa e getta, utente `ubuntu`, profilo dedicato e Xvfb :102. Nessun sorgente dell'app AGPL è stato letto. Le immagini sono catture `xwd -id` delle sole finestre delle rispettive versioni, lette prima del commit. Non sono stati scaricati modelli né inserite credenziali.

| Release stabile | Eseguibile ufficiale | Byte | SHA-256 |
|---|---|---:|---|
| [v1.125.1](https://github.com/LostRuins/koboldcpp/releases/tag/v1.125.1) | koboldcpp-linux-x64-nocuda | 110715296 | `bac6758da1a72e04175bf619d32cc09c33b1891b8dd224fd6b8afbc182801397` |
| [v1.126.2](https://github.com/LostRuins/koboldcpp/releases/tag/v1.126.2) | koboldcpp-linux-x64-nocuda | 109352008 | `cbb0007d7b96ae6dc030af947601cf30f3ac1128f1c08eea9f6f96e80b1ea269` |

Le dimensioni e i digest delle pagine pubbliche GitHub coincidono con `sha256sum` di download separati e con i file scaricati dal backend. I metadati passati al probe sono ricostruiti dalle pagine pubbliche e contengono gli URL originali: non sono una risposta API live. Il probe di `docs/verification/cicli-linux-lotto-ax42/strumento/linux-cycle.rs` è stato adattato al nuovo tipo `LinuxExecutable` e ha usato `NativeBackend` e i comandi del launcher.

| Passo | Risultato osservato |
|---|---|
| Installa 1.125.1 | Rilevata 1.125.1; file e hash coincidono con la ricevuta. |
| Apri 1.125.1 | Richiesta accettata; schermata di configurazione visibile ([cattura](01-1.125.1.png)). |
| Aggiorna 1.125.1 → 1.126.2 | Rilevata 1.126.2; file con lo stesso nome sostituito e hash coincidente con la nuova ricevuta. |
| Apri 1.126.2 | Richiesta accettata; schermata di configurazione visibile ([cattura](02-1.126.2.png)). |
| Disinstalla | Rilevamento, record del launcher, collegamento desktop ed eseguibile installato assenti. |
| Dati | Documento sintetico in `Documents` conservato dopo aggiornamento e rimozione; SHA-256 `5d422238f222d0747d04d21edef551cdc7e5bdb0ce080e6874b72fbc6242918d`. Non è una prova di ogni impostazione. |

Il [log del ciclo](ciclo.txt) documenta i comandi del backend e le verifiche di file e hash; le aperture sono documentate dalle catture. La prova usa il backend del launcher, non la GUI Tauri né la consultazione live del feed. Si ferma alla schermata di configurazione: non verifica l'inferenza, un modello GGUF o l'accelerazione. Il file scelto è la variante ufficiale **senza CUDA**; la scheda lo indica. La issue [#300](https://github.com/pampa-stack/shiftanything/issues/300) registra il formato prima non installabile.

Dopo aver ristretto la rimozione ai soli file registrati con nome della ricevuta, un [secondo ciclo installa → aggiorna → rimuovi](ciclo-ripetuto.txt) ha confermato il comportamento e il file sintetico invariato.

Le immagini della finestra non mostrano un numero di versione nel contenuto catturato; il numero rilevato e l'hash del file sono nel log del ciclo.
