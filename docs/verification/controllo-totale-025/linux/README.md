# Controllo totale Linux 0.25 — in corso

Ambiente: guest Ubuntu 24.04 x64 isolato, Xvfb. Le prove del catalogo, pacchetti, preferiti, lingua e updater sono state eseguite sulla build Linux x64 0.24.0 da `main` `792705d4`; dopo il merge di `main` `8d087c7e` è stata ricostruita e riprovata la correzione AI. Il controllo registra i limiti delle singole prove e non sostituisce la decisione di release.

| Funzione | Esito |
| --- | --- |
| Catalogo | La scheda Umi-OCR compare nella [ricerca](catalogo-ricerca.png); verifica generale ancora parziale. |
| Filtri e ricerca | La ricerca «umi ocr» restituisce Umi-OCR ([cattura](catalogo-ricerca.png)); il [filtro AI Skills](filtro-ai-skill.png) limita le voci a 73. |
| Installabili qui | Con ricerca Umi-OCR filtra la scheda non installabile ([cattura](catalogo-installabili-vuoto.png)); con GNOME Calculator la include ([cattura](catalogo-installabili.png)). |
| Installa, aggiorna e disinstalla AppImage | OK AniCraft 0.2.1 → 0.3.0 → rimossa: [installata](appimage-installato.png), [aggiornamento disponibile](appimage-disponibile.png), [aggiornata](appimage-aggiornata.png), [rimossa](appimage-rimossa.png). Feed locale controllato con URL ufficiali e pacchetti reali. |
| Installa, aggiorna e disinstalla Flatpak | OK: GNOME Calculator 51.1 installata e rimossa dopo approvazione ([approvazione](flatpak-approvazione.png), [installata](flatpak-installato.png), [rimozione](flatpak-rimuovi.png), [rimossa](flatpak-rimosso.png)). Per provare l’aggiornamento, installata la revisione Flathub ufficiale 51.0 e riallineato manualmente al deployment il record di proprietà del profilo isolato; il launcher ha rilevato la [nuova revisione](flatpak-aggiornabile.png) e aggiornato a [51.1](flatpak-aggiornata.png). La preparazione del record è simulata. |
| Installa, aggiorna e disinstalla archivio | OK Task Explorer `.tar.gz` 2.0.1 → 2.1.0 → rimossa: [installata](archivio-installato.png), [aggiornamento disponibile](archivio-disponibile.png), [aggiornata](archivio-aggiornato.png), [rimossa](archivio-rimosso.png). Feed locale controllato con URL ufficiali e pacchetti reali. |
| AI: installa ed elimina | Su `792705d4` riprodotta [#262](https://github.com/pampa-stack/shiftanything/issues/262) ([errore](ai-errore.png)); su `8d087c7e` il [dialogo si apre](ai-main-corretto.png) senza errore. Con `.codex` simulato e progetto usa e getta: [scelta](ai-main-progetto.png), [installazione](ai-main-installato.png), [gestione](ai-main-gestisci.png), [rimozione](ai-main-rimosso.png); 15 cartelle skill installate e nessuna rimasta. Non prova Codex realmente installato. |
| Preferiti | OK: superpowers compare nei [Preferiti AI](ai-preferiti.png); GNOME Calculator rimane nei [Preferiti dopo riavvio](preferito-riavvio.png) e la rimozione svuota la lista ([cattura](preferito-rimosso.png)). |
| Impostazioni | OK per cambio lingua italiano → inglese: [prima](impostazioni.png), [dopo](settings-en.png). Altre impostazioni non ancora verificate. |
| Updater del launcher | OK controllo senza novità: [cattura](updater-nessuna-novita.png). Build debug 0.24.0 con `SHIFT_UPDATE_CHECK_PROOF=1`, endpoint ufficiale e chiave pubblica di test; nessuna firma o installazione di aggiornamento verificata. |

Conteggio iniziale: 311 app Linux x64 con ciclo verificato (`python3 packaging/release-notes.py origin/main`); nessun nuovo ciclo accreditato.
