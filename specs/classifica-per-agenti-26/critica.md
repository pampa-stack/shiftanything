# Critica del piano (#26)

Modello: l'agent `codex-consultant` ha provato Codex, che ha risposto «limite di utilizzo fino al 3 dic 2026».
La critica che segue è quindi dello stesso agent (famiglia Claude), non di un'altra casa. La revisione
ufficiale resta quella di Claude in sessione nuova (eccezione di Pampa, 23 nov).

| Punto | Gravità | Esito |
|---|---|---|
| Il test della finestra vede solo le righe disegnate (`heterogeneous_rows`, `kits.rs:258`) | Alta | Presa: finestra alta quanto tutte le righe, più un controllo sul numero di righe lette. |
| Logica duplicata se Python formatta titoli, `%`, virgola | Alta | Presa: il tool non formatta nulla, dà i testi `{it, en}` e i numeri del file. Tolti `language`, `limit`, `offset`. |
| Chi scrive `classifica.json` e quando | Alta | Risposta: `configuration_in` lo scrive con `include_bytes!` dalla stessa build che ha superato il test «file = calcolo»; stesso schema di `shifter.json`. Aggiunto anche a `verify_tauri_mcp.py`. |
| Due ricerche del profilo che sui nomi doppi danno esito diverso (`kits.rs:312`, `shifter.rs:174`) | Media | Presa: una sola funzione (`profile_named`) nel core; test che nessun nome o alias normalizzato è di due profili. |
| I sondaggi sono dati pubblicati, non calcolati | Media | Presa: spec e risultato lo dicono (`kind`: `computed` o `published`). |
| Percorso del file fuori dalla cartella consentita | Bassa | Presa: stesso controllo di `shifter.json` all'avvio. |
| Ordine non totale sui pari (`shifter.rs:198`) | Bassa | Non toccato: un test dimostra che i nomi normalizzati sono unici, quindi l'ordine è già totale. |
| Alternativa: tool nel server Rust | — | `apps/craft-ai-mcp` è il gateway delle app Craft, non il server del catalogo; il server dell'app è `tools/mcp_catalogo.py` (docs/mcp.md). Scartata. |
