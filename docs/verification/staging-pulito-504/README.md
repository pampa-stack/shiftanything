# Prova dal vivo della #504 nella VM A (staging dei setup)

Versione minima dopo la quinta revisione #511: a fine setup non si cancella
più niente (né codice né lucchetti da togliere: tolti); resta solo lo sweep
all'avvio, solo cartelle `generic-*` più vecchie di 24 ore, apertura in sola
lettura con `share_mode(0)` (un file a sola lettura non blocca), qualsiasi
errore o reparse point — anche su file — e la cartella intera si salta. Solo
cartelle `generic-*` dentro il proprio staging, per percorso canonico esatto
(staging assoluto sotto la cache del launcher, niente `..`, niente junction
sugli antenati); le junction non si seguono mai (la prova toglie le sue per
percorso esatto, con `rmdir`).

Punta provata: codice `7b35bcf9`, script `4c8e4062`, binario build 12
(`built-from-12-generic.txt`, SHA-256 `f3ed0525…47eb4`).
Binario `verify_windows_generic` costruito su AX42
(`cargo build --release --example verify_windows_generic
--target x86_64-pc-windows-gnu`, `CARGO_TARGET_DIR` nel worktree, dentro
`systemd-run --user --scope`, `flock ~/lavori/cargo.lock` e `nice -n 10`),
consegna con [strumenti/ship-504.sh](strumenti/ship-504.sh) (`ship N`),
SHA-256 controllato nel guest ([built-from-12-generic.txt](built-from-12-generic.txt)).
Ogni sessione di prova dentro `flock ~/lavori/vm-a.lock`, una alla volta;
nessun dialogo cliccato, nessuna cattura. Lo script fallisce (throw) se resta
qualcosa di mio o se una junction viene toccata. La prova gira solo sweep:
nessun setup, solo cartelle piantate per percorso esatto e backdatate.

Come la prova della #484 (bozza #499, cartella `punta-2dd4cbec`): stesse
istruzioni d'accesso, console Administrator elevata, verificatore girato come
utente standard `W7Std` (creato dalla prova, `reg add HKLM` gli è negato).
Nessun pacchetto reale, nessuna GUI.

## Esito

Staging contato: `C:\Users\W7Std\AppData\Local\ShiftAnything\staging`,
solo sweep ([log/staging-504-12.log](log/staging-504-12.log);
[log/staging-504-10.log](log/staging-504-10.log) e precedenti le punte con gli esiti).

| Caso | Esito | Staging dopo |
|---|---|---|
| base | 4 cartelle straniere vive di altri lavori (`normcap`, `portmaster`, `sniffnet`, `vikunja`); mie 0 | mie 0, straniere intatte |
| sweep 1 (`before=10 after=8`) | `504a` libera e vecchia tolta; `504b` a sola lettura tolta (non blocca); `504c` con junction dentro, `504d` con file tenuto aperto senza condivisione, `504e` fresca e `generic-junction` in cima: intatte; straniere intatte (throw a ogni violazione) | mie 4 |
| sweep 2 (`before=8 after=6`) | tolta la junction interna e ribackdatata, chiuso l'handle: `504c` e `504d` via (destinazioni intatte); `504e` fresca e `generic-junction` intatte | mie 2 |
| sweep 3 (`before=6 after=5`) | `504e` backdatata: via; `generic-junction` ancora saltata a destinazione intatta, poi tolta per percorso esatto con `rmdir` | mie 0 |

Controllo in sola lettura ([log/staging-504-check12.log](log/staging-504-check12.log)):
restano solo le 4 cartelle straniere vive (di altri lavori: non si toccano).
La VM resta senza residui della prova.

## Note

- La versione minima non cancella più niente a fine setup: i casi di esito
  (installa, rifiuto, rimozione) non si provano più dal vivo, resta solo lo
  sweep su cartelle piantate.
- Il `504b` a sola lettura prova dal vivo che l'apertura in sola lettura non
  blocca: senza, il diniego terrebbe la cartella.
- Il `504d` col file tenuto aperto senza condivisione prova la regola in-uso
  dal vivo: l'età da sola non basta, il `share_mode(0)` negato tiene la cartella.
- Il `504c` con la junction dentro prova la regola reparse dal vivo: cartella
  vecchia e file liberi, ma il reparse point la tiene intera.
- La junction in cima allo staging non è una cartella vera e lo sweep la salta
  per disegno (`staging_target` scarta le voci non reali); la prova la toglie
  poi per percorso esatto.
- I primi due giri di questa punta sono falliti con `COMMON_SHA_MISMATCH` per
  un refuso di un carattere nell'hash atteso nello script (colpa mia, già
  corretto e committato); nessun effetto nel guest.
- Le cartelle straniere vive (`normcap`, `portmaster`, `sniffnet`, `vikunja`)
  non sono mai state toccate dagli sweep: la prova conviveva con altri lavori
  nello stesso staging.
- `log/staging-504-cleanup.log` è un tentativo di pulizia malformato (quoting
  dell'invio, nessun effetto nel guest); sostituito dal controllo in sola
  lettura ([log/staging-504-check.log](log/staging-504-check.log)) e dalle
  rimozioni da file.

## Non provato

MSI; scritture nel registro o fuori cartella (coperte su main dal confronto
top-level già provato altrove); un rifiuto con `accept` del chiamante; il log
del launcher di produzione (l'esempio non ha un logger: il `log::warn!` è nel
codice, qui si vede solo l'effetto). Catture: nessuna, tutto testo.
