# Prova dal vivo della #484 (confronto per macchina in profondità), VM A, utente standard

Punta provata: `41397aa6` (ramo `f/windows-profondita-445`) più un commit mio (`b4758229`) che aggiunge solo l'esempio `measure_machine_state` (sola lettura) e la sua voce in `Cargo.toml`; il codice della PR non è toccato. Build dal commit pulito, riga `BUILT-FROM` in ogni passo ([built-from-1.txt](built-from-1.txt), `-generic`, `-measure`). Utente `W7Std`, fuori da Administrators (`reg add HKLM` → «Accesso negato»). Nessun UAC, nessun SmartScreen. Il codice `winreg` nuovo **compila** (MSVC in VM, windows-gnu clippy `-D warnings` sull'host) **e gira**.

| Prova | Esito |
|---|---|
| Doop (NSIS) installa/rimuovi dal backend | passa: installato in 2,9 s, rimosso in 0,6 s, nessun resto ([doop/cycle.log](doop/cycle.log)) |
| Restic Browser (zip) | passa ([restic-browser/cycle.log](restic-browser/cycle.log)); **uno zip non passa dal confronto per macchina**: la parte nuova qui non è esercitata |
| Misura (guest quasi vuoto) | 25.016 voci (2.475 valori di registro + 22.541 file/cartelle), 121 chiavi Uninstall, 49 cartelle di primo livello; lettura 150–198 ms (4 letture); due letture di fila identiche (DIFF 0) — [misura.log](misura.log). Tetto 1.000.000: ~7 s per estrapolazione lineare (non misurato) |
| Negativo: setup finto (NSIS, senza elevazione) che scrive `C:\ProgramData\w7probe\dropped.txt`, cartella preesistente non esclusa | **rifiutato**: «wrote for the whole computer (c:\programdata\w7probe\dropped.txt added)… Nothing was kept», cartella dell'utente vuota, nessun record; secondo tentativo: «…dropped.txt changed» — [caso-negativo/negativo-controllo.log](caso-negativo/negativo-controllo.log) |
| Controllo dello stesso setup finto senza scrittura | installato e rimosso (stesso log) |

## Trovato: rifiuto a torto per rumore di Windows
Nel primo giro, il controllo onesto è stato rifiutato: `c:\programdata\whesvc\pool_tags_summary\pool_tags_summary_2026-12-09_20_29_38_925.json added`. È un file che Windows scrive da sé in `ProgramData\Whesvc`, cartella non tra le 7 escluse ([primo-giro](caso-negativo/primo-giro-rifiuto-a-torto.log)). Nelle ore prima ne scriveva uno ogni 31 minuti ([rumore-whesvc.log](caso-negativo/rumore-whesvc.log)); altre cartelle non escluse con scritture di Windows nelle ultime 3 ore: `Microsoft\Windows\AppRepository`, `Microsoft\EdgeUpdate\Log`, `Microsoft\User Account Pictures`. Provando apposta una corsa onesta da 30 s sull'istante atteso (21:00:38) **non** è stata rifiutata: Windows non ha scritto ([corsa-lenta](caso-negativo/corsa-lenta-attraverso-whesvc.log)). Quindi: osservato una volta, non riprodotto a comando; la probabilità cresce con la durata del setup. Proposta: escludere `whesvc` (con motivo) o, meglio, ripetere il confronto una volta prima di rifiutare.

Osservazione: dopo il rifiuto il file scritto nella macchina resta (il launcher non può né deve toglierlo), mentre il messaggio dice «Nothing was kept».

## Non provato (standard user)
Valori di registro HKLM cambiati e file aggiunti dentro cartelle di Program Files esistenti: richiedono scrivere in HKLM/Program Files, negato all'utente standard. La logica è nei test della PR, non dal vivo. Nessuna cattura di finestra: tutto il dato è testo. MSI non offerti.
