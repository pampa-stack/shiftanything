#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
profile=$2
out=$3
[[ "$HOME" == "$profile" && -f "$profile/.shift280-profile" ]]
source "$root/permission-keys.sh"
penv=(env -i HOME="$profile" CFFIXED_USER_HOME="$profile" TMPDIR="$profile/tmp" PATH=/usr/bin:/bin:/usr/sbin:/sbin)
stop_app() {
    local pids
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -z "$pids" ]] && return 0
    kill -TERM $pids 2>/dev/null || true
    sleep 5
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && kill -KILL $pids 2>/dev/null || true
    [[ -z "$(pgrep -f "^$profile/Applications/" || true)" ]] || { echo "FAIL app processes survived stop"; return 1; }
    echo "PASS APP PROCESSES ABSENT BEFORE REMOVE"
    return 0
}
# Seed the release list with the two official releases, so listing versions needs no API quota.
python3 -I -B - "$id" "$root/$id.tsv" "$root/repos.tsv" "$profile/Library/Caches/ShiftAnything/releases.json" <<'PY'
from pathlib import Path
import json, sys, time
app, tsv, repos, cache = sys.argv[1:]
repo = dict(line.split('\t') for line in Path(repos).read_text().splitlines())[app]
releases = []
for line in Path(tsv).read_text().splitlines():
    tag, name, size, digest, url = line.split('\t')
    releases.append(dict(tag=tag, version=(tag.removeprefix('desktop-').removeprefix('v') + ('.0' if tag.count('.') == 1 else '')), name=tag, published_at=None,
                         html_url=f'https://github.com/{repo}/releases/tag/{tag}', notes='',
                         prerelease=False, assets=[dict(name=name, size=int(size), sha256=digest, url=url)]))
Path(cache).write_text(json.dumps({'entries': {}, 'versions': {repo: [int(time.time()), releases[::-1]]}}) + '\n')
PY
sw_vers -productVersion
spctl --status || true
run_phase() {
    local free
    free=$(df -g "$root" | awk 'NR==2 {print $4}'); (( free >= 9 )) || { echo "STOP disk $free GiB"; return 3; }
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
    # Never opened when it carries a permission macOS could ask about, even one used only later.
    permission_keys "$bundle" || { echo "FAIL permission keys: the app is not opened"; return 1; }
}
check_system_windows() {
for agent in UserNotificationCenter SecurityAgent universalAccessAuthWarn CoreServicesUIAgent; do
    agent_pid=$(pgrep -x "$agent" || true)
    [[ -z "$agent_pid" ]] && continue
    agent_state=$("$root/timeout" 20 "$root/ax" "${agent_pid%%$'\n'*}" tree 2>&1) && read_ok=1 || read_ok=0
    if [[ $agent_state == *"AXWindow"* ]]; then
        printf '%s\n' "$agent_state" | sed "s|$profile|<profile>|g" | sed 's/^/SYSTEM A11Y /'
        echo "FAIL system permission window from $agent: not answered, the app is closed"
        exit 1
    fi
    if (( read_ok == 0 )) && [[ $agent_state != *"NO WINDOWS"* ]]; then
        echo "FAIL could not read the windows of $agent: the app is closed"
        exit 1
    fi
done
}
run_phase install 2>&1 | sed "s|$profile|<profile>|g"
check_bundle install
run_phase update 2>&1 | sed "s|$profile|<profile>|g"
check_bundle update
[[ -f "$root/.air-authorized" ]] || exit 77
check_system_windows
opened=$(date '+%Y-%m-%d %H:%M:%S')
run_phase open 2>&1 | sed "s|$profile|<profile>|g"
# Text only (no screen captures of the Mac): processes started from the managed bundle, and the
# window text read through the accessibility tree by the native AX helper, with no screenshot.
pids=""
for _ in $(seq 1 60); do
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && break
    sleep 1
done
[[ -n "$pids" ]] || { echo "FAIL no process"; exit 1; }
sleep "${SHIFT89_SETTLE:-8}"
printf 'PROCESSES %s\n' "$(pgrep -fl "^$profile/Applications/" | sed "s|$profile|<profile>|g" | cut -c1-200 | tr '\n' ';')"
# A system permission window left open by the app is read as text and never answered.
check_system_windows
main=$(pgrep -o -f "^$profile/Applications/[^/]*\.app/Contents/MacOS/") || { echo "FAIL the app exited after opening"; exit 1; }
# Air is dedicated to this task; activating only this profile's process is authorized.
/usr/bin/osascript - "$main" <<'ACTIVATE'
on run argv
    tell application "System Events"
        set frontmost of (first application process whose unix id is (item 1 of argv as integer)) to true
    end tell
end run
ACTIVATE
window_state=""
for attempt in $(seq 1 15); do
    window_state=$("$root/timeout" 5 "$root/ax" "$main" tree 2>&1) && break
    printf 'WAIT WINDOW attempt=%s %s\n' "$attempt" "$window_state"
    sleep 2
done
[[ "$window_state" == *"AXWindow"* ]] || { echo "FAIL no window"; exit 1; }
printf '%s\n' "$window_state" | sed "s|$profile|<profile>|g" | cut -c1-200 | sed 's/^/A11Y /'
bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' -print -quit)
# Permission requests (TCC) made by the app since it was opened, from the system log, as text:
# the service asked for and whether the system showed a prompt. Nothing is ever answered.
bid=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$bundle/Contents/Info.plist")
"$root/timeout" 90 log show --start "$opened" --style compact --predicate 'subsystem == "com.apple.TCC"' > "$profile/tmp/tcc.log" 2>/dev/null || { echo "FAIL system log not read"; exit 1; }
grep -q "identifier=$bid," "$profile/tmp/tcc.log" || { echo "FAIL no TCC line for $bid in the system log: the check would see nothing"; exit 1; }
python3 -I -B - "$bid" "$profile/tmp/tcc.log" <<'PY'
import re, sys
bid, path = sys.argv[1:]
lines = open(path, errors='replace').read().splitlines()
ours = {m.group(1) for l in lines if 'AUTHREQ_ATTRIBUTION' in l and (f'identifier={bid},' in l)
        for m in [re.search(r'msgID=([0-9.]+)', l)] if m}
asked = {}
for l in lines:
    m = re.search(r'msgID=([0-9.]+)', l)
    if not m or m.group(1) not in ours:
        continue
    s = re.search(r'service=(kTCCService\w+)', l)
    if s:
        check = 'preflight' if 'preflight=yes' in l else 'request'
        asked.setdefault(m.group(1), [f'{s.group(1)[11:]}:{check}', False])
    if 'PROMPT' in l.upper() and m.group(1) in asked:
        asked[m.group(1)][1] = True
services = sorted({service for service, _ in asked.values()})
prompted = sorted({service for service, shown in asked.values() if shown})
print(f'TCC requests={services or "none"} prompted={prompted or "none"}')
if prompted:
    print('FAIL permission prompt')
    sys.exit(1)
PY
printf 'VERSION WHILE OPEN %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
stop_app
run_phase remove 2>&1 | sed "s|$profile|<profile>|g"
test "$(cat "$profile/synthetic-user-data.txt")" = 'synthetic user data'
