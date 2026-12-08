# Setup .exe su Windows e cicli (lotto W2, 0.26)

Cicli sulla VM Windows A (Windows 11 x64, Administrator, relay locale) delle app con un setup `.exe` Inno Setup o NSIS, mai verificate su Windows x64. La ricetta è in `crates/core/src/windows_setups.rs` e `crates/native/src/setup_exe.rs`; la regola in `docs/install-sources.md`.

**Esito: 8 verificate** (Windows x64 da 108 a 116). Ogni ciclo passa dal motore del launcher (`NativeBackend`, esempio `verify_windows_msi`, compilato nel guest dal codice del ramo): installa la versione precedente, apre, aggiorna, riapre, rimuove.

| App | Versioni | Famiglia | Build (commit) |
|---|---|---|---|
| [Vibe](vibe-transcribe/cycle.log) | 3.3.8 → 3.4.0 | NSIS | 9 (ae948c53) |
| [Orca](orca/cycle.log) | 1.4.296 → 1.4.297 | NSIS | 4 (3c56052a) |
| [Mister Download Manager](mister-download-manager/cycle.log) | 0.5.0 → 0.5.2 | Inno | 9 (ae948c53) |
| [Super Productivity](super-productivity/cycle.log) | 20.2.0 → 20.3.2 | NSIS | 4 (3c56052a) |
| [AiderDesk](aiderdesk/cycle.log) | 0.94.0 → 0.95.0 | NSIS | 5 (85276452) |
| [Joplin](joplin/cycle.log) | 3.7.22 → 3.7.24 | NSIS | 6 (45f54ad6) |
| [OpenMausBot](openmausbot/cycle.log) | 0.1.197 → 0.1.198 | NSIS | 6 (45f54ad6) |
| [Sigil](sigil/cycle.log) | 2.8.1 → 2.8.6 | Inno | 9 (ae948c53) |

**Il digest.** Ogni pacchetto ha il digest che la pagina della release pubblica (`sha256:` nell'elenco degli asset); il verificatore lo confronta col file scaricato (`VERIFIED … bytes=… sha256=…` nei log) e le ricevute della tabella portano nome, byte e SHA-256. Le app per cui una delle due versioni non pubblica il digest non si contano (Geany 2.0.0).

**Per utente, mai per macchina.** Ogni ciclo fa uno snapshot di HKLM, Program Files, ProgramData, Menu Start di tutti gli utenti e servizi prima e dopo (`SCOPE_NEW`, `SCOPE_MACHINE_NEW=0`): le otto scrivono solo nella cartella del launcher e nel registro dell'utente (`HKCU Uninstall`), e dopo la rimozione tutto torna come prima (`SCOPE_MACHINE_NEW=0 SCOPE_USER_NEW=0`, `INSTALL_FOLDER_LEFT=False`). La setup gira con `__COMPAT_LAYER=RunAsInvoker`: nessuna elevazione nascosta.

**Dati dell'app.** L'app stessa crea i suoi file aprendosi (come nei cicli C-026); il log elenca nome, byte e SHA-256 dopo la prima apertura, dopo l'aggiornamento e dopo la rimozione. Dove `DATA_AFTER_UPDATE_SAME=False`, la differenza è solo di ciò che mette la setup, non dei dati dell'app: il collegamento nel Menu Start (rifatto dalla setup nuova) e la copia dell'installer che la setup salva per l'aggiornamento automatico (`<app>-updater\installer.exe`); dopo la rimozione sparisce il collegamento e, per Orca, le copie del programma che l'app aveva fatto nella sua cartella locale. Le righe esatte sono in [differenze-dati.txt](differenze-dati.txt). I dati dell'app (impostazioni, database) restano dove l'app li ha messi. Le funzioni oltre l'apertura non sono provate.

**Catture.** Della sola finestra dell'app, fatte dal guest (`CopyFromScreen`), lette una a una prima del commit. Vibe: le due catture sono uguali (la finestra non mostra la versione: la prova è il log). Sigil, Mister Download Manager: la prima mostra l'avviso di versione nuova dell'app. Un avviso di Windows Security (il firewall che chiede per il server di AiderDesk) non è dell'app: il passo `Win` lo chiude senza rispondere (`SYSTEM_PROMPT_CLOSED`).

## Provate e non contate

| App | Perché |
|---|---|
| Clash Verge Rev | la setup scrive HKLM, un servizio in ProgramData e il Menu Start di tutti: per macchina |
| Xournal++ | Program Files e HKLM: per macchina |
| BleachBit | senza elevazione la setup esce con 666660 |
| ActivityWatch (tauri) | app da vassoio: nessuna finestra da catturare ([log](non-verificate/)) |
| Openscreen | finestra trasparente: la cattura mostra ciò che sta dietro ([log](non-verificate/openscreen/cycle.log)) |
| OpenHands Agent Canvas | il ciclo passa, ma la 1.49.0 si apre con un errore di avvio dei servizi ([log](non-verificate/openhands-canvas/cycle.log)) |
| Paseo, Jan | l'aggiornamento: la setup NSIS esce con codice 2 e lascia una copia a metà ([Paseo](non-verificate/paseo/cycle.log), [Jan](non-verificate/jan/cycle.log)); il launcher lo dice |
| OpenWhispr | la finestra non si trova in questa VM ([log](non-verificate/openwhispr/cycle.log)) |
| Geany, Filee, CopyQ, Notepad Next | Geany: 2.0.0 senza digest; Filee: né Inno né NSIS; CopyQ: nessuna scheda-ricetta nel codice; Notepad Next: già provata e non verificata |

## Strumenti

[strumenti](strumenti): `w2common.ps1` (passi comuni, snapshot di ambito), `make-probe.py` (sonda: installa e rimuove a mano con gli stessi interruttori e scrive cosa ha toccato), `make-jobs.py`, `make-config.py`, `add-setup-app.py` (riga e ricevute nella tabella), `cycle.sh`, `build-job.ps1`, configurazioni in [apps-config](apps-config).

## Limiti

La VM non ha .NET: le app che lo richiedono non si provano. La VM è condivisa con altri lavori: i job hanno il prefisso `w2-`. Il launcher 0.26.0 era installato e in primo piano durante i cicli. Una setup che ha lasciato file propri nella cartella (non registrati) fa rifiutare una nuova installazione sopra: il launcher lo dice e non cancella niente che non abbia messo.
