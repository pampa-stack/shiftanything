#!/bin/bash
# Static checks only. Run from the dedicated Air proof directory; never opens an app.
set -euo pipefail
umask 077
root=$(pwd -P)
[[ $(uname -m) == arm64 && ${root##*/} == proof && -f .shift-owned && -f .air-authorized ]]
source "$root/permission-keys.sh"
id=$1; tag=$2; name=$3; url=$4
[[ $id =~ ^[a-z0-9-]+$ && $tag =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ && $name != */* ]]
if [[ $id == wireshark ]]; then
 [[ $tag =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && $name == "Wireshark $tag.dmg" && $url == "https://www.wireshark.org/download/osx/all-versions/Wireshark%20${tag}.dmg" ]]
else
 [[ $url == https://github.com/*/releases/download/* ]]
fi
work="$root/preflight/$id/$tag"
[[ ! -e $work ]]
mkdir -p "$work/mount"
printf '%s\n' "$work" >> "$root/cleanup-paths.txt"
mounted=0
cleanup() { if (( mounted )); then hdiutil detach "$work/mount" >/dev/null; fi; }
trap cleanup EXIT
date -Iseconds
free=$(df -g "$root" | awk 'NR==2 {print $4}'); (( free >= 9 ))
file="$work/$name"
curl --proto '=https' --proto-redir '=https' -fLsS --max-time 300 --max-filesize 1800000000 -o "$file" "$url"
printf 'ARTIFACT %s %s %s\n' "$(shasum -a 256 "$file" | awk '{print $1}')" "$(stat -f %z "$file")" "$url"
case $name in
 *.dmg)
  # Refuse licence dialogs before attaching the image.
  hdiutil imageinfo -plist "$file" > "$work/imageinfo.plist"
  python3 -I -B - "$work/imageinfo.plist" <<'PY'
import plistlib,sys
p=plistlib.load(open(sys.argv[1],'rb'))
if p.get('Properties',{}).get('Software License Agreement',False):
 print('STOP image has a software licence agreement');sys.exit(1)
PY
  hdiutil attach -readonly -nobrowse -noautoopen -verify -mountpoint "$work/mount" "$file" >/dev/null
  mounted=1; dir="$work/mount";;
 *.zip) mkdir "$work/extracted"; ditto -x -k "$file" "$work/extracted"; dir="$work/extracted";;
 *) echo 'STOP unsupported archive'; exit 1;;
esac
bundle=$(find "$dir" -maxdepth 2 -name '*.app' -type d -print)
[[ -n $bundle && $(printf '%s\n' "$bundle" | wc -l) == 1 ]]
plist="$bundle/Contents/Info.plist"
printf 'BUNDLE %s\n' "${bundle##*/}"
for key in CFBundleIdentifier CFBundleShortVersionString CFBundleVersion CFBundleExecutable; do
 printf '%s=%s\n' "$key" "$(/usr/libexec/PlistBuddy -c "Print :$key" "$plist" 2>/dev/null || true)"
done
exe=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$plist")
lipo -archs "$bundle/Contents/MacOS/$exe"
lipo "$bundle/Contents/MacOS/$exe" -verify_arch arm64
codesign -dv "$bundle" 2>&1 | sed -n '/^Identifier=/p;/^TeamIdentifier=/p'
codesign --verify --all-architectures --deep --strict "$bundle"
verdict=$(spctl -a -vv -t execute "$bundle" 2>&1) || { printf '%s\n' "$verdict"; exit 1; }
printf '%s\n' "$verdict"
[[ $verdict == *'source=Notarized Developer ID'* ]]
permission_keys "$bundle"
printf 'PASS STATIC PREFLIGHT %s %s; app never opened\n' "$id" "$tag"
