# Cicli Windows A — 7 dicembre 2026

Verifiche Windows 11 x64 nella VM AX42, limitate agli ID assegnati alla lista A. La macchina era già accesa. I risultati sono documentati qui; una sonda preliminare non vale come ciclo verificato.

## Bespoke Synth: sonde preliminari

Le sonde [1.2.1](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.2.1) e [1.3.0](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.3.0) hanno installato e rimosso separatamente gli MSI per macchina, senza voci di disinstallazione residue. Le versioni hanno lo stesso UpgradeCode. Gli eseguibili principali risultano non firmati. I file misurano rispettivamente 74.723.542 e 71.011.202 byte, con SHA-256 `83bd99538fbd35ab4ab7fce56e9504590a5184e76dce25ce4fa18291619422b1` e `796655e0ed70999782015fb5d94d167c691eec706d676b89b01bf02722d2741a` ([log](bespoke-synth/sonde.log)). Il ciclo di installazione, apertura, aggiornamento e rimozione è ancora da eseguire; Bespoke Synth non è conteggiata.

Il [tentativo di ciclo](bespoke-synth/tentativo.log) ha verificato l'hash e installato 1.2.1, ma dopo l'avvio non erano presenti finestra o processo. Un avvio diretto ha scritto `Could not load SiAppDll dll files` e `SiOpen error` prima di terminare. La causa non è determinata ([#295](https://github.com/pampa-stack/shiftanything/issues/295)); non è stato letto il sorgente GPL. L'app è stata rimossa dal motore, senza eseguibile o voce MSI residui, e il marker sintetico è stato preservato. Nessun aggiornamento o ciclo completo viene conteggiato.

## GitHub Desktop: sonda preliminare

La [sonda](github-desktop/sonda.log) della [release 3.7.2](https://github.com/desktop/desktop/releases/tag/release-3.7.2) ha installato e rimosso l'MSI x64. Il pacchetto registra **GitHub Desktop Deployment Tool** e installa `GitHubDesktopDeploymentTool.exe`, non l'eseguibile dell'app desktop: non costituisce un ciclo dell'app e non viene aggiunto al conteggio. Dopo la rimozione non rimangono voci MSI.

## Duplicati: ciclo completato

Nella VM Windows 11 x64 il motore ha installato [2.4.1.1](https://github.com/duplicati/duplicati/releases/tag/v2.4.1.1_stable_2026-11-25), aperto l'interfaccia locale nel browser, aggiornato a [2.4.1.2](https://github.com/duplicati/duplicati/releases/tag/v2.4.1.2_stable_2026-11-30), riaperto e rimosso l'app. La pagina About conferma 2.4.1.2. Non è stato collegato un account né configurato un backup. Il marker sintetico è stato preservato; non rimangono eseguibile, cartella di installazione, processi o voci MSI. [Prima](duplicati/open-old.png) · [Dopo](duplicati/open-new.png) · [Log](duplicati/cycle.log) · [Sonde](duplicati/sonde.log).

Gli MSI GUI x64 misurano 110.167.552 e 110.197.248 byte; gli SHA-256 `11f908cb3c52e50215b97217d06eca752224aeb3010cecfe2e9ed867af1e7d6a` e `37a2d505470d21eb288e77b71a2c48187db728955c7a43074f75191e1296cbc3` coincidono con i digest delle pagine ufficiali e con quanto misurato dal motore. Le sonde hanno rilevato lo stesso UpgradeCode. Le versioni MSI hanno quattro componenti significative: il confronto conserva l'ultima cifra, quindi `2.4.1.2` risulta più recente di `2.4.1.1`.
