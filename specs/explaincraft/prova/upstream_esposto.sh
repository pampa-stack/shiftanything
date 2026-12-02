#!/usr/bin/env bash
# Mostra cosa vede un sito web o un altro computer del motore di upstream, senza chiave.
# Uso: upstream_esposto.sh <cartella-prova>      Dura una decina di secondi; il motore si ferma da solo alla fine.
#
# ATTENZIONE: il motore di upstream (`python -m api.main`) ascolta su 0.0.0.0 e non ha chiave. Per non offrirlo
# alla rete, qui si avvia lo STESSO codice (`api.main:app`) con uvicorn su 127.0.0.1: CORS, Host e lettura di file
# si comportano allo stesso modo qualunque sia l'indirizzo. L'indirizzo 0.0.0.0 si mostra dal codice (grep),
# non aprendo la porta. In una prima versione di questo script il motore era stato avviato su 0.0.0.0 per
# una decina di secondi: l'unico cliente nel registro di uvicorn era 127.0.0.1.
# Il file letto è un file di prova della cartella (env.sh), non un file dell'utente.
set -euo pipefail
P=${1:?cartella della prova}
cd "$P"
export HOME="$P/home" NODE_ENV=production DEEPWIKI_EMBEDDER_TYPE=ollama PYTHON_DOTENV_DISABLED=1
export PYTHONPATH="$P/src/deepwiki-open" LOG_FILE_PATH="$P/logs/upstream-esposto.log"
"$P/venv/bin/python" -m uvicorn api.main:app --host 127.0.0.1 --port 18002 >"$P/logs/upstream-esposto.out" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
for _ in $(seq 1 40); do curl -fs -m 2 http://127.0.0.1:18002/health >/dev/null 2>&1 && break; sleep 0.5; done

echo "## Su che indirizzo ascolta il motore di upstream quando lo si avvia come dicono loro (api/main.py)"
grep -n 'host="0.0.0.0"' "$P/src/deepwiki-open/api/main.py"
echo "(qui, per sicurezza, lo si prova su 127.0.0.1: $(ss -ltn | grep ':18002 ' | awk '{print $4}'))"
echo
echo "## Un sito qualunque (Origin: https://evil.example) può leggere la risposta?"
curl -s -D - -o /dev/null -H "Origin: https://evil.example" http://127.0.0.1:18002/health | grep -i -E "^(HTTP|access-control)" || true
echo
echo "## Con un Host a piacere risponde? (DNS rebinding)"
curl -s -o /dev/null -w "Host: evil.example -> HTTP %{http_code}\n" -H "Host: evil.example" http://127.0.0.1:18002/health
echo
echo "## Elenca i file di una cartella a scelta, senza chiave: GET /local_repo/structure?path="
curl -s "http://127.0.0.1:18002/local_repo/structure?path=$P/src/deepwiki-open/api/config" | python3 -I -c "import json,sys; d=json.load(sys.stdin); print(d['file_tree'])"
echo
echo "## Legge un file di una cartella a scelta, senza chiave: GET /codemap/file (type=local)"
curl -s "http://127.0.0.1:18002/codemap/file?repo_url=$P&type=local&file_path=env.sh" | python3 -I -c "import json,sys; d=json.load(sys.stdin); print(d['content'][:200])"
echo
echo "## Provider e modello di base che offre (GET /models/config)"
curl -s http://127.0.0.1:18002/models/config | python3 -I -c "import json,sys; d=json.load(sys.stdin); print('defaultProvider =', d['defaultProvider'])"
