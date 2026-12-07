# Cicli Windows A — 7 dicembre 2026

Verifiche Windows 11 x64 nella VM AX42, limitate agli ID assegnati alla lista A. La macchina era già accesa. I risultati sono documentati qui; una sonda preliminare non vale come ciclo verificato.

## Bespoke Synth: sonde preliminari

Le sonde [1.2.1](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.2.1) e [1.3.0](https://github.com/BespokeSynth/BespokeSynth/releases/tag/v1.3.0) hanno installato e rimosso separatamente gli MSI per macchina, senza voci di disinstallazione residue. Le versioni hanno lo stesso UpgradeCode. Gli eseguibili principali risultano non firmati. I file misurano rispettivamente 74.723.542 e 71.011.202 byte, con SHA-256 `83bd99538fbd35ab4ab7fce56e9504590a5184e76dce25ce4fa18291619422b1` e `796655e0ed70999782015fb5d94d167c691eec706d676b89b01bf02722d2741a` ([log](bespoke-synth/sonde.log)). Il ciclo di installazione, apertura, aggiornamento e rimozione è ancora da eseguire; Bespoke Synth non è conteggiata.
