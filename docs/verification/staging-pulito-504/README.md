# Prova dal vivo della #504 nella VM A (staging dei setup)

Punta provata: `87da1722` (ramo `f/staging-pulito-504`), con la correzione: `Staged`
chiude `held` prima di `remove_dir_all`, la cartella che resta va nel log e la
pulizia all'avvio (`sweep_staging`, solo `generic-*` dello staging proprio, per
percorso esatto) la toglie. Binario `verify_windows_generic` costruito su AX42
(`cargo build --release --example verify_windows_generic
--target x86_64-pc-windows-gnu`), `CARGO_TARGET_DIR` nel worktree, dentro
`systemd-run --user --scope` e `nice -n 10`; consegna con
[strumenti/ship-504.sh](strumenti/ship-504.sh), SHA-256 controllato nel guest
([built-from-4-generic.txt](built-from-4-generic.txt)). Ogni sessione di prova
dentro `flock ~/lavori/vm-a.lock`, una alla volta; nessun dialogo cliccato,
nessuna cattura.

Come la prova della #484 (bozza #499, cartella `punta-2dd4cbec`): stesse
istruzioni d'accesso, console Administrator elevata, launcher girato come utente
standard `W7Std` (creato dalla prova, `reg add HKLM` gli è negato). Solo
l'installatore di prova `hostile_setup.rs` (compilato nel guest, con la marca
NSIS), nessun pacchetto reale, nessuna GUI.

## Esito

Staging contato: `C:\Users\W7Std\AppData\Local\ShiftAnything\staging`,
cartelle `generic-*` prima e dopo ogni esito ([log/staging-504.log](log/staging-504.log)).

| Caso | Esito | Staging dopo |
|---|---|---|
| base | cartella staging assente | `COUNT=0 (no dir)` |
| 1 installa (setup NSIS onesto) | INSTALLATO in 0,6 s | 0 |
| 2 installa di nuovo | RIFIUTATO (`already installed`) | 0 |
| 3 rimuovi | RIMOSSO, cartella e record tolti | 0 |
| 4 zip con due programmi in radice | RIFIUTATO dopo il controllo (`does not have one program at its root`), a handle tenuto aperto | 0 |
| 5 setup che lascia un'app aperta (`--stay 200`, gira dall'immagine in staging) | INSTALLATO in 0,5 s (su main non c'è il rifiuto per app aperta: è della #484, non mergiata); cartella resta finché il file è aperto (PID 9140, proprietario `W7Std`, immagine `...\staging\generic-w7staging-…\setup.exe --stay 200`) | 1 mentre gira, **0 dopo lo stop + `sweep`** (`SWEEP before=1 after=0`) |

Pulizia finale ([log/staging-504-remove.log](log/staging-504-remove.log)):
`remove` RIMOSSO, cartella dell'account tolta, record tolto,
`staging-generic-count=0`. La VM resta senza residui della prova
(cartella, record, file `generic-proof-*.json`).

## Note

- Il caso 4 è quello che discrimina: il rifiuto arriva dopo `finalize`,
  con `held` aperto. Senza la correzione la cartella resterebbe su disco
  (Windows nega la cancellazione del file tenuto aperto); qui è sparita.
- Il caso 5 mostra il percorso del ticket: cancellazione fallita (file in uso)
  e cartella ripresa al prossimo avvio (`sweep`).
- `log/staging-504-cleanup.log` è un tentativo di pulizia malformato (quoting
  dell'invio, nessun effetto nel guest); sostituito dal controllo in sola
  lettura ([log/staging-504-check.log](log/staging-504-check.log)) e dalla
  rimozione da file ([strumenti/remove-504.ps1](strumenti/remove-504.ps1)).

## Non provato

MSI; scritture nel registro o fuori cartella (coperte su main dal confronto
top-level già provato altrove); un rifiuto con `accept` del chiamante; il log
del launcher di produzione (l'esempio non ha un logger: il `log::warn!` è nel
codice, qui si vede solo l'effetto). Catture: nessuna, tutto testo.
