I controlli delle PR vedono l'edizione dell'elenco e il ponte MCP

Closes #96
Closes #99

## Cosa cambia
- **Nuova voce `vps/edizione`** (#96). Per ogni PR, sul risultato dell'unione della testa con la punta del ramo base: `catalogo_remoto.py check`, `test_catalogo_remoto.py` e `cargo test -p artcraft-launcher-core shift_catalog`. Uno solo rosso basta. Un filtro di cargo senza nessun test è rosso. Con conflitti è rosso e nomina i file.
- **Il ramo base che si muove.** Il 29 novembre la #80 era verde contro un ramo base senza la #88. Ora lo status dice con quale punta del ramo base è stato fatto; se la punta cambia, al giro dopo si rifà solo `edizione` e si ricalcola il riassunto `vps/controlli` (mai `pending` sul riassunto, al massimo 3 tentativi per punta se va in `error`).
- **`vps/verifica-mcp` lancia anche `test_verify_mcp_ponte.py`** (#99) nello stesso venv. Rosso se un test fallisce o salta; senza quel file non cambia niente. Una riga `SENZA-CONFRONTO:` nell'uscita rende il rosso definitivo (niente «già rotto sul ramo base»).
- Documenti: `docs/controlli-pr.md`. Piano, critica e specifica: `specs/controlli-edizione-e-ponte-96-99/`.

## Cosa ho eseguito
- `python3 -m unittest discover -s tools/tests -p 'test_*.py'`: 215 test, OK, 2 saltati (i due del ponte: sul Mac di sviluppo `mcp` non c'è; nei controlli girano nel venv). 70 sono quelli di `test_controlli_pr*.py`, di cui 13 nuovi per gli script dei passi e 12 per il ciclo.
- `catalogo_remoto.py check`, generatori di `funzioni_catalogo.py`: coincidono.
- shellcheck su `deploy/*.sh` (nessun file di deploy cambiato): nessun avviso.
- Prove nel contenitore vero: il passo del ponte dà verde sul ramo base (2 test, 119 s) e rosso sul ramo con la ripubblicazione tolta (1 errore su 2 test, 55 s).
- Giro dal vivo con `deploy/controlli-pr.sh` sulla PR vera #100 e su due PR di prova: risultati e catture nei commenti.

## Cosa non ho eseguito
- Il timer systemd non è installato e non l'ho installato.
- Critica del piano e revisione: Claude in sessione nuova in sola lettura (eccezione del 23 novembre). Codex non consultato: BIL-488 lo blocca fino al 3 dicembre 2026.

## Limiti che restano (scritti in `docs/controlli-pr.md`)
- Una PR che cancella `test_verify_mcp_ponte.py` non fa rosso il passo.
- Un ramo base rosso per l'edizione rende rosse tutte le PR aperte (voluto).
- Ogni ricontrollo compila `core` (2 min 52 s a freddo, 1 min 17 s misurati a caldo).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
