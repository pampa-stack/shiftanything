# Controllo totale Linux 0.25 — in corso

Il controllo non è completo e non autorizza la pubblicazione. Ambiente: guest Ubuntu 24.04 x64 isolato, Xvfb; build Linux x64 0.24.0 da `main` (`792705d4`). Il test precedente usava `dffcff8a`; i suoi risultati vanno ripetuti sulla build aggiornata.

| Funzione | Esito |
| --- | --- |
| Catalogo | La scheda Umi-OCR compare nella [ricerca](catalogo-ricerca.png); verifica generale ancora parziale. |
| Filtri e ricerca | La ricerca «umi ocr» restituisce Umi-OCR ([cattura](catalogo-ricerca.png)); altri filtri ancora da verificare. |
| Installabili qui | Con ricerca Umi-OCR filtra la scheda non installabile ([cattura](catalogo-installabili-vuoto.png)); con GNOME Calculator la include ([cattura](catalogo-installabili.png)). |
| Installa, aggiorna e disinstalla AppImage | Da ripetere e distinguere il mirror di prova da download reali. |
| Installa e disinstalla Flatpak | OK: GNOME Calculator 51.1 installata e rimossa dopo approvazione; [approvazione](flatpak-approvazione.png), [installata](flatpak-installato.png), [rimozione](flatpak-rimuovi.png), [rimossa](flatpak-rimosso.png). Aggiornamento non provato. |
| Installa, aggiorna e disinstalla archivio | Task Explorer rimosso (cattura da ripetere); installazione e aggiornamento ancora da ripetere su main aggiornato. |
| AI: installa ed elimina | Con aggiramento di [#262](https://github.com/pampa-stack/shiftanything/issues/262), [errore iniziale](ai-errore.png): inserita una cartella, chiuso e riaperto il dialogo; creata una cartella `.codex` simulata nel profilo per far rilevare il programma. Installazione di superpowers nel progetto ([scelta](ai-progetto.png), [installata](ai-installato.png), [gestione](ai-gestisci.png)); rimozione dal dialogo ([dopo](ai-rimosso.png)), cartelle delle skill assenti. Non prova un’installazione reale di Codex. |
| Preferiti | OK per aggiunta AI: superpowers compare in [Preferiti](ai-preferiti.png); persistenza e rimozione ancora da verificare. |
| Impostazioni | OK per cambio lingua italiano → inglese: [prima](impostazioni.png), cattura dopo da ripetere. Altre impostazioni non ancora verificate. |
| Updater del launcher | OK controllo senza novità: [cattura](updater-nessuna-novita.png). Build debug 0.24.0 con `SHIFT_UPDATE_CHECK_PROOF=1`, endpoint ufficiale e chiave pubblica di test; nessuna firma o installazione di aggiornamento verificata. |

Conteggio iniziale: 311 app Linux x64 con ciclo verificato (`python3 packaging/release-notes.py origin/main`); nessun nuovo ciclo accreditato.
