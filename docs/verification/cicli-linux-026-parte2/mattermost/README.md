# Mattermost Desktop — Linux x64, 7 dicembre 2026

Nel guest Ubuntu 24.04 x64 isolato, il backend nativo ha installato il DEB ufficiale 6.4.0, aperto la finestra, aggiornato a 6.4.1, riaperto e rimosso `mattermost-desktop`. Il [log](ciclo.txt) riporta i digest corrispondenti fra ricevuta, download indipendente e digest GitHub. I rifiuti polkit prima di installazione e aggiornamento hanno conservato lo stato precedente; un file e un'impostazione sintetici hanno conservato il loro hash.

Sotto Xvfb, senza rete durante le aperture, entrambe le catture lette mostravano la presentazione iniziale animata: nessun server o account è stato configurato. Le immagini non si stabilizzano e non sono incluse nel repository. La sonda era compilata su `3f104f76`: le successive modifiche fino ad `ab9dc0cd` riguardano percorsi macOS, non questo ciclo Linux.
