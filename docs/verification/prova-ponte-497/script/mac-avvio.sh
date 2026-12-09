#!/bin/bash
# uso: mac-avvio.sh VERSIONE -> avvia la copia in un profilo separato, attende lo snapshot dell'updater e lo stampa
V=$1; B=$HOME/lavori/prova-ponte-497; H=$B/home$V; A="$B/p$V/Sh*ftAnything.app"
case "$V" in 0.21.0|0.24.0|0.25.0) ;; *) echo "versione non ammessa"; exit 2;; esac
mkdir -p "$H"
echo "ora: $(date -u +%FT%TZ)"; echo "plist prima: $(defaults read "$A/Contents/Info" CFBundleShortVersionString)"
bash "$B/mac-pampa.sh"
open -n --env HOME="$H" "$A"
sleep 15
PID=$(pgrep -f "$B/p$V/Sh\*ftAnything.app/Contents/MacOS" | head -1); echo "PID: $PID"
S="$H/Library/Application Support/ShiftAnything/automation/snapshot.json"
for i in $(seq 1 12); do
  U=$(python3 -I -c "import json,sys
try: print(json.load(open(sys.argv[1])).get('launcher_update',''))
except Exception: print('')" "$S" 2>/dev/null); [ -n "$U" ] && break; sleep 5
done
echo "snapshot launcher_update prima: ${U:-(non ancora scritto; la versione 0.21.0 lo scrive dopo il primo controllo)}"
echo "finestre:"; "$B/finestre" | grep -v "Centro di Controllo"
"$B/ax-dump" "$PID" "$B" "Aggiornamento Sh" | head -4
