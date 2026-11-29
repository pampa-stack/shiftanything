# Critica del piano (fase 4)

Data: 29 novembre 2026. Piano criticato: `spec.md` e `plan.md` della prima stesura (ripubblicare lo stato prima di ogni chiamata + due test con un `fsync` fermo).

## Chi ha criticato

- **Codex (`codex-consultant`)**: non è partito. La guardia BIL-488 blocca `codex exec` fino al 3 dicembre 2026, 17:35 UTC. Nessuna critica di un'altra famiglia è stata prodotta. Resta da fare dopo quella data, prima dell'unione.
- **Claude, sessione nuova in sola lettura** (agente `Plan`, modello della famiglia Claude, eccezione di Pampa del 23 novembre). Ha letto spec, piano, `verify_mcp.py` e `mcp_catalogo.py`; non ha eseguito niente.

## Cosa ha trovato e cosa ho fatto

| # | Problema | Gravità | Decisione |
|---|---|---|---|
| 1 | La finestra non è chiusa: `snapshot()` fa `mark_client()` (`mkstemp` + `os.replace`) prima del controllo dei 10 s; una fermata lì consuma il tempo anche dopo `publish()` | alta | **Accolto e provato.** Il test ferma anche la prima `replace`: la sola ripubblicazione fallisce, serve il ritentativo mirato sulla risposta «vecchio» (max 3). «Qualche millisecondo» tolto dalla spec. |
| 2 | `publish()` stesso è dentro la finestra (`write_text` dopo il timestamp) | alta | **Coperto dal ritentativo** (stessa conseguenza). Scrittura atomica non fatta: `replace` su ext4 forza lo stesso flush. |
| 3 | Il test ferma solo il primo `fsync` | media | **Accolto:** fermi anche la prima `replace`. Una fermata dentro il ciclo da 20 non è coperta; lo dichiaro. |
| 4 | I due test non girano nel gate (`test-python` senza `mcp`, `verifica-mcp` lancia solo lo script) | alta | **Accolto in parte.** Toccare `controlli_pr.py` (lo script dei passi viene dal ramo principale, la base della PR non ha il file di test → `unittest` esce 5) è un lavoro a parte: ticket. Dichiarato nella spec. |
| 5 | Lo skip è verde: se `mcp` sparisce il test passa a vuoto | media | **Dichiarato.** Lo skip scrive il motivo; dove `mcp` c'è (venv del passo, `uv run`) il test gira. Stesso ticket del punto 4. |
| 6 | Margine di 1 s fra 11 s e 10 s; `abs()` rende vecchio anche uno stato nel futuro | media | **Tenuto.** Il margine regge: `updated_at` è troncato a intero, quindi l'età vista dal server è sempre ≥ di quella vera. |
| 7 | Nessun timeout su `call_tool` | media | **Fuori scope** (comportamento di oggi; i passi hanno il tetto di 45 minuti). |
| 8 | Cartelle `.mcp-proof-*` residue non ignorate | bassa | Erano delle mie prove interrotte, cancellate; non committate. |
| 9 | `params.args +=` modifica sul posto | bassa | **Accolto:** `model_copy`. |
| 10 | La race fra `publish()` non atomico e la lettura non esiste (chiamate in sequenza) | bassa | Confermato. |
| 11 | Nessuna asserzione del ponte guarda `stale` | bassa | Lo copre il test (b). |
| 12 | Ordine delle chiamate | bassa | Corretto. |
