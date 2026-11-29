#!/usr/bin/env bash
# Mostra, sul motore di upstream com'è (`python -m api.main`), cosa vede un sito web o un altro computer.
# Uso: upstream_esposto.sh <cartella-prova>      Scrive su standard output e lo fermi da te: dura una decina di secondi.
#
# Non invia niente fuori: tutte le richieste vanno al processo appena avviato, sulla porta 18002.
# Il file letto è un file di prova della cartella (env.sh), non un file dell'utente.
set -euo pipefail
P=${1:?cartella della prova}
cd "$P"
export HOME="$P/home" NODE_ENV=production PORT=18002 DEEPWIKI_EMBEDDER_TYPE=ollama PYTHON_DOTENV_DISABLED=1
export PYTHONPATH="$P/src/deepwiki-open" LOG_FILE_PATH="$P/logs/upstream-esposto.log"
"$P/venv/bin/python" -m api.main >"$P/logs/upstream-esposto.out" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
for _ in $(seq 1 40); do curl -fs -m 2 http://127.0.0.1:18002/health >/dev/null 2>&1 && break; sleep 0.5; done

echo "## Su che indirizzo ascolta (ss -ltn)"
ss -ltn | grep ':18002 '
echo
echo "## Un sito qualunque (Origin: https://evil.example) può leggere la risposta?"
curl -s -D - -o /dev/null -H "Origin: https://evil.example" http://127.0.0.1:18002/health | grep -i -E "^(HTTP|access-control)"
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
