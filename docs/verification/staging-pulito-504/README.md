# Prova dal vivo della #504 nella VM A (staging dei setup)

Punta provata: `eeb913b1` (ramo `f/staging-pulito-504`), dopo la seconda revisione #511:
niente lucchetti né soglie di età. Prima di cancellare una cartella `generic-*`
lo sweep apre OGNI file al suo interno con `share_mode(0)`: se anche uno solo
non si apre (setup ancora vivo), la cartella non si tocca e si riprova al
prossimo avvio. Solo cartelle `generic-*` dentro il proprio staging, per
percorso canonico esatto (staging assoluto sotto la cache del launcher, niente
`..`, niente junction sugli antenati o al posto della voce); le junction non
si seguono mai (controllo reparse point su ogni voce) e lo sweep non le toglie:
la prova toglie le sue per percorso esatto, con `rmdir`.
Binario `verify_windows_generic` costruito su AX42
(`cargo build --release --example verify_windows_generic
--target x86_64-pc-windows-gnu`, `CARGO_TARGET_DIR` nel worktree, dentro
`systemd-run --user --scope`, `flock ~/lavori/cargo.lock` e `nice -n 10`),
consegna con [strumenti/ship-504.sh](strumenti/ship-504.sh) (`ship N`),
SHA-256 controllato nel guest ([built-from-7-generic.txt](built-from-7-generic.txt)).
Ogni sessione di prova dentro `flock ~/lavori/vm-a.lock`, una alla volta;
nessun dialogo cliccato, nessuna cattura. Lo script fallisce (throw) se resta
qualcosa di mio o se la junction viene toccata.

Come la prova della #484 (bozza #499, cartella `punta-2dd4cbec`): stesse
istruzioni d'accesso, console Administrator elevata, launcher girato come utente
standard `W7Std` (creato dalla prova, `reg add HKLM` gli è negato). Solo
l'installatore di prova `hostile_setup.rs` (compilato nel guest, con la marca
NSIS), nessun pacchetto reale, nessuna GUI.

## Esito

Staging contato: `C:\Users\W7Std\AppData\Local\ShiftAnything\staging`,
cartelle `generic-*` prima e dopo ogni esito ([log/staging-504-7.log](log/staging-504-7.log);
[log/staging-504-6.log](log/staging-504-6.log) e [log/staging-504-5.log](log/staging-504-5.log) le punte precedenti).

| Caso | Esito | Staging dopo |
|---|---|---|
| base | cartelle straniere di un altro lavoro in corso (`portmaster`, `cloudcompare`, `librepcb`); mie 0 | mie 0 |
| 1 installa (setup NSIS onesto) | INSTALLATO in 0,4 s | mie 0 |
| 2 installa di nuovo | RIFIUTATO (`already installed`) | mie 0 |
| 3 rimuovi | RIMOSSO, cartella e record tolti | mie 0 |
| 3.5 junction `generic-junction` in staging + avanzo vero con lock libero | sweep `before=3 after=2`: junction intatta (`LinkType=Junction` prima e dopo), destinazione intatta, avanzo tolto | junction intatta |
| 4 zip con due programmi in radice | RIFIUTATO dopo il controllo (`does not have one program at its root`), a handle tenuto aperto | mie 0 |
| 5 setup che lascia un'app aperta (`--stay 200`, gira dall'immagine in staging) | INSTALLATO (su main non c'è il rifiuto per app aperta: è della #484, non mergiata); sweep mentre gira: `before=3 after=3`, cartella intatta (PID 2492, proprietario `W7Std`, throw se la toglie); dopo lo stop + `sweep` (throw se resta): `before=3 after=2` | 1 mentre gira, **0 dopo** |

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
