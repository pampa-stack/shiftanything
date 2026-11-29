# Controlli delle PR su VPS

Le GitHub Actions sono spente su questa repo, quindi le PR non mostrano nessun controllo. Un timer systemd su VPS2 li fa girare al loro posto e scrive l'esito sulla PR come commit status `vps/*`, con un link al log. Specifica e critica: [specs/controlli-pr-su-vps](../specs/controlli-pr-su-vps/spec.md). Ticket: #33 (test Python dell'agente) e #20 (codice Windows dell'aggiornamento).

## Cosa si vede su una PR

Nove voci sotto «Checks» del commit: `vps/test-python`, `vps/verifica-mcp`, `vps/rust-fmt`, `vps/rust-clippy`, `vps/rust-test`, `vps/wasm`, `vps/windows`, `vps/windows-clippy` e il riassunto `vps/controlli`. Ognuna ha il link «Details» al log completo (un gist segreto: chi ha il link lo legge, quindi niente segreti nei test).

- **verde** con la scritta «già rotto sul ramo base: N»: il passo fallisce, ma con gli stessi errori che ci sono anche nel punto da cui la PR è partita. Non è colpa della PR.
- **rosso**: errori nuovi (la descrizione ne cita uno), o un passo che fallisce senza dire cosa.
- **error**: il passo non è stato eseguito (tempo scaduto, memoria, disco, preparazione fallita). Il giro dopo ci riprova, al massimo 3 volte per commit.
- **giallo (pending)** senza muoversi per più di un'ora: il giro è morto; il successivo lo rifà.

## Cosa controlla e cosa no

| Voce | Cosa fa | Limite |
|---|---|---|
| `test-python` | `unittest discover` su `tools/tests` | con 0 test eseguiti è rosso; i test `.mjs` non girano (niente Node) |
| `verifica-mcp` | `tools/verify_mcp.py` con le ruote fissate nel file | |
| `rust-fmt`, `rust-clippy`, `rust-test` | `fmt --check`, clippy `-D warnings`, test con `--no-fail-fast`, su tutto il workspace (Linux) | |
| `wasm` | `cargo xtask wasm` e clippy per `wasm32` come il job `web` | non fa `packaging/web/package.sh` (serve `trunk`) |
| `windows` | clippy e `cargo test --no-run` del crate Tauri con `windows-lifecycle` per `x86_64-pc-windows-gnu` (ticket #20) | compila e collega, **non esegue** i test Windows; `gnu`, non `msvc` |
| `windows-clippy` | clippy di tutto il workspace per Windows (`gnu`) | |

Non c'è: macOS, FreeBSD, Nix, SonarCloud, la prova PowerShell del file firmato, il controllo dei `.rs` non raggiunti da un `mod`.

## Chi viene controllato

Solo PR con ramo **dello stesso repo** (mai fork) e autore in `CONTROLLI_AUTORI` (predefinito `pampa-stack dependabot[bot]`). Il codice della PR gira solo in contenitori Docker: senza rete, senza segreti, senza capacità, filesystem in sola lettura tranne la sua cartella, `target` e la cache di cargo. Lo script e i comandi sono sempre quelli del ramo principale della copia dedicata.

## Cosa serve sulla macchina (VPS2)

1. Docker, con l'utente del timer (`ubuntu`) nel gruppo `docker`. L'immagine `shiftanything-controlli-pr` (3,6 GB, su `/`) si costruisce da sola alla prima volta e si ricostruisce ogni 7 giorni o quando cambia `deploy/controlli-pr/Dockerfile`: il Rust stabile resta aggiornato.
2. `gh` con il login dell'utente del timer. Bastano gli scope `repo` (status) e `gist` (log). Il login attuale ha anche `workflow`: un token ridotto è meglio.
3. Copia dedicata del repo, mai quella dei worktree di Orca: `gh repo clone pampa-stack/shiftanything /mnt/dati/lavori/shiftanything-controlli`.
4. Spazio: 10 GB liberi su `/mnt/dati` e 6 GB su `/` (dove Docker tiene l'immagine). Sotto soglia il giro esce con codice 6 e non tocca le PR.

## Installare (dopo l'unione della PR)

```bash
sudo cp /mnt/dati/lavori/shiftanything-controlli/deploy/shiftanything-controlli-pr.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now shiftanything-controlli-pr.timer
```

Il timer parte 5 minuti dopo l'avvio e poi 10 minuti dopo la fine di ogni giro. Per fermarlo: `sudo systemctl disable --now shiftanything-controlli-pr.timer`. Gli status già scritti restano.

## Provare a mano

```bash
# una sola PR, senza scrivere niente su GitHub
/mnt/dati/lavori/shiftanything-controlli/deploy/controlli-pr.sh --solo 80 --forza --dry-run
# davvero (scrive gli status e il gist)
/mnt/dati/lavori/shiftanything-controlli/deploy/controlli-pr.sh --solo 80 --forza
journalctl -u shiftanything-controlli-pr.service -n 80 --no-pager   # il giro del timer
```

Se un giro del timer è in corso, la prova a mano esce con codice 3. Codici di uscita: 2 copia mancante, 3 un altro giro in corso, 4 file assenti nel ramo, 5 copia modificata a mano, 6 poco spazio, 7 `gh`, `git` o `docker` non utilizzabili, 8 immagine non costruita.

## Dove sta lo stato

`/mnt/dati/lavori/controlli-pr-stato`: `target/head` e `target/base` (tetto 15 GB ciascuno), `cargo` (cache, tetto 6 GB), `log` (gli ultimi 30 log), `base` (risultati del ramo base, per commit e immagine), `lavoro` (sorgenti della PR in corso, cancellati a fine PR), `giro.lock`. Si può cancellare tutto: il giro dopo riparte a freddo.

## Come sapere se funziona

```bash
gh api repos/pampa-stack/shiftanything/commits/<SHA>/statuses --jq '.[] | "\(.context) \(.state) \(.description)"'
```

## Tempi e spazio misurati

I numeri del primo giro a freddo e del secondo a caldo sono nella descrizione della PR dei controlli (si aggiornano qui dopo l'installazione). Tetti: 45 minuti per passo, 2 ore per PR, 3 ore per giro (`CONTROLLI_TEMPO_PASSO`, `CONTROLLI_TEMPO_PR`, `CONTROLLI_TEMPO_GIRO`); 4 CPU e 8 GB di memoria per contenitore.

## Limiti da conoscere

- Il confronto col ramo base usa righe-chiave dell'output (nome del test, messaggio di clippy senza riga). Un test già rotto sul base che ora fallisce per un motivo nuovo non si vede.
- Gli status `vps/*` li può scrivere chiunque abbia lo stesso token: non sono un controllo obbligatorio affidabile (e il ramo base non ne richiede).
- Il confine di fiducia è l'elenco degli autori: `pampa-stack` è anche l'identità degli agenti.
- La cache di cargo (`registry` e `git`) è condivisa fra le PR; dopo ogni giro dei passi si cancellano i sorgenti già estratti delle dipendenze, così uno sporcato da una PR non passa alla prossima. `CARGO_HOME` (con `bin` e `config.toml`) sta in memoria e muore col contenitore.
- Il test Windows non viene eseguito: compila, passa da clippy e collega, e basta.
