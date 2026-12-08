# HuLa — Linux x64, 7 dicembre 2026

Nel guest Ubuntu 24.04 x64 isolato, il backend nativo ha installato il DEB ufficiale 3.0.8, aperto la finestra, aggiornato a 3.0.9, riaperto e rimosso il pacchetto `hu-la`. Il [log](ciclo.txt) riporta i digest corrispondenti fra ricevuta, download indipendente e digest GitHub. I rifiuti polkit prima di installazione e aggiornamento hanno conservato lo stato precedente.

Sotto Xvfb, senza rete durante le aperture, entrambe le catture lette mostravano la schermata di accesso; nessun account è stato usato. Il titolo localizzato è stato sostituito temporaneamente nel guest per identificare la finestra; nella prima apertura è stata percorsa la guida iniziale. Le immagini non si stabilizzano a causa dell'animazione e non sono incluse nel repository. Il primo ciclo usa una sonda compilata su `3f104f76`: le successive modifiche fino ad `ab9dc0cd` riguardano percorsi macOS, non questo ciclo Linux.
