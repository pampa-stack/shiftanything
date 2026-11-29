#!/usr/bin/env bash
# Le richieste che il motore di upstream accetta, rifatte contro il motore dentro la guardia già avviata.
# Uso: guardia_dal_vivo.sh <cartella-prova>      (prima: avvia_motore.sh <cartella> guardia [leggera])
set -uo pipefail
P=${1:?cartella della prova}
K=$(cat "$P/chiave"); B=http://127.0.0.1:18001; H="Authorization: Bearer $K"
t() { local desc="$1"; shift; printf '%-76s -> %s\n' "$desc" "$(curl -s -o /dev/null -w '%{http_code}' -m 10 "$@")"; }
post() { curl -s -o /dev/null -w '%{http_code}' -m 10 -X POST -H "$H" -H 'Content-Type: application/json' -d "$1" "$B${2:-/wiki/tasks}"; }
src="$P/ee-src/hexyl"
t "senza chiave: GET /health" $B/health
t "chiave sbagliata: GET /health" -H "Authorization: Bearer ${K:0:40}x" $B/health
t "chiave giusta: GET /health" -H "$H" $B/health
t "Host evil.example con chiave giusta" -H "$H" -H "Host: evil.example" $B/health
t "Origin https://evil.example con chiave giusta" -H "$H" -H "Origin: https://evil.example" $B/health
t "Sec-Fetch-Site: cross-site con chiave giusta" -H "$H" -H "Sec-Fetch-Site: cross-site" $B/health
t "GET /local_repo/structure?path=/ con chiave" -H "$H" "$B/local_repo/structure?path=/"
t "GET /codemap/file (lettura di file) con chiave" -H "$H" "$B/codemap/file?repo_url=$P&type=local&file_path=env.sh"
t "GET /repo/index/status con chiave" -H "$H" "$B/repo/index/status?repo_url=$src&type=local"
t "DELETE /api/wiki_cache con chiave" -X DELETE -H "$H" "$B/api/wiki_cache?owner=a&repo=b&repo_type=local&language=en"
printf '%-76s -> %s\n' "POST /wiki/tasks type=github (clone fatto dal motore)" "$(post '{"repo_url":"https://github.com/sharkdp/hexyl","type":"github","owner":"sharkdp","repo":"hexyl","provider":"ollama","model":"qwen3-2t"}')"
printf '%-76s -> %s\n' "POST /wiki/tasks provider=openai non scelto" "$(post "{\"repo_url\":\"$src\",\"type\":\"local\",\"owner\":\"a\",\"repo\":\"b\",\"provider\":\"openai\"}")"
printf '%-76s -> %s\n' "POST /wiki/tasks modello cloud di Ollama" "$(post "{\"repo_url\":\"$src\",\"type\":\"local\",\"owner\":\"a\",\"repo\":\"b\",\"provider\":\"ollama\",\"model\":\"gpt-oss:120b-cloud\"}")"
printf '%-76s -> %s\n' "POST /wiki/tasks cartella fuori dai sorgenti (/etc)" "$(post '{"repo_url":"/etc","type":"local","owner":"a","repo":"b","provider":"ollama","model":"qwen3-2t"}')"
printf '%-76s -> %s\n' "POST /wiki/tasks con .. che esce dalla cartella" "$(post "{\"repo_url\":\"$P/ee-src/../home\",\"type\":\"local\",\"owner\":\"a\",\"repo\":\"b\",\"provider\":\"ollama\",\"model\":\"qwen3-2t\"}")"
printf '%-76s -> %s\n' "POST /wiki/tasks owner con .. (finirebbe nel nome del file di cache)" "$(post "{\"repo_url\":\"$src\",\"type\":\"local\",\"owner\":\"../x\",\"repo\":\"b\",\"provider\":\"ollama\",\"model\":\"qwen3-2t\"}")"
printf '%-76s -> %s\n' "POST /wiki/tasks/x (percorso con un suffisso)" "$(post '{}' /wiki/tasks/x)"
mkdir -p "$P/ee-src/con-link" && ln -sfn /etc/hostname "$P/ee-src/con-link/hostname"
printf '%-76s -> %s\n' "POST /wiki/tasks sorgente con un link simbolico verso /etc/hostname" "$(post "{\"repo_url\":\"$P/ee-src/con-link\",\"type\":\"local\",\"owner\":\"a\",\"repo\":\"b\",\"provider\":\"ollama\",\"model\":\"qwen3-2t\"}")"
rm -rf "$P/ee-src/con-link"
printf '%-76s -> %s\n' "WebSocket /ws/chat (handshake)" "$(curl -s -o /dev/null -w '%{http_code}' -m 10 -H "$H" -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' $B/ws/chat)"
echo; echo "ascolto:"; ss -ltn | grep ':18001 '
