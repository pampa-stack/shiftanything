# Critica del piano #151 (Claude a contesto pulito, sola lettura, 29 nov 2026)
Fatta da un agente Claude senza il contesto di questa chat, con permesso di leggere il repo. Stessa famiglia dell'autore del piano.

| Rilievo | Gravità | Cosa si è fatto |
|---|---|---|
| `release-dmg.sh` usa già `dmg/shiftanything/`; il vecchio `background.tiff` serve solo a `package.sh:169`: si potrebbe riusare il layout Sh*ftAnything | alta | Provato: quel layout ha `Sh*ftAnything.app` nel `.DS_Store` e un'altra misura (748×420); il pacchetto egui ha `ArtCraft Launcher.app` e il suo layout. Si tiene il layout egui e si cambia solo il disegno; `generate.py` rifà TIFF e `.DS_Store` (riprodotto byte per byte prima di toccarlo). |
| Il test «nessun PNG dentro i TIFF» è inutile; il confronto di pixel non regge | alta | Tolti. Restano hash vietati, file e testi, con il limite scritto. |
| Il manifest con gli hash dei file generati non prova l'assenza del marchio | media | Tenuto solo per il nightly (riproducibilità), non come prova. |
| `SOURCES.json` del nightly legato a un commit upstream; `ATTRIBUTION.md` riga 61 e README del DMG | media | Aggiornati tutti e tre. |
| Altre superfici con il marchio | – | Il piano le copre: scansione fatta, restano solo `docs/brand/` e README. |
| `ATTRIBUTION.md:106` dice già «fornita dall'operatore»; `marchi/shiftanything.webp` non è nella repo | bassa | Nessuna aggiunta; licenza non scritta. |
| `LICENSE-brand.txt` vieta anche il nome «ArtCraft» in nome e icona di altri prodotti: il nome resta | media | Dichiarato nella PR; ticket a parte. |
| L'arte MSI non è provabile qui | – | Anteprima con Pillow dichiarata tale; prova su Windows da fare. |
