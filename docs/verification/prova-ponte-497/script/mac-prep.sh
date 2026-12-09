#!/bin/bash
# Prepara 3 copie vere (0.21.0 da copia, 0.24.0 e 0.25.0 da DMG ufficiali) in cartelle separate
set -u
B=$HOME/lavori/prova-ponte-497
mkdir -p $B/dl
cd $B
echo "ora: $(date -u +%FT%TZ)"
for v in 0.24.0 0.25.0; do
  [ -f dl/SHA256SUMS-$v.txt ] || curl -sfL -o dl/SHA256SUMS-$v.txt https://github.com/pampa-stack/shiftanything/releases/download/v$v/SHA256SUMS.txt
  f=ShiftAnything-$v-macos-arm64.dmg
  [ -f dl/$f ] || curl -sfL -o dl/$f https://github.com/pampa-stack/shiftanything/releases/download/v$v/$f
  exp=$(grep " $f\$" dl/SHA256SUMS-$v.txt | awk '{print $1}')
  got=$(shasum -a 256 dl/$f | awk '{print $1}')
  echo "$f atteso=$exp ottenuto=$got $([ "$exp" = "$got" ] && echo OK || echo DIVERSO)"
  mkdir -p p$v; rm -rf mnt$v; mkdir mnt$v
  hdiutil attach -readonly -nobrowse -noverify -mountpoint $PWD/mnt$v dl/$f >/dev/null && ditto "$PWD/mnt$v/Sh*ftAnything.app" "p$v/Sh*ftAnything.app" ; hdiutil detach $PWD/mnt$v >/dev/null; rmdir mnt$v
done
mkdir -p p0.21.0; ditto "$HOME/lavori/agg-0271/ShiftAnything-0.21.0.app" "p0.21.0/Sh*ftAnything.app"
for v in 0.21.0 0.24.0 0.25.0; do
  A="p$v/Sh*ftAnything.app"
  echo "== $v plist=$(defaults read "$PWD/$A/Contents/Info" CFBundleShortVersionString) bin=$(shasum -a 256 "$A/Contents/MacOS/ShiftAnything"|cut -c1-12)"
  codesign --verify --deep --strict "$A" 2>&1 && echo "codesign ok"
  spctl -a -vv "$A" 2>&1 | head -3
  /usr/libexec/PlistBuddy -c Print "$A/Contents/Info.plist" | grep -c UsageDescription
done
