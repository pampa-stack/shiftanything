# Prova Linux della PR #544

Verifica: 2026-12-12 07:27 UTC.

Commit esaminato: `c452bf9c` (ramo `f/apri-esito-289`).

La prova richiesta non è stata eseguita: nel workspace di questo commit non esiste un binario `<app>-cli`. Il launcher documenta invece `tools/mcp_catalogo.py` con trasporto MCP stdio e un bridge a file che richiede il launcher aperto (`docs/mcp.md`). Le richieste del bridge accettano solo identità approvate del catalogo, non il percorso di un eseguibile arbitrario (`crates/core/src/automation.rs`). Non è quindi possibile usare l'interfaccia richiesta per fornire il programma finto indicato nel mandato.

Ricerca eseguita: `rg -n 'cli|automation|mcp' Cargo.toml apps/artcraft-launcher/Cargo.toml docs/mcp.md` e lettura di `crates/core/src/automation.rs`.

Non sono stati provati l'installazione di un'app Linux, Apri su quell'app, né l'esito di un programma che termina con codice 1. Non ci sono testi di esito osservati e nessuna cattura. Non si può dichiarare superata la prova dal vivo.
