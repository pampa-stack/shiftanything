#!/usr/bin/env bash
# Prova dal vivo #497 su Linux: Xvfb, HOME usa e getta, server HTTPS locale, chiavi di prova.
# Uso: prova.sh CASO CHIAVE LINGUA   (CASO = bene|sbagliata|mancante, CHIAVE = A|B, LINGUA = it|en)
# Serve l'app di debug costruita con SHIFT_LAUNCHER_UPDATE_ENDPOINT=https://127.0.0.1:18497/latest.json (APP=percorso).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
case_=$1 key=$2 lang=$3
work=${WORK:?WORK e la cartella di lavoro}
run=$work/run-$case_-$key-$lang
rm -rf -- "$run"; mkdir -p "$run/home" "$run/shots"
[[ -d $work/chiavi ]] || python3 "$here/prepara.py" "$work" >/dev/null
[[ -f $work/cert.pem ]] || openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 2 -subj /CN=127.0.0.1 \
  -addext "subjectAltName=IP:127.0.0.1" -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
display=:$((90 + RANDOM % 9))
Xvfb "$display" -screen 0 1440x900x24 -nolisten tcp >/dev/null 2>&1 & xvfb=$!
python3 "$here/server.py" "$work/www-$case_" "$work/cert.pem" "$work/key.pem" 18497 "$run/server.log" & server=$!
cleanup() { kill "$app" "$server" "$xvfb" 2>/dev/null || true; }
trap cleanup EXIT
sleep 1
# xdg-open finto: registra l'indirizzo che l'app chiede di aprire, senza aprire niente.
mkdir -p "$run/bin"; printf '#!/bin/sh\necho "$@" >> "%s/aperto.txt"\n' "$run" > "$run/bin/xdg-open"; chmod +x "$run/bin/xdg-open"
proofkey=$(cat "$work/chiavi/$key/pubblica.txt")
HOME=$run/home XDG_DATA_HOME=$run/home/.local/share XDG_CONFIG_HOME=$run/home/.config XDG_CACHE_HOME=$run/home/.cache \
  DISPLAY=$display LANG=$([[ $lang == it ]] && echo it_IT.UTF-8 || echo en_GB.UTF-8) \
  SHIFT_UPDATE_CHECK_PROOF=1 SHIFT_UPDATE_PROOF_PUBKEY=$proofkey WEBKIT_DISABLE_COMPOSITING_MODE=1 \
  PATH=$run/bin:$PATH nice -n 10 dbus-run-session -- "${APP:?APP}" >"$run/app.log" 2>&1 & app=$!
sleep "${WAIT:-25}"
ffmpeg -loglevel error -f x11grab -video_size 1440x900 -i "$display" -frames:v 1 "$run/shots/finestra.png"
# CLICK="x y": clic con XTest sul link, poi seconda cattura.
if [[ -n ${CLICK:-} ]]; then
  # shellcheck disable=SC2086
  DISPLAY=$display python3 "$here/clic.py" $CLICK
  sleep 3
  ffmpeg -loglevel error -f x11grab -video_size 1440x900 -i "$display" -frames:v 1 "$run/shots/dopo-il-clic.png"
fi
find "$run/home" -name snapshot.json -exec cp {} "$run/snapshot.json" \; || true
echo "run=$run"
