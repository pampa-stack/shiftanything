# Misura del clone `--depth 1` delle 9 app saltate per dimensione (#120)

Misurato il 29 nov 2026 sull'AX42 con le funzioni dello strumento (`resolve_commit` + `fetch_commit`, lo stesso clone di `prepara`: un solo commit, checkout senza link simbolici, hook né LFS), `du -sk` su `.git` e sull'albero intero. Ogni clone è stato cancellato subito dopo.

| App | Tag | GitHub `size` (storia compresa) | `.git` depth 1 | Clone intero | File | Tempo |
|---|---|---:|---:|---:|---:|---:|
| openclaw | v2026.11.11 | 18,8 GB | 216 MB | 1,09 GB | 65.951 | 43 s |
| hermes-agent | v0.23.5 | 1,58 GB | 109 MB | 440 MB | 27.866 | 15 s |
| langflow | v1.13.4 | 1,76 GB | 130 MB | 397 MB | 11.945 | 13 s |
| orca | v1.4.281 | 3,88 GB | 110 MB | 465 MB | 36.362 | 23 s |
| godot-engine | 4.7.2-stable | 1,99 GB | 70 MB | 438 MB | 13.989 | 17 s |
| apache-superset | 6.1.0 | 1,59 GB | 141 MB | 400 MB | 7.489 | 15 s |
| jan | v0.8.8 | 1,58 GB | 227 MB | 509 MB | 2.770 | 19 s |
| zen | 1.24.3b | 5,93 GB | 29 MB | 81 MB | 3.155 | 5 s |
| infisical | v0.167.17 | 2,12 GB | 1,07 GB | 2,50 GB | 17.686 | 113 s |

**Cosa si vede.** Il tetto attuale (`MAX_CLONE_KB` = 1.500.000 KB) confronta il campo `size` di GitHub, che conta tutta la storia, non il clone che lo strumento scarica davvero. Otto app su nove pesano da 81 MB a 1,09 GB con `--depth 1`, cioè 2-17 volte meno di `size` (openclaw: 18,8 GB contro 1,09 GB). L'unica che resta grande è infisical (2,50 GB, di cui 1,07 GB nella cartella `.git`: contiene file grandi nel commit).

**Proposta di tetto.** Non confrontare `size` di GitHub: misurare il clone dopo il `fetch` e rifiutare l'app se l'albero supera 3 GB (`3.000.000` KB), prima di costruire il prompt. Così entrano tutte e nove (la più grande è 2,50 GB), e un repo davvero enorme si ferma lo stesso, dopo averlo scaricato ma prima di spendere il modello. Se si preferisce non toccare il controllo prima del clone: alzare `MAX_CLONE_KB` a 20.000.000 farebbe passare tutte e nove (openclaw è la più alta a 18,8 GB), ma senza protezione contro un repo grande per la storia e piccolo per davvero, che oggi è escluso a torto. Lo spazio libero richiesto da `prepara` (8 GiB) basta per un clone alla volta; con `--paralleli 3` e infisical fra le tre, tenere almeno 15 GiB liberi.

Non cambio il tetto in questa PR: è una scelta della regia, e le nove app non sono ancora spiegate.
