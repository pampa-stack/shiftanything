# Cicli Windows A per la 0.26

Verifiche Windows 11 x64 nella VM AX42 già accesa, sugli ID assegnati alla lista A. Una sonda preliminare non viene conteggiata come ciclo.

## Kando: ciclo completato

Il backend ha installato lo ZIP Windows x64 [3.0.0](https://github.com/kando-menu/kando/releases/tag/v3.0.0), avviato Kando e aperto le impostazioni dall'area di notifica, aggiornato a [3.0.1](https://github.com/kando-menu/kando/releases/tag/v3.0.1), riaperto le impostazioni e rimosso l'app. Il marker sintetico è stato preservato; non rimangono la cartella del programma, processi della prova o voci di disinstallazione. Non sono state eseguite azioni dei menu. [Prima](kando/open-old.png) · [Dopo](kando/open-new.png) · [Log](kando/cycle.log).

I file misurano 188.043.026 e 188.045.333 byte, con SHA-256 rispettivamente `8f97689ce88fb79499a23d0c39689149c4d6f68dc30dcbf736e3608b8432b6e2` e `395b46c1a06453df754041197e8fd03a8fe926d9fcfad85dcaf0b738571bea23`, coerenti tra pagina della release, host e VM. La ricetta accetta solo queste due ricevute. I metadati dei tag nella cartella `strumenti` riproducono nome, URL, dimensione e digest osservati. Il verificatore è stato adattato con [questa patch](strumenti/kando-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1); i tre script nella stessa cartella registrano le fasi. La build del verificatore nella VM usa il commit `5c5db762` con la ricetta Kando in preparazione applicata a `platform.rs`. Le catture delle sole finestre sono state lette.

## Furnace: ciclo completato

Il backend ha installato lo ZIP Windows x64 [0.6.8.2](https://github.com/tildearrow/furnace/releases/tag/v0.6.8.2), aperto Furnace, aggiornato a [0.6.8.3](https://github.com/tildearrow/furnace/releases/tag/v0.6.8.3), riaperto e rimosso l'app. Il marker sintetico è stato preservato; non rimangono la cartella del programma, processi della prova o voci di disinstallazione. Non è stato creato un brano. [Prima](furnace/open-old.png) · [Dopo](furnace/open-new.png) · [Log](furnace/cycle.log).

I file misurano 37.142.931 e 36.138.576 byte, con SHA-256 rispettivamente `fa2e3a050fb8a98d025bd3b8264a0cd10a6d6609afda7468a998bce36f6d6681` e `040c30cb522c9446d76bf2f17995c8ad3f21b34e4984b4cca6db8e2a9bf0fd87`. Entrambi sono stati misurati su host e VM; la pagina 0.6.8.3 espone lo stesso digest, quella 0.6.8.2 non lo mostrava. La ricetta accetta solo queste ricevute. Le quattro componenti della versione sono significative e conservate per distinguere l'aggiornamento. I metadati in `strumenti` riproducono nome, URL e dimensione osservati, e il digest quando pubblicato; quello mancante proviene dalla ricevuta del launcher. Il verificatore è stato adattato con [questa patch](strumenti/furnace-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1). Le catture delle sole finestre sono state lette.

Per Kando e Furnace il marker è stato confrontato per contenuto prima e dopo, senza registrarne lo SHA-256 prima del ciclo. Le prove successive registreranno anche gli hash prima e dopo.
