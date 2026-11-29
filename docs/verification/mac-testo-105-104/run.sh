#!/bin/bash
# One #105/#104 cycle on the MacBook Air, from the #89 run.sh without screen captures: install the
# previous release, update with a plain check, open, remove. Usage: run.sh <app-id> from the proof
# root ~/shift-105-104/proof, which holds shift105-cycle, <app-id>.tsv and .shift-owned.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
[[ $(uname -m) == arm64 && "$root" == "$HOME/shift-105-104/proof" && -O "$root" && -f "$root/.shift-owned" && -f "$root/$id.tsv" ]]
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
mkdir -p "$profile/"{tmp,Applications,.Trash,Library/Caches/ShiftAnything}
# Seed the release list with the two official releases, so listing versions needs no API quota.
python3 -I - "$id" "$root/$id.tsv" "$profile/Library/Caches/ShiftAnything/releases.json" <<'PY'
from pathlib import Path
import json, sys, time
repos = {
    "floorp": "Floorp-Projects/Floorp", "iina": "iina/iina", "localai": "mudler/LocalAI",
    "magpie": "yetone/magpie", "openclaw": "openclaw/openclaw", "gridcraft": "storytold/gridcraft",
}
app, tsv, cache = sys.argv[1:]
repo = repos[app]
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
launch_args=""
run_phase() {
    env -i HOME="$profile" CFFIXED_USER_HOME="$profile" TMPDIR="$profile/tmp" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        SHIFT89_LAUNCH_ARGS="$launch_args" SHIFT89_PIN_UPDATE="${SHIFT89_PIN_UPDATE:-0}" "$root/shift105-cycle" "$id" "$1"
}
check_bundle() {
    local bundle
    bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' | head -1)
    local exe
    exe=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$bundle/Contents/Info.plist")
    /usr/bin/lipo "$bundle/Contents/MacOS/$exe" -verify_arch arm64
    /usr/bin/codesign --verify --all-architectures --deep --strict "$bundle"
    /usr/bin/codesign -dv "$bundle" 2>&1 | grep -E '^(Identifier|TeamIdentifier)='
    /usr/sbin/spctl -a -vv -t execute "$bundle" 2>&1
    printf 'BUNDLE VERSION %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
    printf 'PASS ARCHITECTURE SIGNATURE GATEKEEPER %s\n' "$1"
}
run_phase install
check_bundle install
run_phase update
check_bundle update
run_phase open
# Text only (no screen captures of the Mac): the processes started from the managed bundle.
pids=""
for _ in $(seq 1 60); do
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && break
    sleep 1
done
[[ -n "$pids" ]] || { echo "FAIL no process"; exit 1; }
sleep "${SHIFT89_SETTLE:-8}"
printf 'PROCESSES %s\n' "$(pgrep -fl "^$profile/Applications/" | sed "s|$profile|<profile>|g" | cut -c1-200 | tr '\n' ';')"
bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' | head -1)
printf 'VERSION WHILE OPEN %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
stop_app
run_phase remove
test "$(cat "$profile/synthetic-user-data.txt")" = 'synthetic user data'
printf 'PASS NATIVE CYCLE %s, private Trash and synthetic data preserved\n' "$id"
