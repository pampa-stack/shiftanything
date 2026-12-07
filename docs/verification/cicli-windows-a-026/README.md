# Cicli Windows A per la 0.26

Verifiche Windows 11 x64 nella VM AX42 già accesa, sugli ID assegnati alla lista A. Una sonda preliminare non viene conteggiata come ciclo.

## Kando: ciclo completato

Il backend ha installato lo ZIP Windows x64 [3.0.0](https://github.com/kando-menu/kando/releases/tag/v3.0.0), avviato Kando e aperto le impostazioni dall'area di notifica, aggiornato a [3.0.1](https://github.com/kando-menu/kando/releases/tag/v3.0.1), riaperto le impostazioni e rimosso l'app. Il marker sintetico è stato preservato; non rimangono la cartella del programma, processi della prova o voci di disinstallazione. Non sono state eseguite azioni dei menu. [Prima](kando/open-old.png) · [Dopo](kando/open-new.png) · [Log](kando/cycle.log).

I file misurano 188.043.026 e 188.045.333 byte, con SHA-256 rispettivamente `8f97689ce88fb79499a23d0c39689149c4d6f68dc30dcbf736e3608b8432b6e2` e `395b46c1a06453df754041197e8fd03a8fe926d9fcfad85dcaf0b738571bea23`, coerenti tra pagina della release, host e VM. I metadati dei tag nella cartella `strumenti` riproducono nome, URL, dimensione e digest osservati. Il verificatore è stato adattato con [questa patch](strumenti/kando-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1); i tre script nella stessa cartella registrano le fasi. La build del verificatore nella VM usa il commit `5c5db762` con la ricetta Kando in preparazione applicata a `platform.rs`. Le catture delle sole finestre sono state lette.
