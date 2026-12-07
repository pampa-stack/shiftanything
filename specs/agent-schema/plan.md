# Piano: schema `agent`

## Pezzo → repo che lo fa già

| Pezzo | Repo | Stato |
|---|---|---|
| Validazione dello schema JSON | `python-jsonschema/jsonschema`, circa 4.800 stelle, MIT, già installato su VPS2 (4.10.3) | usato dallo script di unione; lo schema sta in un file solo, `docs/agent-control/schema.json` |
| Lettura tipizzata in Rust | `serde` e `serde_json`, già dipendenze di `core` | nessuna dipendenza nuova |
| Server MCP | `mcp` (SDK Python) 1.30.0, già in `tools/mcp_catalogo.py` | invariato |

Il nostro codice è solo colla: migrazione, unione dei lotti, etichette.

## Passi (ognuno con il suo commit e push)

1. **Schema e migrazione.** `docs/agent-control/schema.json`; `tools/agente_schema.py` (validazione condivisa, vista vecchia per il generatore); `tools/migra_agent.py` (v1 → v2, `--verify` contro il file vecchio); `curated.json` migrato. Test in `tools/tests/test_agente_schema.py`.
2. **Unione dei lotti.** `tools/unisci_controlli_agente.py`, test con lotti buoni e cattivi, `docs/agent-control/README.md` col formato e il comando.
3. **Rust.** `Agent` diventa `Vec<AgentEntry>`; `AgentEntry` è un enum serde con tag `kind` (`None`, `Api`, `Cli`, `Mcp`), ognuno con i suoi campi e `deny_unknown_fields`; `App::agent_control()` dà `Unchecked`, `NoneFound` o `Found`; test che controlla le regole su tutto `curated.json`. Chi legge `agent`: `ui-egui/src/curated.rs` (2 punti), `shiftanything-tauri-proof/src/catalog_links.rs`.
4. **Interfaccia.** Etichetta per priorità mcp > cli > api, link alla fonte della voce scelta, tutte le voci nel testo al passaggio del mouse. Nuova etichetta «No API, CLI or MCP found» in tutti i cataloghi `complete_menus`.
5. **Server MCP.** `agent` restituito come elenco; filtro `control`: `mcp|cli|api|none|unchecked` (`unknown` resta come sinonimo di `unchecked`); conteggi in `catalog_filters`; `verify_mcp.py` aggiornato.
6. **Generatore del frontend.** `export_tauri_proof.py` passa a `doop_catalogo` la vista `{kind, source}`, applicata prima di creare `BY_ID`; un test congela la forma della vista.

## Rischi

- 421 schede su 591 stanno nella nuova forma `[]`: ogni lettore che faceva `app.agent.kind` si rompe. Si cerca con grep su `agent` in Rust, Python, JS; il compilatore trova i punti Rust.
- Le 170 voci migrate hanno `auth: "unknown"`: lo dice lo schema, e i lotti non possono scriverlo.
- `official` delle voci migrate è una regola sugli URL, non una verifica. Marcato `migrated: true`; i lotti futuri possono rifare le voci migrate.

## Come si prova

`python3 tools/migra_agent.py --verify <curated.json di partenza> crates/core/curated.json` (170 fonti trovate, 421 `[]`); `pytest tools/tests`; `cargo fmt --all --check`; `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-ui-egui --all-targets -- -D warnings`; `cargo test -p artcraft-launcher-core -p artcraft-launcher-ui-egui`; `uv run tools/verify_mcp.py`. `shiftanything-tauri-proof` non si compila su VPS2 (manca gtk): nel rapporto resta «non provato».
