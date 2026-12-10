# Prova dal vivo della #504 nella VM A (staging dei setup)

Disegno dopo la quarta revisione #511 (quella che conta, tre regole): a fine
setup non si cancella più nulla mentre il setup può essere vivo (la rimozione
del proprietario usa lo stesso controllo dello sweep e lascia tutto allo sweep
se un file è in uso); lo sweep all'avvio tocca solo cartelle `generic-*` più
vecchie di 24 ore, e qualsiasi errore di apertura esclusiva (`share_mode(0)`,
diniego compreso) vale «in uso: non toccare»; se una voce è un reparse point
la cartella intera si salta, senza provare a rimuoverla. Solo cartelle
`generic-*` dentro il proprio staging, per percorso canonico esatto (staging
assoluto sotto la cache del launcher, niente `..`, niente junction sugli
antenati); le junction non si seguono mai e una cartella che ne contiene una
resta intatta (la prova toglie le sue per percorso esatto, con `rmdir`). Niente
lucchetti né codice per altro: tolto ciò che non serviva più.

Punta provata: codice `ced0dd29`, script `a51c2016`, binario build 10
(`built-from-10-generic.txt`, SHA-256 `ce8aabc8…fc1c47fa0e`).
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
cartelle `generic-*` prima e dopo ogni esito ([log/staging-504-10.log](log/staging-504-10.log);
[log/staging-504-7.log](log/staging-504-7.log), [log/staging-504-6.log](log/staging-504-6.log)
e [log/staging-504-5.log](log/staging-504-5.log) le punte precedenti).

| Caso | Esito | Staging dopo |
|---|---|---|
| base | cartelle straniere di un altro lavoro in corso (`portmaster`, `cloudcompare`, `librepcb`); mie 0 | mie 0 |
| 1 installa (setup NSIS onesto) | INSTALLATO (throw se resta una mia) | mie 0 |
| 2 installa di nuovo | RIFIUTATO (`already installed`, throw se resta una mia) | mie 0 |
| 3 rimuovi | RIMOSSO, cartella e record tolti (throw se resta una mia) | mie 0 |
| 3.5 avanzo vero backdatato di 2 giorni + junction `generic-junction` in staging (destinazione backdatata) | sweep `before=3 after=2`: avanzo tolto (throw se resta), junction saltata intera senza seguirla (throw se tolta o se la destinazione è toccata); la prova la toglie poi per percorso esatto con `rmdir` | mie 0, destinazione intatta |
| 4 zip con due programmi in radice | RIFIUTATO dopo il controllo (`does not have one program at its root`, throw se resta una mia) | mie 0 |
| 5 setup che lascia un'app aperta (`--stay 200`, gira dall'immagine in staging) | INSTALLATO; cartella viva lasciata dal proprietario (throw se manca: a fine setup non si toglie nulla mentre è vivo); sweep da fresca: intatta; backdatata di 2 giorni mentre gira: intatta (regola in-uso, throw se la toglie); dopo lo stop con la junction dentro: intatta (regola reparse, throw se la toglie o tocca); tolta la junction e ribackdatata: via al primo sweep (`before=2 after=1`, throw se resta) | 1 mentre gira o con junction, **0 dopo** |

Pulizia finale ([log/staging-504-remove10.log](log/staging-504-remove10.log),
controllo in sola lettura [log/staging-504-check10.log](log/staging-504-check10.log)):
`remove` RIMOSSO, cartella e record tolti; resta solo la cartella straniera
viva (`portmaster`, di un altro lavoro: non si tocca). La VM resta senza
residui della prova.

## Note

- Il caso 4 discrimina la chiusura degli handle: il rifiuto arriva dopo
  `finalize`, con `held` aperto; senza la correzione la cartella resterebbe.
- Il caso 5 prova la regola 1 dal vivo: la rimozione del proprietario trova il
  file in uso e lascia l'intera cartella (throw se manca dopo l'installazione).
- Il caso 5 backdatato mentre gira prova la regola 2 dal vivo: l'età da sola
  non basta, il `share_mode(0)` negato tiene la cartella.
- Il caso 5 dopo lo stop con la junction dentro prova la regola 3 dal vivo:
  cartella vecchia e file liberi, ma il reparse point la tiene intera.
- La junction in cima allo staging (caso 3.5) non è una cartella vera e lo
  sweep la salta per disegno (`staging_target` scarta le voci non reali): il
  primo giro di prova se l'aspettava tolta ed è fallito con `JUNCTION_STRANDED`
  a destinazione intatta, il che prova il rilevamento; la prova la toglie poi
  per percorso esatto.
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
