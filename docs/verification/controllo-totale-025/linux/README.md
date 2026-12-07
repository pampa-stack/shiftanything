# Controllo totale Linux 0.25 — in corso

Il controllo non è completo e non autorizza la pubblicazione. Ambiente: guest Ubuntu 24.04 x64 isolato, Xvfb; build Linux x64 0.24.0 da `main` (`792705d4`). Il test precedente usava `dffcff8a`; i suoi risultati vanno ripetuti sulla build aggiornata.

| Funzione | Esito |
| --- | --- |
| Catalogo | Da ripetere su main aggiornato. |
| Filtri e ricerca | Da ripetere. |
| Installabili qui | Da ripetere. |
| Installa, aggiorna e disinstalla AppImage | Da ripetere e distinguere il mirror di prova da download reali. |
| Installa, aggiorna e disinstalla Flatpak | Non completato: guest bloccato durante l'installazione. |
| Installa, aggiorna e disinstalla archivio | Da verificare. |
| AI: installa ed elimina | Da verificare. |
| Preferiti | Da verificare. |
| Impostazioni | Da verificare. |
| Updater del launcher | Da verificare. |

Conteggio iniziale: 311 app Linux x64 con ciclo verificato (`python3 packaging/release-notes.py origin/main`); nessun nuovo ciclo accreditato.
