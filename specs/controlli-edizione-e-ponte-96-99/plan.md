# Piano: edizione dell'elenco e ponte MCP (#96, #99)

Spec: `spec.md` qui accanto. Solo `tools/controlli_pr.py`, i suoi test e `docs/controlli-pr.md`: niente Dockerfile, niente `.github/`.

## Pezzo → cosa lo fa già

| Pezzo | Chi lo fa già | Dove |
|---|---|---|
| Unire due commit senza toccare la cartella di lavoro e dire se ci sono conflitti | `git merge-tree --write-tree` (git 2.38 o più; su VPS2 c'è la 2.43) | integrato in git, nessuna repo da prendere |
| Estrarre un albero, preparare le dipendenze, lanciare un passo in Docker senza rete, scrivere gli status | `tools/controlli_pr.py` (PR #86, già unita) | questa repo |
| Venv con `mcp` fissato | già nel passo `verifica-mcp` | questa repo |

Il codice nuovo è solo colla dentro `controlli_pr.py`: nessuna repo open source da aggiungere.

## Cambi

1. **Un passo che gira sull'unione.** `Step` ottiene il campo `merged` (predefinito falso). Il passo `edizione` (`merged=True`, tipo `unittest`, richiede `cargo`) fa i tre comandi uno dopo l'altro, senza fermarsi al primo rosso, e scrive una riga `FAIL: <comando>` per ognuno che fallisce (diventa la riga-chiave e il testo dello status). Il filtro `shift_catalog` di cargo deve eseguire almeno un test (cerca `test result: ok. N passed` con N > 0 nell'uscita).
2. **L'unione.** Dopo il passaggio sulla testa, `merge_tree(numero, sha, base_ref)` scarica la punta del ramo base, lancia `git merge-tree --write-tree --no-messages <punta> <testa>` e legge l'albero risultante (uscita 1 = conflitto → passo rosso; altro codice = `error`). Si estrae sempre un albero nuovo in `lavoro/unione-<n>` (anche se coincide con la testa: i passi sulla testa possono aver scritto nell'albero), si controlla `Cargo.lock`, si prepara (solo `cargo fetch`, niente ruote) e si usa il `target` della testa, così le dipendenze già compilate si riusano (stesso livello di fiducia degli altri passi della stessa PR).
3. **Niente confronto col ramo base per `edizione` e per i test del ponte.** Una riga `SENZA-CONFRONTO: <cosa>` nell'uscita di un passo che fallisce diventa il motivo del rosso (`Run.reason`): `judge` dà `failure` e il passo esce da `failing`, quindi non si lancia nulla sul punto di partenza.
4. **Il ramo base che si muove.** Il 29 novembre il caso vero è questo (la #80 era verde contro un ramo base senza la #88). La descrizione dello status `vps/edizione` comincia con `unione con <12 caratteri della punta>:`. Per ogni PR con esito già dato (`decide` = `fatto`), se la punta attuale è diversa da quella scritta (o lo status manca), si rifà solo `edizione`, si riscrive il suo status e si ricalcola `vps/controlli` con gli stati degli altri passi già scritti. Se un altro passo risulta ancora `pending` o assente, si scrive solo `edizione`. Il ricontrollo parte solo se il riassunto è `success` o `failure`; non scrive mai `pending` sul riassunto; un `error` dell'edizione si ritenta al massimo 3 volte per punta e non cambia il riassunto. Le PR nuove passano prima dei ricontrolli nel limite `--max-pr`. La punta si legge con un `git ls-remote` per ramo e per giro; quella usata è letta una sola volta con `fetch` e passa a unione, status e confronto.
5. **verifica-mcp.** Lo script resta nel codice del ramo base (mai in quello della PR). Dopo `verify_mcp.py`, se `tools/tests/test_verify_mcp_ponte.py` esiste, lo lancia con un piccolo programma Python del venv (`unittest` come libreria) che esce 1 se `result.skipped` non è vuoto, se i test sono 0 o se uno fallisce, e scrive `SENZA-CONFRONTO: ...`. Senza il file: nessuna differenza di oggi. Per poterlo provare senza Docker lo spezzone è una costante con il Python da usare come parametro.
6. **Preparazione.** `prepare` scarica le ruote solo se almeno un passo del gruppo le chiede e fa `cargo fetch` solo se almeno uno chiede `cargo`.
7. **Documenti.** `docs/controlli-pr.md`: voci da nove a dieci, riga della tabella, limiti nuovi, tempi misurati.

## Prove

- Test offline (`tools/tests/test_controlli_pr.py`, `gh` e `docker` finti, repo git vero): unione diversa dalla testa; conflitto; ramo base che si muove dopo l'esito e rifacimento del solo passo; passo che non entra nel confronto col ramo base; summary ricalcolato; nessun rifacimento se la punta è la stessa.
- Test dello spezzone `verifica-mcp` e dello script `edizione` con programmi finti nel `PATH` (esce 0/1, filtro vuoto, file mancante, test saltato).
- Prova dal vivo: rami usa e getta nel repo con le due rotture, giro a mano con `deploy/controlli-pr.sh --solo N --forza`, status letti con `gh api`, cattura della pagina della PR letta.

## Ritorno indietro

Si toglie il commit. Gli status `vps/edizione` già scritti restano come informazione. Il timer non è installato: nessun servizio da fermare.

## Rischi accettati

- Per ogni PR ogni giro fa un `git fetch` e un `gh api statuses` in più (già fatto per `decide`): 1 chiamata di rete in più per PR e per giro.
- Se il ramo base si muove di continuo (altre PR unite), `edizione` si rifà a ogni giro (10 minuti) per ogni PR aperta: una compilazione di `core` (da misurare). Il tetto `--max-pr` e il tempo di giro lo contengono.
