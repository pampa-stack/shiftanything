# Prova dal vivo della #504 nella VM A (staging dei setup)

Punta provata: `5d58f882` (ramo `f/staging-pulito-504`), dopo la revisione #511:
`Staged` chiude lucchetto e `held` prima di togliere la cartella; lo sweep
all'avvio (`sweep_staging`) toglie solo cartelle `generic-*` dentro il proprio
staging, per percorso canonico esatto (niente `..`, niente junction sugli
antenati), e solo se il lucchetto è libero o se la cartella senza lucchetto è
più vecchia di un'ora: una cartella di un setup ancora in corso non si tocca,
a nessuna età. La rimozione tiene il `lock` per ultimo, così una metà fallita
si riprova al prossimo avvio. Binario `verify_windows_generic` costruito su AX42
(`cargo build --release --example verify_windows_generic
--target x86_64-pc-windows-gnu`, `CARGO_TARGET_DIR` nel worktree, dentro
`systemd-run --user --scope`, `flock ~/lavori/cargo.lock` e `nice -n 10`),
consegna con [strumenti/ship-504.sh](strumenti/ship-504.sh) (`ship N`),
SHA-256 controllato nel guest ([built-from-6-generic.txt](built-from-6-generic.txt)).
Ogni sessione di prova dentro `flock ~/lavori/vm-a.lock`, una alla volta;
nessun dialogo cliccato, nessuna cattura.

Come la prova della #484 (bozza #499, cartella `punta-2dd4cbec`): stesse
istruzioni d'accesso, console Administrator elevata, launcher girato come utente
standard `W7Std` (creato dalla prova, `reg add HKLM` gli è negato). Solo
l'installatore di prova `hostile_setup.rs` (compilato nel guest, con la marca
NSIS), nessun pacchetto reale, nessuna GUI.

## Esito

Staging contato: `C:\Users\W7Std\AppData\Local\ShiftAnything\staging`,
cartelle `generic-*` prima e dopo ogni esito ([log/staging-504-6.log](log/staging-504-6.log);
[log/staging-504-5.log](log/staging-504-5.log) la punta precedente).

| Caso | Esito | Staging dopo |
|---|---|---|
| base | cartelle straniere di un altro lavoro in corso (`portmaster`, `cloudcompare`, `librepcb`); mie 0 | mie 0 |
| 1 installa (setup NSIS onesto) | INSTALLATO in 0,4 s | mie 0 |
| 2 installa di nuovo | RIFIUTATO (`already installed`) | mie 0 |
| 3 rimuovi | RIMOSSO, cartella e record tolti | mie 0 |
| 3.5 junction `generic-junction` in staging + avanzo vero con lock libero | sweep `before=3 after=2`: junction intatta (`LinkType=Junction` prima e dopo), destinazione intatta, avanzo tolto | junction intatta |
| 4 zip con due programmi in radice | RIFIUTATO dopo il controllo (`does not have one program at its root`), a handle tenuto aperto | mie 0 |
| 5 setup che lascia un'app aperta (`--stay 200`, gira dall'immagine in staging) | INSTALLATO (su main non c'è il rifiuto per app aperta: è della #484, non mergiata); sweep mentre gira: `before=3 after=3`, cartella intatta (PID 1440, proprietario `W7Std`); dopo lo stop + `sweep`: `before=3 after=2` | 1 mentre gira, **0 dopo** |

Pulizia finale ([log/staging-504-remove6.log](log/staging-504-remove6.log)):
`remove` RIMOSSO, cartella e record tolti; resta solo la cartella straniera
viva (`portmaster`, di un altro lavoro: non si tocca). La VM resta senza
residui della prova.

## Note

- Il caso 4 discrimina la chiusura degli handle: il rifiuto arriva dopo
  `finalize`, con `held` aperto; senza la correzione la cartella resterebbe.
- Il caso 5 con la punta precedente (build 5) ha mostrato il buco GRAVE dal
  vivo: `remove_dir_all` ha tolto `lock` e fallito su `setup.exe` ancora in uso,
  lasciando una cartella senza lucchetto che lo sweep doveva tenere per età.
  La punta provata tiene il `lock` per ultimo: cartella intatta mentre gira,
  tolta al primo sweep dopo lo stop.
- La cartella senza lucchetto della punta 5 è stata tolta per percorso esatto
  nel pre-clean (era mia, nessun processo la usava più); senza quell'intervento
  sarebbe andata via da sola oltre l'ora di età.
- Le cartelle straniere vive (`portmaster`, `cloudcompare`) non sono mai state
  toccate dagli sweep: la prova conviveva con un altro lavoro nello stesso staging.
- `log/staging-504-cleanup.log` è un tentativo di pulizia malformato (quoting
  dell'invio, nessun effetto nel guest); sostituito dal controllo in sola
  lettura ([log/staging-504-check.log](log/staging-504-check.log)) e dalle
  rimozioni da file.

## Non provato

MSI; scritture nel registro o fuori cartella (coperte su main dal confronto
top-level già provato altrove); un rifiuto con `accept` del chiamante; il log
del launcher di produzione (l'esempio non ha un logger: il `log::warn!` è nel
codice, qui si vede solo l'effetto). Catture: nessuna, tutto testo.
