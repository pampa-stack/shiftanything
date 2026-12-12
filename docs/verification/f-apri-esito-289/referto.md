# Prova Linux della PR #544

Commit di prodotto `c452bf9c`, 2026-12-12 08:00–08:01 UTC. Build desktop del ramo: `~/lavori/cargo-slot cargo build -p artcraft-launcher`, riuscita dopo pulizia selettiva dei crate del progetto. Sessione Xvfb Linux e profilo temporaneo dentro il worktree; nessuna VM o sudo.

Il server `mcp_catalogo.py` è stato avviato via client MCP stdio con `--automation-read-root`, `--automation-write-root` e `--bridge-root` nel profilo temporaneo. `get_inventory` ha indicato Pencil2D 0.7.2 compatibile e installabile. L'app ha una precedente verifica Linux nello standard Installa (`docs/verification/pro-371-linux-appimage-sixth/` riguarda Notepad Next; la verifica di Pencil2D è registrata nell'inventario del catalogo). La richiesta `request_action {"operation":"install","app_ids":["pencil2d"]}` ha restituito esattamente:

```text
queued; explicit UI approval required
```

Approvazione tramite il pulsante AccessKit `Approve` e conferma della destinazione con `Install`; `get_request_status` ha poi restituito:

```text
state: approved; native operation requested (not completed)
outcome: completed: Pencil2D installed: 0.7.2
```

La richiesta `request_action {"operation":"open","app_ids":["pencil2d"]}` ha restituito `queued; explicit UI approval required`. Dopo il pulsante AccessKit `Approve`, `get_request_status` ha restituito:

```text
state: approved; native operation requested (not completed)
outcome: completed: Launch request accepted
```

Separatamente, `DISPLAY=:190 xwininfo -root -tree` ha rilevato la finestra `Pencil2D v0.7.2 — Pencil2D` (831×724) nel display virtuale. L'esito del ponte descrive l'accettazione della richiesta; l'osservazione della finestra è una verifica distinta. Non è stata fatta una cattura.

Non sono stati provati aggiornamento, rimozione, altri sistemi operativi o il caso di un programma finto che termina con errore; quest'ultimo resta ai test esistenti, non eseguiti in questa prova. Nessun codice prodotto è stato modificato.
