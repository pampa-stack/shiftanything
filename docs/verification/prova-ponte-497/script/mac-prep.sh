#!/bin/bash
# Prepara le copie vere (0.21.0 da copia di quella di Pampa, 0.24.0 e 0.25.0 dai DMG ufficiali) in cartelle separate dell'Air.
# Si ferma se un hash è DIVERSO da SHA256SUMS.txt. Non tocca /Applications.
set -u
B=$HOME/lavori/prova-ponte-497
mkdir -p "$B/dl"; cd "$B" || exit 1
R=https://github.com/pampa-stack/shiftanything/releases/download
echo "ora: $(date -u +%FT%TZ)"
bash "$B/mac-pampa.sh"
dmg() { # versione -> scarica, confronta, stampa; ritorna 1 se diverso
  v=$1; f=ShiftAnything-$v-macos-arm64.dmg
  [ -f dl/SHA256SUMS-$v.txt ] || curl -sfL -o dl/SHA256SUMS-$v.txt $R/v$v/SHA256SUMS.txt
  [ -f dl/$f ] || curl -sfL -o dl/$f $R/v$v/$f
  exp=$(grep " $f\$" dl/SHA256SUMS-$v.txt | awk '{print $1}'); got=$(shasum -a 256 dl/$f 2>/dev/null | awk '{print $1}')
  if [ -n "$exp" ] && [ "$exp" = "$got" ]; then echo "$f  SHA256SUMS=$exp  scaricato=$got  UGUALE"; return 0; fi
  echo "$f  SHA256SUMS=${exp:-assente}  scaricato=${got:-assente}  DIVERSO"; return 1
}
bin_dmg() { # versione -> SHA-256 del binario dentro il DMG (montato in sola lettura)
  v=$1; m=$B/mnt$v; mkdir -p $m
  hdiutil attach -readonly -nobrowse -noverify -mountpoint $m dl/ShiftAnything-$v-macos-arm64.dmg >/dev/null && shasum -a 256 "$m/Sh*ftAnything.app/Contents/MacOS/ShiftAnything" | awk '{print $1}'
  hdiutil detach $m >/dev/null 2>&1; rmdir $m 2>/dev/null
}
for v in 0.24.0 0.25.0 0.26.0; do dmg $v || { echo "FERMO: hash diverso per $v"; exit 1; }; done
dmg 0.21.0 || { echo "FERMO: hash diverso per 0.21.0"; exit 1; }
REF21=$(bin_dmg 0.21.0)
for v in 0.24.0 0.25.0; do
  m=$B/mnt$v; mkdir -p $m; hdiutil attach -readonly -nobrowse -noverify -mountpoint $m dl/ShiftAnything-$v-macos-arm64.dmg >/dev/null && ditto "$m/Sh*ftAnything.app" "p$v/Sh*ftAnything.app"; hdiutil detach $m >/dev/null; rmdir $m
done
mkdir -p p0.21.0; ditto "$HOME/lavori/agg-0271/ShiftAnything-0.21.0.app" "p0.21.0/Sh*ftAnything.app"
bin_dmg 0.26.0 | tr -d '\n' > ref026.sha; echo "binario 0.26.0 dentro il DMG: $(cat ref026.sha)"
for v in 0.21.0 0.24.0 0.25.0; do
  A="p$v/Sh*ftAnything.app"
  echo "== copia $v  Info.plist=$(defaults read "$PWD/$A/Contents/Info" CFBundleShortVersionString)  binario=$(shasum -a 256 "$A/Contents/MacOS/ShiftAnything" | awk '{print $1}')"
  [ "$v" = 0.21.0 ] && echo "   binario del DMG v0.21.0: ${REF21:-DMG assente} $([ "${REF21:-x}" = "$(shasum -a 256 "$A/Contents/MacOS/ShiftAnything" | awk '{print $1}')" ] && echo UGUALE-alla-copia)"
  codesign --verify --deep --strict "$A" 2>&1 && echo "   codesign verify: ok"
  spctl -a -vv "$A" 2>&1 | sed -n '1,2p' | sed "s#$HOME#<home>#"
  echo "   chiavi di permesso (UsageDescription): $(/usr/libexec/PlistBuddy -c Print "$A/Contents/Info.plist" | grep -c UsageDescription)"
done
