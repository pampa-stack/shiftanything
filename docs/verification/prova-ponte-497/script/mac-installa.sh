#!/bin/bash
# uso: mac-installa.sh VERSIONE PID -> un solo Installa (AXPress). Rifiuta un PID il cui binario non sta sotto la cartella di prova.
V=$1; P=$2; B=$HOME/lavori/prova-ponte-497; A="$B/p$V/Sh*ftAnything.app"
case "$V" in 0.21.0|0.24.0|0.25.0) ;; *) echo "versione non ammessa"; exit 2;; esac
case "$P" in ''|*[!0-9]*) echo "PID non valido"; exit 2;; esac
EXE=$(ps -p "$P" -o comm= 2>/dev/null)
case "$EXE" in "$B/p$V/Sh*ftAnything.app/Contents/MacOS/"*) ;; *) echo "RIFIUTO: il PID $P non è la copia di prova $V ($EXE)"; exit 3;; esac
echo "== AZIONE $(date -u +%FT%TZ)  pid=$P  binario=${EXE/$HOME/<home>}"
"$B/ax-update" "$P" install 0.26.0 "$V" "$B"; echo "rc=$?"
for i in $(seq 1 12); do sleep 5; v=$(defaults read "$A/Contents/Info" CFBundleShortVersionString); [ "$v" != "$V" ] && break; done
echo "== DOPO $(date -u +%FT%TZ) (dopo $((i*5)) s)  plist: $v"
sleep 15; echo "PID ora: $(pgrep -f "$B/p$V/Sh\*ftAnything.app/Contents/MacOS" | tr '\n' ' ')"
