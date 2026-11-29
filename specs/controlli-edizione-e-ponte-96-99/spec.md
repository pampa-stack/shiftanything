# Specifica: edizione dell'elenco e test del ponte MCP nei controlli delle PR (#96, #99)

Contesto: i controlli delle PR su VPS2 ([docs/controlli-pr.md](../../docs/controlli-pr.md), PR #86). Le GitHub Actions restano spente.

## Cosa non va oggi

1. **#96.** Il 29 novembre il ramo base è rimasto rosso (`catalogo_remoto.py check`, test Rust dell'edizione, `RealDataTests`) per ore. La #88 (cambia `verified-platforms.json`) è entrata alle 10:30; la #80 (porta il meccanismo dell'edizione) alle 11:11, dopo essere stata controllata contro un ramo base che non conteneva ancora la #88. Git non segnalava conflitti perché i file sono diversi. Oggi i controlli guardano solo il ramo della PR, mai il risultato dell'unione, e una testa con esito non si ricontrolla mai anche se il ramo base si muove.
2. **#99.** I due test di `tools/tests/test_verify_mcp_ponte.py` hanno bisogno del pacchetto `mcp`. Nel passo `test-python` risultano saltati; il passo `verifica-mcp` lancia solo `tools/verify_mcp.py`. Una PR che rompe la protezione dal disco lento (#94) resta verde.

## Criteri di finito

1. Nuovo passo `vps/edizione`: per ogni PR esegue, sul **risultato dell'unione** della testa con la punta attuale del ramo base, `python3 tools/catalogo_remoto.py check`, `python3 -m unittest discover -s tools/tests -p test_catalogo_remoto.py` e `cargo test -p artcraft-launcher-core shift_catalog`. Basta uno dei tre rosso perché il passo e `vps/controlli` siano rossi. Un filtro di cargo che non trova nemmeno un test è rosso, non verde.
2. Rifacendo la situazione del 29 novembre (ramo base con l'edizione 1 + una PR che aggiunge un'app verificata senza nuova edizione, come la #88) `vps/edizione` è rosso prima dell'unione. Vale anche al contrario: una PR già verde che incontra un ramo base mosso (il caso della #80) torna rossa al giro dopo, senza rifare gli altri passi.
3. Se l'unione ha conflitti, il passo è rosso con scritto «conflitto con il ramo base».
4. `vps/verifica-mcp` lancia anche `test_verify_mcp_ponte.py` nel venv dove `mcp` c'è. Fallisce se un test fallisce o risulta saltato. Un ramo senza quel file non fallisce.
5. Una PR che toglie la ripubblicazione dello stato in `tools/verify_mcp.py` fa diventare rosso `vps/verifica-mcp`.
6. Prova dal vivo con `deploy/controlli-pr.sh` su due PR di prova (rami usa e getta, poi chiusi e cancellati) che mostrano i due rossi, e su una PR vera aperta che resta verde. Status visibili sulla pagina della PR, cattura letta.

## Fuori portata

- Installare il timer systemd (lo fa Pampa).
- Cambiare gli altri 8 passi o il modo di confrontare col ramo base: `vps/edizione` non si confronta col ramo base, perché un ramo base rosso non va unito comunque.
- Rifare l'immagine Docker (non serve: Python, `git` e Rust ci sono già).
