#!/bin/bash
# Sull'Air: monta in sola lettura (senza finestra: -nobrowse) i DMG ufficiali di PhotoCraft 0.24.3 e 0.24.4 e mostra gli attributi del Finder
# che portano e cosa dice `codesign --verify --deep --strict` PRIMA e DOPO la pulizia fatta sul clone (solo FinderInfo e ResourceFork).
set -u
B=$HOME/lavori/prova-503; M=$B/mnt-dmg
for V in 0.24.3 0.24.4; do
  F=$B/dl/photocraft-$V-macos-universal.dmg; echo "== $V  ora=$(date -u +%FT%TZ)  dmg sha256=$(shasum -a 256 "$F" | cut -c1-16)…"
  mkdir -p "$M"; hdiutil attach -readonly -nobrowse -noverify -mountpoint "$M" "$F" >/dev/null || exit 1
  echo "attributi del Finder nel dmg montato:"; xattr -rs "$M/PhotoCraft.app" | grep -E "com.apple.FinderInfo|com.apple.ResourceFork" | sed "s#$M/##" | sort | head -12
  echo "attributi che NON sono del Finder (non vanno toccati): $(xattr -rs "$M/PhotoCraft.app" | grep -v -E "com.apple.FinderInfo|com.apple.ResourceFork" | sed 's/.*: //' | sort | uniq -c | tr '\n' ';')"
  echo "codesign --verify --deep --strict sul dmg montato: $(codesign --verify --deep --strict "$M/PhotoCraft.app" 2>&1 | head -2 | sed "s#$M/##g" | tr '\n' ' ')"
  C=$B/clone; rm -rf "$C"; mkdir "$C"; ditto --rsrc --extattr --noacl "$M/PhotoCraft.app" "$C/PhotoCraft.app"
  xattr -d -r -s com.apple.FinderInfo "$C/PhotoCraft.app"; xattr -d -r -s com.apple.ResourceFork "$C/PhotoCraft.app"
  if codesign --verify --deep --strict "$C/PhotoCraft.app" >/dev/null 2>&1; then R="valido (codesign --strict ok)"; else R="FALLITO"; fi
  echo "dopo la pulizia, sul clone: $R; attributi del Finder rimasti: $(xattr -rs "$C/PhotoCraft.app" | grep -c -E 'com.apple.FinderInfo|com.apple.ResourceFork')"
  echo "spctl sul clone: $(spctl -a -vv "$C/PhotoCraft.app" 2>&1 | sed -n 's/^source=//p')"
  rm -rf "$C"; hdiutil detach "$M" >/dev/null; rmdir "$M"
done
