# Specifica: schema `agent` (API, CLI, MCP) per ogni app

Ticket: pampa-stack/shiftanything#13, prima parte. Il resto (421 controlli a lotti di 50) parte dopo, in lavori separati.

## Stato di partenza (letto da `crates/core/curated.json`, 591 schede)

`agent` è un oggetto `{kind, source}`: api 85, cli 48, mcp 37, `unknown` 421. Tutte le 170 voci note hanno una fonte e una `review.date` (2026-11-26, 27 o 28). Nessuna ha data propria, tipo di accesso (`auth`) o indicazione «ufficiale».

## Forma nuova

`agent` è un elenco. Tre stati, tutti distinguibili:

| Stato | Forma |
|---|---|
| Non ancora controllato | `[]` |
| Controllato, niente trovato | `[{"kind":"none","source":URL,"verified_at":"AAAA-MM-GG"}]`, unica voce |
| Controllato, trovato | una o più voci `api`, `cli`, `mcp` |

Voce `api`, `cli`, `mcp`: `kind`, `official` (bool), `source` (https, documentazione), `verified_at`, `auth` (`none`, `key`, `oauth`). Un MCP con `official: false` ha anche `repo` (https), `stars` (intero), `license` (testo corto).

Regole di coerenza, uguali in schema, script di unione e Rust: `none` è l'unica voce dell'app; due voci non hanno lo stesso `kind` e la stessa `source`; `source` e `repo` sono URL https ASCII di al massimo 300 caratteri, senza spazi né virgolette; `license` al massimo 32 caratteri tra lettere, cifre e `.+()/-`, senza spazi (`MIT`, `Apache-2.0`, `MIT/Apache-2.0`).

Voce migrata dal formato vecchio: in più `migrated: true`, e `auth: "unknown"` (il vecchio formato non lo registrava). `verified_at` è la `review.date` della scheda. `official` è `true` se la fonte sta nel repo, nell'organizzazione GitHub o nel sito dell'app (stesso dominio o sottodominio), altrimenti `false`: è una regola sugli URL, non una verifica, e per questo le voci migrate sono esenti da `repo`, `stars`, `license`. Un lotto non può scrivere `auth: "unknown"` né `migrated`.

Nessun campo di testo libero tranne `license`: nei file entrano solo valori di un vocabolario chiuso, URL e date. Il testo di README e pagine di terzi non ha un posto dove entrare (punto 5 del ticket).

## Lotti

Un file per lotto: `docs/agent-control/lotto-NN.json`, `{"lot": N, "apps": {"<id>": [voci…]}}`, al massimo 50 app. `tools/unisci_controlli_agente.py` li unisce in `curated.json`. Un lotto tocca solo app con `[]`: un'app già controllata o migrata viene rifiutata, e `[]` scritto da un lotto pure. Rifiuta anche: voce senza fonte o senza data, data dopo oggi (UTC), URL non https, id che non esiste, id in due lotti, più di 50 app, ogni violazione delle regole di coerenza. Un lotto già applicato e identico viene saltato, non rifiutato. La scrittura è atomica (file temporaneo, poi rinomina), cambia solo il campo `agent` (il resto del file resta uguale byte per byte) e il risultato viene rivalidato contro lo schema. Una licenza GPL/AGPL su un MCP della community viene elencata a parte, da segnalare a Pampa. `--check` non scrive.

## Criteri di finito

1. `curated.json` ha 591 schede: 170 con voci `migrated`, 421 con `[]`. Le 170 fonti vecchie ci sono tutte, stesso `kind` e stessa URL.
2. Una voce senza fonte, o senza data, viene rifiutata dallo script di unione, da Rust e dallo schema.
3. Rust (`crates/core`) legge il nuovo schema; l'interfaccia mostra le etichette di prima (MCP available, CLI control, API control, Control unverified) e una nuova per «niente trovato».
4. `tools/mcp_catalogo.py` restituisce l'elenco, filtra per `mcp|cli|api|none|unchecked` e `tools/verify_mcp.py` passa.
5. `cargo fmt --all --check`, `cargo clippy -D warnings` e `cargo test` per `artcraft-launcher-core` e `artcraft-launcher-ui-egui` verdi; i test Python nuovi verdi.
6. Non toccati: versioni, release, landing, `shifter.json`, `kit-di-lavoro.json`.

## Fuori da questo lavoro

I 421 controlli. Rigenerare le pagine HTML di `apps/shiftanything-tauri-proof/frontend` (le produce `doop_catalogo` di Regia, non nel repo): `tools/export_tauri_proof.py` passa a quel generatore la vista vecchia `{kind, source}`, così continua a funzionare.
