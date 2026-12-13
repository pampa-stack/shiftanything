# Cicli Windows A — 7 dicembre 2026

Verifiche Windows 11 x64 nella VM AX42, limitate agli ID assegnati alla lista A. La macchina era già accesa. I risultati sono documentati qui; una sonda preliminare non vale come ciclo verificato.

## Bespoke Synth: sonde preliminari

Le sonde [1.2.1](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.2.1) e [1.3.0](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.3.0) hanno installato e rimosso separatamente gli MSI per macchina, senza voci di disinstallazione residue. Le versioni hanno lo stesso UpgradeCode. Gli eseguibili principali risultano non firmati. I file misurano rispettivamente 74.723.542 e 71.011.202 byte, con SHA-256 `83bd99538fbd35ab4ab7fce56e9504590a5184e76dce25ce4fa18291619422b1` e `796655e0ed70999782015fb5d94d167c691eec706d676b89b01bf02722d2741a` ([log](bespoke-synth/sonde.log)). Il ciclo di installazione, apertura, aggiornamento e rimozione è ancora da eseguire; Bespoke Synth non è conteggiata.

Il [tentativo di ciclo](bespoke-synth/tentativo.log) ha verificato l'hash e installato 1.2.1, ma dopo l'avvio non erano presenti finestra o processo. Un avvio diretto ha scritto `Could not load SiAppDll dll files` e `SiOpen error` prima di terminare. La causa non è determinata ([#295](https://github.com/pampa-stack/shiftanything/issues/295)); non è stato letto il sorgente GPL. L'app è stata rimossa dal motore, senza eseguibile o voce MSI residui, e il marker sintetico è stato preservato. Nessun aggiornamento o ciclo completo viene conteggiato.

### Diagnosi di avvio Windows ([#295](https://github.com/pampa-stack/shiftanything/issues/295))

| Prova già registrata | Esito |
|---|---|
| 29 novembre, 1.2.1 avviata direttamente | Il processo è terminato con `0xC0000005` e Windows ha registrato l'evento Application Error 1000 con modulo sconosciuto. [Log](../cicli-windows-103/bespoke-synth/diagnosi.log) |
| 7 dicembre, 1.2.1 aperta dal launcher | La richiesta è stata accettata in 0,2 s. Dopo 25 s non rimanevano finestra o processo. [Log](bespoke-synth/tentativo.log), [#295](https://github.com/pampa-stack/shiftanything/issues/295) |
| 7 dicembre, 1.2.1 avviata direttamente | Il processo è terminato dopo i messaggi relativi a `SiAppDll` e `SiOpen`. Il codice di uscita manca nel log di quella prova. [Log](bespoke-synth/tentativo.log) |

La chiusura si riproduce senza passare dal launcher. I messaggi di avvio del 7 dicembre e l'eccezione del 29 novembre provengono da prove diverse. Il modulo coinvolto e la causa restano da accertare. La sonda MSI della 1.3.0 del 7 dicembre ha verificato installazione e rimozione. Il referto del 29 novembre contiene già un log di crash della 1.3.0, quindi il cambio di versione resta da collaudare.

Per il prossimo collaudo, provare gli MSI ufficiali 1.2.1 e 1.3.0 in Windows 11 x64, partendo per ciascuna versione dallo stesso snapshot pulito e dallo stesso profilo di prova senza preferenze pregresse. Ripetere il confronto su una macchina Windows fisica con un dispositivo di uscita audio funzionante. Per ciascun avvio diretto annotare versione, dispositivo audio, comparsa della finestra, processo a 25 s e codice di uscita in caso di chiusura. Se l'avvio diretto riesce, ripetere da uno stato equivalente tramite il launcher quando è disponibile la relativa ricetta di prova. Registrare la verifica completa dopo aver osservato una finestra utilizzabile e completato il ciclo.

## GitHub Desktop: sonda preliminare

La [sonda](github-desktop/sonda.log) della [release 3.7.2](https://github.com/desktop/desktop/releases/tag/release-3.7.2) ha installato e rimosso l'MSI x64. Il pacchetto registra **GitHub Desktop Deployment Tool** e installa `GitHubDesktopDeploymentTool.exe`, non l'eseguibile dell'app desktop: non costituisce un ciclo dell'app e non viene aggiunto al conteggio. Dopo la rimozione non rimangono voci MSI.

## Duplicati: ciclo completato

Nella VM Windows 11 x64 il motore ha installato [2.4.1.1](https://github.com/duplicati/duplicati/releases/tag/v2.4.1.1_stable_2026-11-25), aperto l'interfaccia locale nel browser, aggiornato a [2.4.1.2](https://github.com/duplicati/duplicati/releases/tag/v2.4.1.2_stable_2026-11-30), riaperto e rimosso l'app. La pagina About conferma 2.4.1.2. Non è stato collegato un account né configurato un backup. Il marker sintetico è stato preservato; non rimangono eseguibile, cartella di installazione, processi o voci MSI. [Prima](duplicati/open-old.png) · [Dopo](duplicati/open-new.png) · [Log](duplicati/cycle.log) · [Sonde](duplicati/sonde.log).

Gli MSI GUI x64 misurano 110.167.552 e 110.197.248 byte; gli SHA-256 `11f908cb3c52e50215b97217d06eca752224aeb3010cecfe2e9ed867af1e7d6a` e `37a2d505470d21eb288e77b71a2c48187db728955c7a43074f75191e1296cbc3` coincidono con i digest delle pagine ufficiali e con quanto misurato dal motore. Le sonde hanno rilevato lo stesso UpgradeCode. Le versioni MSI hanno quattro componenti significative: il confronto conserva l'ultima cifra, quindi `2.4.1.2` risulta più recente di `2.4.1.1`.

## LocalSend: ciclo completato

Il motore ha installato lo ZIP Windows x64 [1.18.2](https://github.com/localsend/localsend/releases/tag/v1.18.2), aperto LocalSend, aggiornato a [1.19.0](https://github.com/localsend/localsend/releases/tag/v1.19.0), riaperto e rimosso l'app. I digest misurati corrispondono alle pagine ufficiali; non rimangono cartella del programma, processo o voce di disinstallazione e il marker sintetico è preservato. [Prima](localsend/open-old.png) · [Dopo](localsend/open-new.png) · [Log](localsend/cycle.log). L'avviso firewall è stato rifiutato, quindi lo scambio di file in rete non è oggetto della prova.

Gli archivi misurano 26.113.764 e 26.092.132 byte; SHA-256 rispettivamente `737aab1829d901e1d798cddd1e5fdc06ba9dfcc9ea50cfe3805e047005d5e71a` e `1b131a225e30bb46c7b4ffee23577716b2d0605108aded27899375033ff69abc`. Il binario si chiama `localsend_app.exe` e riporta una versione con build numerica (`1.18.2+64`, `1.19.0+65`). La selezione è limitata allo ZIP x64 ufficiale con digest. Per il ciclo il verificatore MSI esistente è stato adattato allo ZIP con [questa patch](strumenti/localsend-verifier.patch); i job e i metadati ricavati dalle pagine delle release sono nella stessa cartella.

Il verificatore usa le funzioni comuni [common.ps1](../cicli-windows-025/strumenti/common.ps1); i JSON dei due tag riportano soltanto i metadati degli asset osservati nelle rispettive pagine pubbliche.

## fre:ac: ciclo completato

Il motore ha installato lo ZIP Windows x64 [1.1.6](https://github.com/enzo1982/freac/releases/tag/v1.1.6), aperto fre:ac, aggiornato a [1.1.7](https://github.com/enzo1982/freac/releases/tag/v1.1.7), riaperto e rimosso l'app. Le finestre mostrano le rispettive versioni. Non rimangono cartella del programma, processo o voce di disinstallazione; il marker sintetico è preservato. [Prima](freac/open-old.png) · [Dopo](freac/open-new.png) · [Log](freac/cycle.log).

Le pagine delle release non mostravano un digest per gli ZIP. I file sono stati misurati indipendentemente su host e VM: 21.421.405 e 22.135.545 byte, SHA-256 rispettivamente `1b9af77be45efbbefa6f97e7d38e76a46f0eab66e98754b6b49de75d28dcfd2f` e `ef45665aae6c1c0eb4c0ecd8ecc6bed24f02f3cddf6cfd72d8e5c9bc858bf110`. La ricetta accetta solo queste due ricevute misurate. I metadati dei tag nella cartella `strumenti` riproducono nome, URL e dimensione osservati; il digest è integrato dalle ricevute del launcher. Il verificatore è stato adattato con [questa patch](strumenti/freac-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1).

## Moonlight: ciclo completato

Il motore ha installato lo ZIP Windows x64 [6.1.0](https://github.com/moonlight-stream/moonlight-qt/releases/tag/v6.1.0), aperto Moonlight, aggiornato a [6.2.0](https://github.com/moonlight-stream/moonlight-qt/releases/tag/v6.2.0), riaperto e rimosso l'app. Non rimangono cartella del programma, processo o voce di disinstallazione; il marker sintetico è preservato. [Prima](moonlight/open-old.png) · [Dopo](moonlight/open-new.png) · [Log](moonlight/cycle.log).

La VM segnala l'assenza di un decoder video accelerato; la richiesta firewall è stata rifiutata, nessun computer è stato collegato e lo streaming non è stato provato. Gli ZIP sono di 29.502.440 e 37.242.232 byte, SHA-256 `95f4d0853a31c7fced4b6d233ddf55ee41720963f2e2620a9cb49a21d112aed1` e `6f91d268b41ed5ca8066d9d7578dc403b8db190991ff48f00b1700465f8f7ebf`: entrambi misurati su host e VM; la pagina 6.2.0 espone lo stesso digest, quella 6.1.0 non lo mostrava. La ricetta è limitata a queste ricevute. ProductVersion termina in un quarto componente zero, gestito solo per Moonlight. Il verificatore è stato adattato con [questa patch](strumenti/moonlight-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1).

## Caesium Image Compressor: ciclo completato

Il motore ha installato lo ZIP Windows x64 [2.8.4](https://github.com/Lymphatus/caesium-image-compressor/releases/tag/v2.8.4), aperto Caesium, aggiornato a [2.8.5](https://github.com/Lymphatus/caesium-image-compressor/releases/tag/v2.8.5), riaperto e rimosso l'app. About mostra 2.8.5; non è stata caricata alcuna immagine. Non rimangono cartella del programma, processo o voce di disinstallazione; il marker sintetico è preservato. [Prima](caesium/open-old.png) · [Dopo](caesium/open-new.png) · [Log](caesium/cycle.log).

Le pagine delle release non mostravano un digest per gli ZIP. I file sono stati misurati indipendentemente su host e VM: 30.031.756 e 30.106.368 byte, SHA-256 rispettivamente `eea2cbd82833df2da7dc0dfc64e21e4cf92fd6c86c4250723aea5a5483c41256` e `44417dfe07725e84ad8b173185d56e66def50a653e6c05216c47f7b6f6493839`. La ricetta accetta solo queste due ricevute e il binario `Caesium Image Compressor.exe`. ProductVersion riporta la versione della release mentre FileVersion riporta 1.0.0. Il verificatore è stato adattato con [questa patch](strumenti/caesium-verifier.patch) e usa le funzioni [comuni](../cicli-windows-025/strumenti/common.ps1).
