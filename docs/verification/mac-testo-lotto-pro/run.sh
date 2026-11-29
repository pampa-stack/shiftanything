#!/bin/bash
# One cycle of the macOS text-only lot on the MacBook Pro, from the #105/#104 run.sh: install the
# previous release, update with a plain check, open, remove. Usage: run.sh <app-id>, from the proof
# root <worktree>/.prova/proof, which holds lotto-cycle, <app-id>.tsv and .shift-owned. Everything
# (profile, Keychain, downloads, Applications, Trash) stays inside that root; nothing is captured.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
[[ $(uname -m) == arm64 && "$(basename "$root")" == proof && "$(basename "$(dirname "$root")")" == .prova && -O "$root" && -f "$root/.shift-owned" && -f "$root/$id.tsv" ]]
# Only in the background: the person must have been away from keyboard and mouse for 5 minutes.
idle=$(ioreg -c IOHIDSystem | awk '/HIDIdleTime/ && !seen {print int($NF/1000000000); seen=1}')
(( idle >= 300 )) || { echo "WAIT person active ($idle s idle)"; exit 75; }
out="$root/out/$id"
mkdir -p "$out"
profile=$(mktemp -d "$root/profile-$id.XXXXXXXX")
touch "$profile/.shift89-cycle"
stop_app() {
    local pids
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -z "$pids" ]] && return 0
    kill -TERM $pids 2>/dev/null || true
    sleep 5
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && kill -KILL $pids 2>/dev/null || true
    return 0
}
cleanup() {
    stop_app
    if [[ "$profile" == "$root/profile-$id."* && -f "$profile/.shift89-cycle" ]]; then
        find "$profile" -xdev -depth -delete
    fi
}
trap cleanup EXIT
printf 'synthetic user data\n' > "$profile/synthetic-user-data.txt"
mkdir -p "$profile/"{tmp,Applications,.Trash,Library/Caches/ShiftAnything,Library/Keychains}
# A throwaway Keychain inside the profile, the default only for this profile's preferences.
penv=(env -i HOME="$profile" CFFIXED_USER_HOME="$profile" TMPDIR="$profile/tmp" PATH=/usr/bin:/bin:/usr/sbin:/sbin)
"${penv[@]}" security create-keychain -p '' "$profile/Library/Keychains/login.keychain-db"
"${penv[@]}" security default-keychain -d user -s "$profile/Library/Keychains/login.keychain-db"
"${penv[@]}" security list-keychains -d user -s "$profile/Library/Keychains/login.keychain-db"
printf 'KEYCHAIN %s\n' "$("${penv[@]}" security default-keychain -d user | sed "s|$profile|<profile>|")"
# Seed the release list with the two official releases, so listing versions needs no API quota.
python3 -I - "$id" "$root/$id.tsv" "$root/repos.tsv" "$profile/Library/Caches/ShiftAnything/releases.json" <<'PY'
from pathlib import Path
import json, sys, time
app, tsv, repos, cache = sys.argv[1:]
repo = dict(line.split('\t') for line in Path(repos).read_text().splitlines())[app]
releases = []
for line in Path(tsv).read_text().splitlines():
    tag, name, size, digest, url = line.split('\t')
    releases.append(dict(tag=tag, version=tag.removeprefix('v'), name=tag, published_at=None,
                         html_url=f'https://github.com/{repo}/releases/tag/{tag}', notes='',
                         prerelease=False, assets=[dict(name=name, size=int(size), sha256=digest, url=url)]))
Path(cache).write_text(json.dumps({'entries': {}, 'versions': {repo: [int(time.time()), releases[::-1]]}}) + '\n')
PY
sw_vers -productVersion
spctl --status || true
run_phase() {
    "${penv[@]}" SHIFT89_LAUNCH_ARGS="" "$root/lotto-cycle" "$id" "$1"
}
check_bundle() {
    local bundle exe rc=0
    bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' -print -quit)
    printf 'APPLICATIONS %s\n' "$(ls -A "$profile/Applications" | tr '\n' ' ')"
    exe=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$bundle/Contents/Info.plist")
    printf 'ARCHS %s\n' "$(/usr/bin/lipo -archs "$bundle/Contents/MacOS/$exe" 2>&1)"
    /usr/bin/lipo "$bundle/Contents/MacOS/$exe" -verify_arch arm64 || { echo "FAIL not arm64"; rc=1; }
    /usr/bin/codesign --verify --all-architectures --deep --strict "$bundle" 2>&1 | sed "s|$profile|<profile>|g" || true
    /usr/bin/codesign --verify --all-architectures --deep --strict "$bundle" 2>/dev/null || { echo "FAIL codesign verify"; rc=1; }
    /usr/bin/codesign -dv "$bundle" 2>&1 | grep -E '^(Identifier|TeamIdentifier)=' || true
    /usr/sbin/spctl -a -vv -t execute "$bundle" 2>&1 | sed "s|$profile|<profile>|g" || true
    /usr/sbin/spctl -a -t execute "$bundle" 2>/dev/null || { echo "FAIL gatekeeper"; rc=1; }
    printf 'BUNDLE VERSION %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
    (( rc == 0 )) || return 1
    printf 'PASS ARCHITECTURE SIGNATURE GATEKEEPER %s\n' "$1"
}
run_phase install 2>&1 | sed "s|$profile|<profile>|g"
check_bundle install
run_phase update 2>&1 | sed "s|$profile|<profile>|g"
check_bundle update
idle=$(ioreg -c IOHIDSystem | awk '/HIDIdleTime/ && !seen {print int($NF/1000000000); seen=1}')
(( idle >= 300 )) || { echo "STOP person came back before opening ($idle s idle)"; exit 75; }
run_phase open 2>&1 | sed "s|$profile|<profile>|g"
# Text only (no screen captures of the Mac): processes started from the managed bundle, and the
# window text read through the accessibility tree by `orca computer`, with no screenshot.
pids=""
for _ in $(seq 1 60); do
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && break
    sleep 1
done
[[ -n "$pids" ]] || { echo "FAIL no process"; exit 1; }
sleep "${SHIFT89_SETTLE:-8}"
printf 'PROCESSES %s\n' "$(pgrep -fl "^$profile/Applications/" | sed "s|$profile|<profile>|g" | cut -c1-200 | tr '\n' ';')"
main=$(pgrep -o -f "^$profile/Applications/[^/]*\.app/Contents/MacOS/")
printf 'WINDOWS %s\n' "$(timeout 20 orca computer list-windows --app "pid:$main" 2>&1 | tr '\n' ' ' | head -c 400)" || true
timeout 30 orca computer get-app-state --app "pid:$main" --no-screenshot --max-elements 25 2>&1 | sed "s|$profile|<profile>|g" | cut -c1-160 | sed 's/^/A11Y /' || true
bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' -print -quit)
printf 'VERSION WHILE OPEN %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
stop_app
run_phase remove 2>&1 | sed "s|$profile|<profile>|g"
test "$(cat "$profile/synthetic-user-data.txt")" = 'synthetic user data'
printf 'PASS NATIVE CYCLE %s, private Trash and synthetic data preserved\n' "$id"
