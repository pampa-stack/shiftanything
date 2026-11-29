#!/usr/bin/env bash
# Avvia Ollama e il motore (deepwiki-open) per la prova, tutto dentro una cartella.
# Uso: avvia_motore.sh <cartella-prova> [on|off|guardia] [leggera]
#   on        motore di upstream com'è, ma su 127.0.0.1 (prova 2)
#   guardia   il motore dentro guardia_motore.py: chiave, Host/Origin, solo type=local sotto <cartella>/ee-src,
#             rete solo loopback, ambiente ripulito, PATH vuoto (senza git). La chiave è in <cartella>/chiave
#             (solo per la prova: in uso vero arriva sullo standard input e non tocca il disco).
#   leggera   (terzo argomento, si somma a on o guardia) retriever.top_k=6 e num_ctx=8192 (di base: 20 e 32000)
#   off       ferma i processi
# Variabile: TIKTOKEN_CACHE=<cartella> dove sta il vocabolario di tiktoken (di base <cartella-prova>/tiktoken-cache).
# ATTENZIONE: «on» avvia il motore di upstream senza chiave e con CORS aperto, su 127.0.0.1, per tutto il tempo
# che resta acceso: su una macchina con altri programmi o altri utenti usa «guardia».
#   la cartella contiene: ollama/ (binario estratto), models/, venv/, src/deepwiki-open/, home/
#   "off" ferma i due processi, riconosciuti dal percorso completo che hanno in questa cartella.
#   Scrive logs/engine.pid e logs/ollama.pid con i pid dei processi veri (non di strace).
#
# Cosa fa di diverso dal comando standard di upstream, e perché:
#  - uvicorn con --host 127.0.0.1: `python -m api.main` ascolta su 0.0.0.0 (tutta la rete).
#  - DEEPWIKI_EMBEDDER_TYPE=ollama: il valore di base è "openai" e manderebbe il codice a OpenAI.
#  - NODE_ENV=production: senza, upstream accende il ricaricamento automatico dei file.
#  - HOME dentro la cartella: Ollama e adalflow scrivono in ~/.ollama e ~/.adalflow.
#  - strace sulle sole connect(): registra ogni connessione in uscita dei due processi.
set -euo pipefail
P=${1:?cartella della prova}
ACTION=${2:-on}
LEGGERA=${3:-}
HERE=$(cd "$(dirname "$0")" && pwd)
cd "$P"

if [ "$ACTION" = off ]; then
  pkill -f "$P/venv/bin/python -m uvicorn api.main" || true
  pkill -f "$P/venv/bin/python $HERE/guardia_motore.py" || true
  pkill -f "$P/ollama/bin/ollama serve" || true
  sleep 2
  rm -f logs/engine.pid logs/ollama.pid
  exit 0
fi
if curl -fs -m 3 http://127.0.0.1:18001/health >/dev/null 2>&1 || ss -ltn | grep -q '127.0.0.1:18001 '; then
  echo "qualcosa ascolta già su :18001: fermalo prima con 'off'" >&2
  exit 1
fi

mkdir -p logs home
export HOME="$P/home" XDG_CONFIG_HOME="$P/home/.config" XDG_CACHE_HOME="$P/home/.cache" XDG_DATA_HOME="$P/home/.local/share"
export OLLAMA_HOST=127.0.0.1:11555 OLLAMA_MODELS="$P/models" OLLAMA_NO_CLOUD=1

setsid nohup strace -f --seccomp-bpf -e trace=connect -o logs/ollama.strace "$P/ollama/bin/ollama" serve >logs/ollama.log 2>&1 &

# Al commit 327da973 il controllo del modello (api/rag/rag.py, check_ollama_model_exists)
# confronta "nomic-embed-text" con il nome che Ollama elenca, "nomic-embed-text:latest":
# il percorso Ollama della loro guida fallisce. Si aggira con la sola configurazione.
mkdir -p "$P/config"
python3 -I - "$P/src/deepwiki-open/api/config/embedder.json" "$P/config/embedder.json" ${LEGGERA:+leggera} <<'PY'
import json, sys
c = json.load(open(sys.argv[1], encoding="utf-8"))
c["embedder_ollama"]["model_kwargs"]["model"] = "nomic-embed-text:latest"
if len(sys.argv) > 3:  # configurazione leggera
    c["retriever"]["top_k"] = 6
json.dump(c, open(sys.argv[2], "w", encoding="utf-8"), indent=2)
g = json.load(open(sys.argv[1].replace("embedder.json", "generator.json"), encoding="utf-8"))
if len(sys.argv) > 3:
    g["providers"]["ollama"]["models"]["qwen3:1.7b"]["options"]["num_ctx"] = 8192
json.dump(g, open(sys.argv[2].replace("embedder.json", "generator.json"), "w", encoding="utf-8"), indent=2)
# l'italiano non è fra le lingue di upstream: per la via «domanda» basta questo file (per la wiki intera serve una patch a prompts.py)
json.dump({"supported_languages": {"en": "English", "it": "Italian (Italiano)"}, "default": "en"},
          open(sys.argv[2].replace("embedder.json", "lang.json"), "w", encoding="utf-8"), indent=2)
PY

# tiktoken scrive in /tmp/data-gym-cache se non gli si dice altro: fuori dalla cartella della prova.
# Qui il vocabolario sta in $TIKTOKEN_CACHE (di base $P/tiktoken-cache). In «on» il motore lo scarica da solo
# la prima volta; in «guardia» la rete è chiusa e la cartella va riempita prima (prova/tiktoken_offline.py): se è vuota il motore non parte.
TIKTOKEN_CACHE=${TIKTOKEN_CACHE:-$P/tiktoken-cache}
mkdir -p "$TIKTOKEN_CACHE"
export TIKTOKEN_CACHE_DIR="$TIKTOKEN_CACHE"
if [ "$ACTION" = guardia ] && [ -z "$(ls -A "$TIKTOKEN_CACHE")" ]; then
  echo "attenzione: $TIKTOKEN_CACHE è vuota: con la guardia il motore non può scaricare il vocabolario e non parte (rischio 16)" >&2
fi
export DEEPWIKI_CONFIG_DIR="$P/config"
export DEEPWIKI_EMBEDDER_TYPE=ollama NODE_ENV=production LOG_LEVEL=INFO LOG_FILE_PATH="$P/logs/engine-app.log"
export OLLAMA_HOST=http://127.0.0.1:11555
if [ "$ACTION" = guardia ]; then
  mkdir -p "$P/ee-src"
  [ -s "$P/chiave" ] || { head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n' >"$P/chiave"; chmod 600 "$P/chiave"; }
  # PATH vuoto: il motore parte senza git (la prova «senza git»). Un proxy e una chiave finti nell'ambiente
  # servono a vedere la guardia che li toglie (nel log di avvio compaiono i nomi, mai i valori).
  mkdir -p "$P/vuoto" "$P/lavoro"
  { cat "$P/chiave"; echo; } | HTTPS_PROXY=http://127.0.0.1:9 OPENAI_API_KEY=sk-finta-della-prova \
    setsid nohup /usr/bin/env PATH="$P/vuoto" /usr/bin/strace -f --seccomp-bpf -e trace=connect -o logs/engine.strace \
    "$P/venv/bin/python" "$HERE/guardia_motore.py" --app-dir "$P/src/deepwiki-open" --port 18001 \
    --read-root "$P/ee-src" --workdir "$P/lavoro" --allow-model qwen3-2t --allow-model qwen3:1.7b \
    --ollama-host http://127.0.0.1:11555 --config-dir "$P/config" \
    --tiktoken-cache "$TIKTOKEN_CACHE" \
    >logs/engine.log 2>&1 &
else
  setsid nohup strace -f --seccomp-bpf -e trace=connect -o logs/engine.strace \
    "$P/venv/bin/python" -m uvicorn api.main:app --app-dir "$P/src/deepwiki-open" --host 127.0.0.1 --port 18001 \
    >logs/engine.log 2>&1 &
fi

for _ in $(seq 1 60); do
  AUTH=(); [ "$ACTION" = guardia ] && AUTH=(-H "Authorization: Bearer $(cat "$P/chiave")")
  if curl -fs "${AUTH[@]}" http://127.0.0.1:18001/health >/dev/null 2>&1 && curl -fs http://127.0.0.1:11555/api/version >/dev/null 2>&1; then
    pgrep -f "$P/venv/bin/python (-m uvicorn api.main|$HERE/guardia_motore.py)" | tail -1 >logs/engine.pid
    pgrep -f "$P/ollama/bin/ollama serve" | tail -1 >logs/ollama.pid
    echo "pronti: motore :18001 (pid $(cat logs/engine.pid)), ollama :11555 (pid $(cat logs/ollama.pid))"
    exit 0
  fi
  sleep 1
done
echo "non sono partiti entro 60 s" >&2
exit 1
