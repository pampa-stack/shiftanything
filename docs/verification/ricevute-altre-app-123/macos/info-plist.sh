#!/bin/bash
# Read the Info.plist of each official DMG of the 15 apps without opening anything.
set -uo pipefail
root=/Users/pampa/orca/workspaces/shiftanything/ricevute-mac-123/.proof123mac
for app in soundcraft anicraft texturecraft cadcraft deckcraft designcraft effectcraft figcraft filmcraft lightcraft pdfcraft photocraft vectorcraft wordcraft solidcraft; do
  while IFS=$'\t' read -r tag name size digest url; do
    free=$(df -g / | awk 'NR==2 {print $4}'); ((free >= 10)) || { echo "STOP disk $free"; exit 3; }
    dl=$(mktemp -d "$root/survey-$app.XXXXXX")
    curl -fsSL --retry 3 -o "$dl/$name" "$url" || { echo "$app $tag DOWNLOAD FAIL"; rmdir "$dl"; continue; }
    sha=$(shasum -a 256 "$dl/$name" | cut -d' ' -f1)
    mkdir "$dl/mnt"
    if hdiutil attach -nobrowse -readonly -noautoopen -mountpoint "$dl/mnt" "$dl/$name" </dev/null >/dev/null 2>&1; then
      appdir=$(find "$dl/mnt" -maxdepth 1 -name '*.app' -print -quit)
      keys=$(plutil -convert xml1 -o - "$appdir/Contents/Info.plist" | grep -oE '<key>NS[A-Za-z]*UsageDescription</key>' | sed -E 's/<\/?key>//g' | sort -u | tr '\n' ' ')
      helpers=""; for d in Library/SystemExtensions Library/LoginItems Library/LaunchServices Library/LaunchAgents Library/LaunchDaemons; do [[ -e "$appdir/Contents/$d" ]] && helpers="$helpers $d"; done
      ent=$(codesign -d --entitlements :- "$appdir" 2>/dev/null | grep -oE '<key>com\.apple\.[a-z.-]*(device|audio|camera|automation|apple-events)[a-z.-]*</key>' | sed -E 's/<\/?key>//g' | tr '\n' ' ')
      echo "$app $tag sha_ok=$([[ $sha == "$digest" ]] && echo y || echo n) keys=[${keys}] helpers=[${helpers}] ent=[${ent}]"
      hdiutil detach "$dl/mnt" -quiet || hdiutil detach "$dl/mnt" -force -quiet
    else
      echo "$app $tag ATTACH FAIL"
    fi
    rm -f "$dl/$name"; rmdir "$dl/mnt" "$dl"
  done < "$root/$app.tsv"
done
echo SURVEY DONE
