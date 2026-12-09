#!/bin/bash
# uso: pp497-after.sh VERSIONE_INIZIALE  -> controlli dopo l'aggiornamento
V=$1; B=$HOME/lavori/prova-ponte-497; H=$B/home$V; A="$B/p$V/Sh*ftAnything.app"
if [ ! -f $B/ref026.sha ]; then
  mkdir -p $B/dl $B/mnt026
  curl -sfL -o $B/dl/SHA256SUMS-0.26.0.txt https://github.com/pampa-stack/shiftanything/releases/download/v0.26.0/SHA256SUMS.txt
  f=ShiftAnything-0.26.0-macos-arm64.dmg
  curl -sfL -o $B/dl/$f https://github.com/pampa-stack/shiftanything/releases/download/v0.26.0/$f
  echo "dmg 0.26.0: atteso=$(grep " $f\$" $B/dl/SHA256SUMS-0.26.0.txt|awk '{print $1}') ottenuto=$(shasum -a 256 $B/dl/$f|awk '{print $1}')"
  hdiutil attach -readonly -nobrowse -noverify -mountpoint $B/mnt026 $B/dl/$f >/dev/null && shasum -a 256 "$B/mnt026/Sh*ftAnything.app/Contents/MacOS/ShiftAnything" | awk '{print $1}' > $B/ref026.sha; hdiutil detach $B/mnt026 >/dev/null; rmdir $B/mnt026
fi
echo "binario 0.26.0 del DMG pubblicato: $(cut -c1-12 $B/ref026.sha)"
sleep 40; echo "ora: $(date -u +%FT%TZ)"
echo "Info.plist: $(defaults read "$A/Contents/Info" CFBundleShortVersionString)"
echo "binario installato: $(shasum -a 256 "$A/Contents/MacOS/ShiftAnything" | cut -c1-12) $([ "$(shasum -a 256 "$A/Contents/MacOS/ShiftAnything"|awk '{print $1}')" = "$(cat $B/ref026.sha)" ] && echo UGUALE-al-DMG || echo DIVERSO)"
codesign --verify --deep --strict "$A" 2>&1 && echo "codesign verify: ok"
spctl -a -vv "$A" 2>&1 | sed -n '1,2p'
P=$(pgrep -f "p$V/Sh\*ftAnything.app/Contents/MacOS" | head -1); echo "pid: $P"
echo "snapshot:"; python3 -c "
import json;d=json.load(open('$H/Library/Application Support/ShiftAnything/automation/snapshot.json'));print({k:v for k,v in d.items() if k=='launcher_update'})"
echo "banner aggiornamento nell'app:"; $B/ax-dump $P "Aggiornamento Sh" | head; echo "(righe sopra: $($B/ax-dump $P 'Versione in uso' | wc -l) con 'Versione in uso')"
echo "finestre:"; $B/finestre | grep -v "Centro di Controllo"
