# Misura del clone `--depth 1` delle 9 app saltate per dimensione (#120)

Misurato il 29 nov 2026 sull'AX42 con le funzioni dello strumento (`resolve_commit` + `fetch_commit`, lo stesso clone di `prepara`: un solo commit, checkout senza link simbolici, hook né LFS), `du -sk` su `.git` e sull'albero intero. Ogni clone è stato cancellato subito dopo.

| App | Tag | GitHub `size` (storia compresa) | `.git` depth 1 | Clone intero | File | Tempo | Volte più piccolo di `size` |
|---|---|---:|---:|---:|---:|---:|---:|
| openclaw | v2026.11.11 | 17,94 GiB | 216 MiB | 1,09 GiB | 65.951 | 43 s | 16,5 |
| hermes-agent | v0.23.5 | 1,51 GiB | 109 MiB | 439 MiB | 27.866 | 15 s | 3,5 |
| langflow | v1.13.4 | 1,68 GiB | 130 MiB | 397 MiB | 11.945 | 13 s | 4,3 |
| orca | v1.4.281 | 3,70 GiB | 110 MiB | 465 MiB | 36.362 | 23 s | 8,1 |
| godot-engine | 4.7.2-stable | 1,90 GiB | 70 MiB | 438 MiB | 13.989 | 17 s | 4,4 |
| apache-superset | 6.1.0 | 1,51 GiB | 141 MiB | 400 MiB | 7.489 | 15 s | 3,9 |
| jan | v0.8.8 | 1,51 GiB | 226 MiB | 509 MiB | 2.770 | 19 s | 3,0 |
| zen | 1.24.3b | 5,66 GiB | 29 MiB | 81 MiB | 3.155 | 5 s | 71,5 |
| infisical | v0.167.17 | 2,02 GiB | 1,04 GiB | 2,50 GiB | 17.686 | 113 s | 0,8 |

Unità: MiB e GiB (potenze di 1024), da `du -sk`; `size` è il campo di GitHub (KB) convertito allo stesso modo.

**Cosa si vede.** Il tetto attuale (`MAX_CLONE_KB` = 1.500.000 KB) confronta il campo `size` di GitHub, che conta tutta la storia, non il clone che lo strumento scarica davvero. Otto app su nove pesano da 81 MiB a 1,09 GiB con `--depth 1`, cioè da 3 a 72 volte meno di `size` (openclaw: 17,94 GiB contro 1,09 GiB). L'unica che resta grande è infisical (2,50 GiB, di cui 1,04 GiB nella cartella `.git`: ci sono file grandi nel commit).

**Proposta di tetto.** Non confrontare `size` di GitHub: misurare il clone dopo il `fetch` e rifiutare l'app se l'albero supera 3 GiB (3.145.728 KB), prima di costruire il prompt. Così entrano tutte e nove (la più grande è 2,50 GiB), e un repo davvero enorme si ferma lo stesso, dopo averlo scaricato ma prima di spendere il modello. Se si preferisce non toccare il controllo prima del clone, alzare `MAX_CLONE_KB` a 20.000.000 farebbe passare tutte e nove (openclaw è la più alta: 18.807.413 KB), ma senza protezione contro un repo grande per la storia e piccolo per davvero, che oggi è escluso a torto. Lo spazio libero richiesto da `prepara` (8 GiB) basta per un clone alla volta; con `--paralleli 3` e infisical fra le tre, tenere almeno 15 GiB liberi.

Non cambio il tetto in questa PR: è una scelta della regia, e le nove app non sono ancora spiegate.
