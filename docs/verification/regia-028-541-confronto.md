# #541: confronto di file con memoria limitata

Banco: VPS1, hostname `vps-builder`, Linux x86_64, 10 dicembre 2026.
Primo comando eseguito:

```sh
pwd && git status --short && git remote -v && git branch --show-current && git log -1 --oneline
```

## Base e controllo dei duplicati

La PR #541 e il ramo remoto `f/archivi-linux-191` puntavano entrambi a
`6137a87f96ad09b0ae1a64b5a0b20fdc34387bd9`. Controllati metadati e commenti
della PR, elenco dei lavori aperti, ricerca delle PR aperte e chiuse sugli
archivi e delle issue sul confronto, riferimenti remoti pertinenti e commit
recenti di `main` su `archive_tree.rs`: nessun fix equivalente trovato.
Il ramo isolato `fix/541-bounded-file-compare` parte direttamente da quella
punta; nessuna scrittura nel ramo del proprietario.

## Modifica

Solo il confronto dei file regolari cambia: dopo gli stessi controlli di
tipo e dimensione, due `BufReader` da 8 KiB confrontano i byte fino a EOF.
La memoria dei buffer è limitata a 16 KiB complessivi, indipendentemente
dalla dimensione dei file. Letture corte con confini diversi funzionano;
`Interrupted` viene ritentato come nella precedente lettura completa.
Gli altri errori I/O restituiscono `false`, mantenendo il rifiuto del
conflitto e il messaggio del chiamante. File identici sono accettati;
file diversi restano un conflitto. Il ramo dei link resta invariato.

Le fixture sono originali, generate dai test: due file normali da
24 KiB + 37 byte con una differenza all'offset 16 KiB + 3. La prova
controlla anche il successo del chiamante per file identici, il rifiuto
nominativo del conflitto senza cambiare il file utente, file vuoti,
dimensioni diverse e file mancante. Un lettore sintetico esercita letture
corte diverse, interruzioni, errori dopo più blocchi su entrambi i lati
ed EOF diversi.

## Verifica e limiti

Compilazioni sequenziali con `CARGO_BUILD_JOBS=2`, `nice -n 10`, modalità
offline e cache Cargo preesistente riutilizzata senza pulizie:
`/mnt/dati/tmp/regia028-546-ci.dyGTGR7s/target`.
La toolchain disponibile è Rust 1.99.1; `/home/ubuntu/.cargo/bin` è stato
aggiunto al PATH dei comandi Cargo perché assente dal PATH iniziale.

Controlli eseguiti:

- `cargo fmt --all --check`: passato.
- `cargo test --offline -p artcraft-launcher-native --lib comparison -- --test-threads=2`:
  passati entrambi i test, nessun fallimento, nessun ignored, 971 test fuori
  dal filtro mirato. Compilazione completata in 6 minuti e 23 secondi;
  esecuzione dei test conclusa senza errori.
- `cargo clippy --offline -p artcraft-launcher-native --all-targets -- -D warnings`:
  **non passato**, exit 101. Rust 1.99.1 segnala quattro
  `needless_borrows_for_generic_args` preesistenti in `carry_user_entry`, alle
  righe 885, 887, 894 e 895 (`map_err(&failed)`). Ripetuto lo stesso comando
  con `archive_tree.rs` esattamente dalla punta originale `6137a87f`: stesso
  exit 101 e stessi quattro errori. Il sorgente corretto è stato poi
  ripristinato byte per byte. Nessuna soppressione del lint o modifica
  estranea al confronto; il limite resta al proprietario della PR.
- `git diff --check`: passato.

Log locali: `/mnt/dati/tmp/regia028-541-comparison-test.log` e
`/mnt/dati/tmp/regia028-541-clippy.log`; riproduzione sulla base in
`/mnt/dati/tmp/regia028-541-clippy-base.log`.

La memoria limitata si verifica dalla struttura dei due buffer: nessuna
prova di saturazione o misura RSS. I test piccoli proteggono la semantica
del confronto; non riproducono l'esaurimento della memoria della vecchia
implementazione. Nessuna prova con immagini, archivi ostili, app reali,
VM o macchine Apple. Suite completa e wasm non eseguiti: il cambiamento
è nel solo modulo nativo Linux e l'incarico richiede controlli mirati.
Gestione dei link e preset esclusi dall'incarico.
