#!/bin/bash
# uso: pp497-do.sh VERSIONE PID  -> prima, un solo Installa (AXPress), dopo
V=$1; P=$2; B=$HOME/lavori/prova-ponte-497; H=$B/home$V; A="$B/p$V/Sh*ftAnything.app"
echo "== PRIMA $(date -u +%FT%TZ)"
echo "plist: $(defaults read "$A/Contents/Info" CFBundleShortVersionString)  pid: $P"
echo "finestre:"; $B/finestre | grep -v "Centro di Controllo"
$B/ax-dump $P | sed -n '/Aggiornamento di Sh/,+4p' | head -6
echo "== AZIONE $(date -u +%FT%TZ)"
$B/ax-update $P install 0.26.0 $V; echo "rc=$?"
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do sleep 5; v=$(defaults read "$A/Contents/Info" CFBundleShortVersionString); [ "$v" != "$V" ] && break; done
echo "== DOPO $(date -u +%FT%TZ) (dopo $((i*5)) s)"
echo "plist: $v"
sleep 15
echo "PIDs ora: $(pgrep -f "p$V/Sh\*ftAnything.app/Contents/MacOS" | tr '\n' ' ')"
