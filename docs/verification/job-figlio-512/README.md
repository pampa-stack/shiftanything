# Prova dal vivo della #512 nella VM A (grazia dopo la fine del job)

Punta provata: codice `38d36611` (ramo `f/job-figlio-512`), poi punta `66486d13`
con la correzione della revisione (conteggio `ActiveProcesses` oltre alla lista;
giri 5 e LIST-5). Driver di prova
`strumenti/verify_windows_hung512.rs` (sorgente nel referto, mai nel codice spedito:
copiato in `crates/native/examples` solo per la build e tolto dopo).
Binari `hung1..4.exe` costruiti su AX42
(`cargo build --release --example verify_windows_hung512 --target x86_64-pc-windows-gnu`,
`CARGO_TARGET_DIR` nel worktree, dentro `systemd-run --user --scope`,
`flock ~/lavori/cargo.lock` e `nice -n 10`), consegnati con
[strumenti/run-512.sh](strumenti/run-512.sh), SHA-256 controllato nel guest
([built-from-1-hung512.txt](built-from-1-hung512.txt),
[built-from-2-hung512.txt](built-from-2-hung512.txt),
[built-from-3-hung512.txt](built-from-3-hung512.txt),
[built-from-4-hung512.txt](built-from-4-hung512.txt);
sorgente driver in `built-from-*-driver.txt`, es.
[built-from-4-driver.txt](built-from-4-driver.txt)).
Ogni sessione di prova dentro `flock ~/lavori/vm-a.lock`, una alla volta;
utente `W7Std`, fuori da Administrators (`reg add HKLM` → «Access is denied»).
Nessun dialogo di sistema cliccato, nessuna cattura: tutto il dato è testo.

Il driver fa la stessa strada di `RealSystem::run` (stesso job object, stessa
lista PID con `QueryInformationJobObject`, stessa `hung` con gli stessi 5 secondi
di grazia) ma con un limite ridotto invece della mezz'ora (90 e 60 s), come il
mandato permette («un tempo ridotto in prova»). Il resto è il codice spedito.

## Esito

| Caso | Esito |
|---|---|
| A: setup finto appeso con figli vivi nel job (limite 90 s) | `REFUSED ... did not finish in half an hour, so the launcher ended it and the programs it started; the job was empty 5 seconds later.` in 98-99 s; nessun superstite ([log/caso-512-3.log](log/caso-512-3.log), [log/caso-512-4.log](log/caso-512-4.log)) |
| B: setup appeso da solo (limite 60 s) | stesso rifiuto in 65-67 s ([log/caso-512-4.log](log/caso-512-4.log)) |
| LIST: nomi nel job a metà corsa, subito dopo la fine, 2 s dopo | `MID PING.EXE,cmd.exe,conhost.exe`, `ENDED ok`, `AFTER` vuoto, `AFTER2` vuoto; 200 ping vivi prima della fine, 0 dopo ([log/caso-512-list.log](log/caso-512-list.log)) |

In tutti i rifiuti dal vivo: niente «Nothing was kept», niente «taken back»
(chi guarda non toglie niente: lo dice chi toglie). La grazia è attesa per
intero (98 s ≈ 90+5, 66 s ≈ 60+5).

## Cosa la prova dice sul sensore

`MID PING.EXE,cmd.exe,conhost.exe` è la lista PID del job vero con i nomi veri
dai PID veri, letta da utente standard: il sensore della #512 funziona su
Windows vero, e la fine del job intero porta via tutto (0 superstiti).

Subito dopo `TerminateJobObject` la lista PID è già vuota, anche con 200
processi appena uccisi (giri 3 e 4) e con dormienti CLR: Windows la svuota
quando avvia la fine, mentre il processo risulta ancora dentro (`IsProcessInJob`
vero, come nel ticket). Di conseguenza un figlio in fine non si vede mai nella
grazia: il fermo (ogni sguardo conta, non solo l'ultimo) è un'assicurazione per
chiusure lente o parziali, provata con i finti; dal vivo la strada percorsa è
«job vuoto» ed è quella giusta, perché niente è sfuggito alla fine.

## Log

- [log/caso-512-1.log](log/caso-512-1.log): 25 figli con `start /min` (non nascono in sessione nascosta) e senza conta.
- [log/caso-512-2.log](log/caso-512-2.log): 200 figli con `start /min` (non nascono) e conta case-sensitive (sempre 0).
- [log/caso-512-3.log](log/caso-512-3.log): 200 figli con `start /b` (nascono davvero: lo provano la sonda 3 e il giro LIST con lo stesso file) ma contati 0; rifiuto «job was empty».
- [log/caso-512-list.log](log/caso-512-list.log): `MID PING.EXE,cmd.exe,conhost.exe` con 200 ping vivi nel job, `ENDED ok`, `AFTER` e `AFTER2` vuoti, 0 superstiti.
- [log/caso-512-4.log](log/caso-512-4.log): 15 dormienti CLR + 50 ping contati vivi prima della fine; rifiuto «job was empty», 0 superstiti.

## Aggiunta alla punta (correzione della revisione)

Giro 5 e LIST-5 con il binario costruito dalla punta (`66486d13`,
[built-from-5-hung512.txt](built-from-5-hung512.txt), SHA-256 `933ca265…f13f95533`,
driver [built-from-5-driver.txt](built-from-5-driver.txt),
[log/caso-512-5.log](log/caso-512-5.log) e [log/caso-512-list5.log](log/caso-512-list5.log)):

- Casi A e B identici al giro 4 (figli vivi prima della fine, 0 superstiti,
  «job was empty»): ora «vuoto» vuol dire lista vuota E conteggio a 0.
- LIST-5: `MID PING.EXE,cmd.exe,conhost.exe,find.exe,powershell.exe,tasklist.exe
  ACT=true`, `ENDED ok`, `AFTER ACT=false`, `AFTER2 ACT=false`. Il conteggio
  (`ActiveProcesses`) funziona dal vivo ed è d'accordo con la lista: pieno a
  metà corsa, zero dopo la fine. I nomi `tasklist.exe` e `find.exe` nel MID sono
  la conta stessa del setup, nata dentro il job.
- La riga della conta (`hung-children.txt`) manca in LIST-5: a 8 secondi il
  setup generava ancora i dormienti e la fine l'ha ucciso prima che scrivesse
  il file; il MID resta la prova dei figli vivi. Nessun dialogo, tutto testo.

## Tentativo a tempo reale (1800 s): tetto del runner

Binario dalla punta (`a5007aa8`, SHA-256 `40e9b778…3c37b226`, hash guest
identico), caso A con limite 1800 s e figli più lunghi della mezz'ora
(`w7hung-real.cmd`, `caso-512-real.ps1`, [log/caso-512-6.log](log/caso-512-6.log)):
il runner della VM ferma ogni job dopo 600 s (`TIMEOUT: job ... did not finish
in 600 s`) e ha ucciso tutto l'albero (65 processi elencati: `hung6.exe`,
`cmd.exe`, `conhost.exe`, ping e dormienti). Controllo dopo: 0 ping ovunque,
nessun superstite della prova (resta solo il noto 2612 di un altro lotto).
La mezz'ora in un solo job non passa da questo relay: valgono i giri a tempo
ridotto (stessa strada, solo il limite cambia).

Interruzione registrata, senza ripetere la prova identica. Rettifica
dell'enunciato precedente: l'opzione di durata esiste ed è documentata nei
sorgenti versionati (`# runner-timeout-secs:` in prima riga dello script
sottomesso: 1500 nei job canali-terzi, 60-900 nel ponte-497). Il job
`w7-512-1796917010`, reso da `caso-512-real.ps1`, NON aveva la direttiva (prime
8 righe: solo commenti): è scattato il default di 600 s, come prova il
[log/caso-512-6.log](log/caso-512-6.log). La ricevuta conclusiva è quel log
più i job versionati con la direttiva; sul runner installato non risulta
(localmente) altra ricevuta e verificarlo è fuori portata (niente contatti).

Richiesta da 2100 s preparata SOLO nei file, non inviata:
`caso-512-real.ps1` ora apre con `# runner-timeout-secs: 2100` (1800 s + 5 s
di grazia + margini); identità driver (`BUILT-FROM`/`.built-from` + SHA),
cleanup dei file relay e attesa host (2700×3 s in `run-512-real.sh`, timeout
guest 2000 s nel caso A) erano e restano adeguati.

Autorizzazione della regia ancora richiesta: inviare il job da 2100 s, e
confermare che il runner installato onori valori oltre i 600 s (1500 è
precedente versionato, 2100 no). Niente da cambiare da questa parte (runner,
bot, policy e contenimento intoccati).

## Giro 7: mezz'ora vera con la direttiva (autorizzato, finestra riservata)

Eseguito su autorizzazione con `# runner-timeout-secs: 2100` in prima riga
([log/caso-512-7.log](log/caso-512-7.log), [built-from-7-hung512.txt](built-from-7-hung512.txt),
SHA-256 `0b935f36…bd05c12`, hash guest identico):
caso A 1800 s → `REFUSED seconds=1865 ... the job was empty 5 seconds later`,
18 dormienti + 50 ping vivi prima della fine, 0 superstiti; caso B 66 s,
stesso rifiuto, 0 superstiti. Tempi reali: 1865,4 s il caso A (1800 + 5 di
grazia + avvio dei figli), 66,8 s il controllo; nessuna scritta «Nothing was
kept» o «taken back»; relay ripulito dai file del giro. La direttiva è onorata
oltre i 600 s.

Cosa è davvero provato: la lista PID e i nomi dal vivo (`MID ... ACT=true`);
la fine del job intera porta via tutto (0 superstiti, anche con 65 processi e
con l'uccisione esterna del runner); la grazia è attesa per intero; lista vuota
E conteggio a 0 danno «job was empty», senza «Nothing was kept» né «taken
back»; ogni ramo «still running» (nomi, fermo, lista illeggibile, fine
fallita) è provato con i finti, che falliscono senza la modifica.

## Percorsi MSI e ZIP (giri 8-9, solo funzione; ammissione a parte)

Giro 8: entrambi i casi falliscono subito (`Run only in the disposable Windows
verification VM`) perché l'esempio vuole `SHIFT_WINDOWS_MSI_QA=disposable-vm`
nel proprio ambiente e `w7common.ps1` la mette solo nella shell elevata che
lo legge, non nel figlio W7Std ([log/caso-512-zip-8.log](log/caso-526-zip-8.log),
[log/caso-512-msi-8.log](log/caso-526-msi-8.log)). Primo errore registrato.
Niente installato, nessuno stato. Correzione con il modello del giro 504
(`set ...&` in riga) senza toccare i guard.

Giro 9 ([log/caso-512-zip-9.log](log/caso-526-zip-9.log),
[log/caso-512-msi-9.log](log/caso-526-msi-9.log)): lo ZIP installa e rimuove
(`PASS install LocalSend ... version=1.19.0`, `PASS remove LocalSend`);
l'MSI DeskFlow rifiuta per utente (`Windows Installer stopped with code 1603`)
e la rimozione non trova niente. Entrambi passano per `verify_windows_generic`,
che costruisce il pacchetto dai parametri: provano la FUNZIONE
(`install_zip`, `install_msi`, macchina condivisa con la #512), non
l'ammissione. DeskFlow+MSI e LocalSend+ZIP non sono coppie ammesse in questo
albero (nessuna ricetta/recevuta MSI per DeskFlow, nessuna voce ZIP firmata):
i byte genuini non autorizzano l'offerta.

Verifica in sola lettura della catena ammessa (nessun invio, nessuna build,
nessun contatto con relay/VM oltre la lettura):
- ZIP: nessuna voce offerta. `windows_zips.rs` ha `APPS` e `RECEIPTS` vuoti;
  il percorso per-app richiede `reviewed_assets` e per LocalSend non c'è voce
  firmata in-tree per alcuno zip (solo il json 026, non versionato). Prerequisito
  mancante: ricette+ricevute ZIP firmate (lotto C non unito). Con questo albero
  nessun collaudo ZIP dal launcher reale rientra nel mandato.
- MSI: voci offerte con digest esatto in-tree per handy (v0.10.2, `Handy_...msi`
  + SHA-256, ricetta `publisher(cjpais/Handy)`), duplicati e normcap; digest
  confermato a monte per handy (release v0.10.2 non-prerelease con l'asset,
  32_935_936 byte). Manca solo il file: nessun MSI ammesso è presente nel
  relay (ci sono solo DeskFlow/GanttProject, non ammessi). Prerequisito
  mancante: il pacchetto (nuovo scaricamento a monte, fuori dai «pacchetti già
  presenti»).
Pulizia: file relay dei giri rimossi dagli script; nel guest la rimozione ZIP
ha tolto record e cartella, l'MSI non ha installato niente, sweep eseguito.

Attestazione pulizia giro 9 (sonda sola lettura+rimozione mirata, nessun nuovo
install): prima 9 cartelle staging (2 mie + 7 altrui), nessun `msiexec`
attivo; rimosse per percorso esatto solo
`generic-localsend-9504-1796934545480746400` e
`generic-deskflow-2036-1796934555846947500`; dopo restano esattamente le 7
altrui (normcap, portmaster, sniffnet, vikunja) e nessun
`generic-proof-*.json`. Residui altrui intatti, nessuna pulizia
indiscriminata.

## Solo controllo sui banchi Shift: MSI ammesso senza file, ZIP senza voce

Su ordine regia, cercati solo nei registri/cache del progetto Shift su AX42
(checkout main, `~/.cache`, `~/.local/share`, `/var/tmp/shift-024-serve`,
worktree; relay escluso, niente invii, niente build): nessun file MSI del
progetto. I file dei lotti non sono sul banco (le VM usa-e-getta li hanno
portati via; in `/tmp` ci sono solo sonde di altri lotti, intoccate).

Rettifica del lotto (20:41Z): WordCraft/KeePassXC/draw.io NON sono il lotto
#552; i loro pin in `reviewed_assets` sono esempi di ricette già presenti a
`592f4a20`, non prove del ramo. Le sei del lotto, per `5ffd27c4` (lotto
`a908e119`, AX42-3 «sei cicli chiusi», fuori da questo ramo e da `main`),
sono dbx (v0.6.76), geolibre (v3.11.0), markflowy (v1.4.1), nightingale
(v1.4.1), owncloud-client (v7.2.0) e wealthfolio (v3.13.1), con ricette e
ricevute MSI, voci di test e referti di ciclo. Un digest in-tree non equivale
alla firma di una nuova edizione.
La catena è intera tranne il file: per un collaudo dal launcher reale manca
solo il pacchetto sul banco (nuovo scaricamento a monte non autorizzato).

Per ZIP non c'è voce offerta da verificare: `windows_zips.rs` ha ricette e
ricevute vuote, nessun digest in-tree. Prerequisito mancante: ricette+ricevute
ZIP firmate (lotto C non unito).

## Non provato

MSI e ZIP dal launcher reale (catena documentata sopra ma file assente per MSI
e voce assente per ZIP, invio non autorizzato; il driver non passa da
`install`: l'incarto è coperto dai test);
il caso «ancora vivo» nominato nel rifiuto (dal vivo irraggiungibile di
proposito: niente nel job sopravvive alla fine del job; i rami sono provati
con i finti `survives_end`, `empty_then_seen`, `mid_grace`, `unreadable_from`,
`stops_quietly`). La mezz'ora vera è provata nel giro 7 sopra (con la
direttiva 2100 s, dopo il blocco del giro 6 senza direttiva).

## Note

- `start /min` non genera processi in sessione nascosta (conta 0 anche con
  200 lanci); con `start /b` i figli nascono e stanno nel job (prova 3).
- `ping_count=0` dei giri 2 e 3 era un errore di conta (`find` sensibile alle
  maiuscole su `PING.EXE`); corretto con `find /i` nel giro 4. Nel giro 3 i
  200 figli c'erano davvero (stesso file del giro LIST).
- Il `ping -n 600` e i dormienti CLR muoiono tutti alla fine del job.
- Resta un `powershell.exe` di `W7Std` (pid 2612, dal 12/09 ore 16:04, del lotto
  `w7staging` della #511: toglie una junction): non è di questa prova e non è
  stato toccato.
- Il giro 1 con record `built-from` sbagliato è solo `BUILT_FROM_MISMATCH`
  (nessun caso partito); il primo giro buono è sempre `BUILT-FROM` con lo SHA
  del binario uguale a quello dell'host.
- `LEFTOVER_W7STD count=1` del giro LIST è il pid 2612 di un altro lotto
  (`w7staging` della #511, una `Remove-Item` appesa dal giorno prima):
  non è di questa prova e non è stato toccato.
