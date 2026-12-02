# Revisione Claude in sola lettura, PR #17 (28 novembre 2026)

MiniMax M3 aveva finito la quota, quindi vale l'eccezione di Pampa del 23 novembre: revisione di Claude in una sessione nuova, in sola lettura, sul merge e28a959. Testo del rapporto, poi l'esito delle correzioni.

## Rapporto

Nessun difetto Critical o High. Due problemi Medium e due Low. Il merge e28a959 è a posto: il conflitto nei test di `signed.rs` è risolto bene, `plugin_config` è importato e i 6 test sono presenti. Con e senza `windows-lifecycle` non ci sono import inutilizzati né codice morto. Revisione in sola lettura, senza compilare.

1. Medium. `installed_path` lancia `reg.exe` senza `CREATE_NO_WINDOW`. Il launcher in release gira senza console, quindi Windows apre una console per ogni figlio: tre a ogni avvio e tre quando parte l'aggiornamento.
2. Medium. `reg.exe` scrive nella code page OEM (CP850 su Windows italiano), non in UTF-8. Con un utente come `C:\Users\Niccolò` la «ò» diventa U+FFFD, `canonicalize` fallisce, `configure` risponde `installation_unsupported` e quel launcher non si aggiorna più. La prova in VM usava l'utente `ShiftQa`, tutto ASCII.
3. Low. `release-nsis.ps1` controlla `-SourceCommit` solo nel formato e lo scrive nella ricevuta senza confrontarlo con `git rev-parse HEAD` né controllare che il checkout sia pulito.
4. Low. In Windows PowerShell 5.1, con lo stderr catturato, ogni riga che un comando nativo scrive su stderr diventa un errore e `$ErrorActionPreference = 'Stop'` ferma lo script anche con exit 0: `java.exe` in `jsign-sign.ps1` e `cargo.exe` in `release-nsis.ps1`.

Cose controllate che reggono: `on_before_exit(|| {})` su Windows (se `ShellExecute` fallisce il launcher torna in funzione con `cancel_restart`), `trusted_download` con il redirect di GitHub, firma minisign e versione firmata dentro `download()`, i 9 argomenti di `package-tauri-updater.sh` e il nome del setup, il PowerShell 5.1 del resto degli script, `check-setup.py`.

## Correzioni (commit e1ead32)

1. e 2. Il launcher legge il registro con `winreg` 0.55 (MIT, già usato da `artcraft-launcher-native`): i valori restano UTF-16 e non parte nessun processo. Via `reg.exe`, il parser `registry_value` e il suo test, che controllava solo quel parser.
3. `release-nsis.ps1` si ferma se `HEAD` è diverso da `-SourceCommit` o se `git status --porcelain` non è vuoto.
4. I comandi nativi girano con `$ErrorActionPreference = 'Continue'` e decide l'exit code.
