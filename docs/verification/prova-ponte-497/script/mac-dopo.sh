#!/bin/bash
# uso: mac-dopo.sh VERSIONE_INIZIALE -> controlli dopo l'aggiornamento (usa ref026.sha scritto da mac-prep.sh)
V=$1; B=$HOME/lavori/prova-ponte-497; H=$B/home$V; A="$B/p$V/Sh*ftAnything.app"
sleep 40; echo "ora: $(date -u +%FT%TZ)"
echo "Info.plist: $(defaults read "$A/Contents/Info" CFBundleShortVersionString)"
X=$(shasum -a 256 "$A/Contents/MacOS/ShiftAnything" | awk '{print $1}')
echo "binario installato: $X $([ "$X" = "$(cat $B/ref026.sha)" ] && echo UGUALE-al-binario-del-DMG-0.26.0 || echo DIVERSO)"
codesign --verify --deep --strict "$A" 2>&1 && echo "codesign verify: ok"
spctl -a -vv "$A" 2>&1 | sed -n '1,2p' | sed "s#$HOME#<home>#"
P=$(pgrep -f "$B/p$V/Sh\*ftAnything.app/Contents/MacOS" | head -1); echo "PID: $P"
echo "snapshot launcher_update dopo:"; python3 -I -c "import json,sys;print(json.load(open(sys.argv[1])).get('launcher_update'))" "$H/Library/Application Support/ShiftAnything/automation/snapshot.json"
echo "banner nell'app («Versione in uso»): $("$B/ax-dump" "$P" "$B" 'Versione in uso' | wc -l | tr -d ' ') righe"
echo "finestre:"; "$B/finestre" | grep -v "Centro di Controllo"
bash "$B/mac-pampa.sh"
