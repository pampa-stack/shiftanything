# Open Brush: anteprima non accreditata

Il 7 dicembre il file [OpenBrush_Linux_2.32.0.zip](https://github.com/icosa-foundation/open-brush/releases/tag/2.32.0) misurava 283.487.969 byte, SHA-256 `92c03edc033a262b2174602dfb6c16cb8d12e0f3f724168ba8d986c7b4fc17d4`. Contiene un ELF a 64 bit x86-64. L'anteprima ha estratto il pacchetto in un profilo usa e getta nel guest e l'ha avviato con Bubblewrap senza rete e Mesa software; non è un'installazione del launcher.

Dopo 90 secondi con 6 GiB di RAM non era visibile una finestra dell'app tramite X11; l'[albero delle finestre](window-tree.txt) contiene una finestra Open Brush non rilevata come visibile. Il guest non dispone di visore VR né GPU fisica, quindi la prova non distingue un limite di ambiente da un difetto dell'app. Il launcher non installa ZIP Linux; non sono stati provati aggiornamento e rimozione. Non accreditata.
