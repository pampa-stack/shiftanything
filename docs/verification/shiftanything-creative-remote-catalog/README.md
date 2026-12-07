# Catalogo creativo e desktop remoto

> Le immagini fatte sui Mac per questa prova non sono nel repository: i nomi delle immagini qui sotto restano come descrizione a parole di ciò che mostravano.

Il 27 novembre 2026 la build isolata Tauri macOS Apple Silicon ha caricato 538 schede dal catalogo Rust. Il controllo delle 35 voci della foto trova 32 schede: Writer, Calc, Impress e Draw fanno parte di LibreOffice, che appare cercando ciascuno dei quattro nomi. I sette nuovi record riportano licenza, fonte e conteggio GitHub. Le 13 immagini locali coincidono con gli SHA256 in `media-provenance.json`.

- La ricerca «Graphite» restituisce una scheda con logo e anteprima, azione «Apri nel browser» e «Nessun download». Finestra macOS
- La ricerca «Impress» restituisce LibreOffice. UltraVNC appare con il lucchetto di incompatibilità su macOS.
- In «Trova app», «condividere lo schermo in remoto» restituisce Deskreen Community Edition e RustDesk. Il filtro macOS per «VNC» restituisce RustDesk, TigerVNC Viewer e tre strumenti via browser: noVNC, MeshCentral e Apache Guacamole. Condivisione schermo, ricerca VNC
- OpenPencil compare nel profilo Figma di SH*FTER, nel Kit Designer e nelle due classifiche che citano Figma. Il [ciclo Linux x64](../pro-371-linux-openpencil/README.md) verifica i due pacchetti AppImage ammessi. Le tre nuove voci per accesso e condivisione remota hanno fonti ufficiali e restano schede di catalogo.

Il catalogo è salito a 540 schede con Moonlight e Sunshine. Le versioni, le dimensioni per sistema e i conteggi delle stelle provengono da GitHub. Abbiamo controllato anche che i quattro URL di logo e anteprima restituissero PNG. Entrambe le app sono schede di catalogo con link ai rilasci ufficiali e senza ricette native. Le 540 schede generate in italiano e inglese coincidono con il catalogo Rust. [Moonlight 6.2.0](https://github.com/moonlight-stream/moonlight-qt/releases/tag/v6.2.0), [Sunshine 2026.914.233613](https://github.com/SunshineStream/Sunshine/releases/tag/v2026.914.233613).

Per Deskreen Community Edition 3.2.16, il DMG arm64 ufficiale misura 147.505.602 byte e ha SHA-256 `09a3be94f5fa2afc13e9098b8f6ad1f3285cf41f6f7a0de64a529944398d9177`. `codesign --verify --deep --strict` ha accettato `com.deskreen-ce.app`, firmata dal team `3MGY23CG64`. Gatekeeper ha riportato `Notarized Developer ID`. Verifica effettuata sul DMG montato in sola lettura. Restano da provare installazione, avvio, aggiornamento e rimozione dal launcher. [Deskreen 3.2.16](https://github.com/pavlobu/deskreen/releases/tag/v3.2.16).
