# Cicli Linux — linux-e, parte 1: programmi senza finestra (8 dicembre 2026)


Dopo il censimento, il launcher ha imparato a installare e «aprire» i programmi senza finestra ([#358](https://github.com/pampa-stack/shiftanything/issues/358), meccanismo nella [PR #395](https://github.com/pampa-stack/shiftanything/pull/395)): «apri» riesce solo se `GET http://127.0.0.1:<porta><percorso>` risponde con lo stato della ricetta. Ogni programma parte legato a `127.0.0.1` e tiene i suoi dati in una cartella della propria cartella, che l'aggiornamento porta con sé e la rimozione lascia.

Ciclo nativo (`NativeBackend`, profilo usa e getta, guest QEMU/KVM Ubuntu 24.04 x64 con rete): installa la versione precedente, apri (risponde), ferma, aggiorna, apri, ferma, rimuovi. I dati veri creati dall'app (il suo database) e un file e un'impostazione sintetici hanno lo stesso SHA-256 dopo l'aggiornamento e dopo la rimozione (`DATA SAME`, [regola #363](../cicli-linux-026-c/README.md)). Il file installato che differisce fra le versioni è uguale, byte per byte, a quello dell'archivio scaricato a parte. Per ogni versione lo SHA-256 dell'archivio è uguale in quattro fonti: `sha256sum` di un download separato, la ricevuta nel codice, il digest che GitHub pubblica per il file e quello del launcher ([hashes.tsv](memos/hashes.tsv) in ogni cartella). Apertura: nessuna finestra, quindi niente immagini; la prova è la risposta HTTP (`open-old-answer.txt`, `open-new-answer.txt`).

| App | Ciclo | Porta e percorso | Dati tenuti | Referto |
|---|---|---|---|---|
| Memos | 26.11.2 → 26.11.3 | 5230 `/healthz` → 200 | `data/` (database SQLite) | [memos](memos/lifecycle.log) |
| Beszel | v0.21.1 → v0.21.2 | 8090 `/api/health` → 200 | `beszel_data/` | [beszel](beszel/lifecycle.log) |
| ezBookkeeping | v2.1.1 → v2.2.0 | 8080 `/` → 200 | `data/`, `storage/`, `conf/ezbookkeeping.ini` | [ezbookkeeping](ezbookkeeping/lifecycle.log) |
| Backrest | v1.14.0 → v1.14.1 | 9898 `/` → 200 | `data/` | [backrest](backrest/lifecycle.log) |

Non entrano in questa parte: AdGuard Home (la prima partenza chiede l'amministratore, [prova](non-verificate/README.md)), Casdoor (richiede un database MySQL; con SQLite da variabili non parte), Authelia (nessun file di configurazione d'esempio nell'archivio), Docmost (solo immagine Docker), Listmonk (solo beta), Certimate (ZIP).

Versione provata: il codice del commit `7a438da2` (ricette, meccanismo e voce nel manifest di questa PR), con la sonda compilata da quell'albero; i referti qui sotto sono della seconda esecuzione, fatta sul codice finale (la prima, identica nell'esito, è stata scartata). Strumento: [strumento/](strumento/) (`ciclo-servizio.sh` sull'host, `ciclo-servizio-guest.sh` nel guest). La sonda è `archivi-ciclo.rs` del [lotto archivi](../cicli-linux-archivi/strumento/archivi-ciclo.rs), non modificata.
