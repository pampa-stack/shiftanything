#!/bin/bash
# uso: pp497-run.sh VERSIONE  -> avvia la copia in profilo separato e attende il banner
V=$1; B=$HOME/lavori/prova-ponte-497; H=$B/home$V; mkdir -p $H
echo "ora: $(date -u +%FT%TZ)"
echo "plist prima: $(defaults read "$B/p$V/Sh*ftAnything.app/Contents/Info" CFBundleShortVersionString)"
open -n --env HOME=$H "$B/p$V/Sh*ftAnything.app"
sleep 20
echo "PIDs: $(pgrep -f "p$V/Sh\*ftAnything.app/Contents/MacOS" | tr '\n' ' ')"
echo "finestre:"; $B/finestre | grep -v "Centro di Controllo"
