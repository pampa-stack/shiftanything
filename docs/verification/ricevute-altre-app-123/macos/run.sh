#!/bin/bash
# One #123 cycle on Apple Silicon, from the #105/#104 run.sh (docs/verification/mac-testo-105-104),
# text only: no screen captures. Measure both official disk images with curl, then through the
# launcher install the previous release, open it, update with a plain check, open it, remove it.
# Usage: run.sh <app-id> from the proof root <worktree>/.proof123mac, which holds
# shift123-mac-cycle, winlist (from winlist.swift), <app-id>.tsv and .shift-owned.
#
# The Mac is a person's own computer: before each install or open the script waits until nobody
# has touched it for 5 minutes, it stops under 10 GB free, it does not open an app whose
# Info.plist asks for a protected resource, and it stops at any system prompt without touching it.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
[[ $(uname -m) == arm64 && "$(basename "$root")" == .proof123mac && -O "$root" && -f "$root/.shift-owned" && -f "$root/$id.tsv" && -x "$root/winlist" ]]
worktree=$(dirname "$root")
user_cache=$(getconf DARWIN_USER_CACHE_DIR)
user_temp=$(getconf DARWIN_USER_TEMP_DIR)
clean() { sed -e "s|$worktree|<worktree>|g" -e "s|$user_cache|<user cache>/|g" -e "s|$user_temp|<user temp>/|g" -e "s|$HOME|~|g"; }
out="$root/out/$id"
mkdir -p "$out"
stamp=$(mktemp "$root/started-$id.XXXXXXXX")

wait_idle() {
    local idle
    while :; do
        idle=$(ioreg -c IOHIDSystem | awk '/HIDIdleTime/ && !seen {print int($NF/1000000000); seen=1}')
        ((idle >= 300)) && break
        printf 'WAIT person active (idle %ss)\n' "$idle" >&2
        sleep 300
    done
}
check_disk() {
    local free
    free=$(df -g / | awk 'NR==2 {print $4}')
    ((free >= 10)) || { printf 'STOP disk %s GB free\n' "$free"; exit 3; }
}
# Processes that draw system prompts: Keychain and password (SecurityAgent), privacy and
# notifications (UserNotificationCenter), Gatekeeper and first launch (CoreServicesUIAgent).
# Launch Services may start one of them without a window; only a window on screen stops the cycle.
prompt_pids() { pgrep -x 'SecurityAgent|UserNotificationCenter|CoreServicesUIAgent' | sort | tr '\n' ' ' || true; }
prompts_before=$(prompt_pids)
check_prompts() {
    local now windows
    now=$(prompt_pids)
    # shellcheck disable=SC2086 # one argument per process id
    windows=$("$root/winlist" $now)
    if [[ -n "$windows" ]]; then
        printf 'STOP system prompt on screen at %s: %s\n' "$1" "$(tr '\n' ';' <<<"$windows")"
        exit 4
    fi
    [[ "$now" != "$prompts_before" ]] && printf 'PROMPT PROCESSES at %s: %s(before: %s), no window on screen\n' "$1" "$now" "$prompts_before"
    return 0
}

check_disk
# The official images, measured on the file before the launcher sees them.
dl=$(mktemp -d "$root/dl-$id.XXXXXXXX")
while IFS=$'\t' read -r tag name size digest url; do
    curl -fsSL --retry 3 -o "$dl/$name" "$url"
    bytes=$(stat -f %z "$dl/$name")
    sha=$(shasum -a 256 "$dl/$name" | cut -d' ' -f1)
    rm -f "$dl/$name"
    printf 'DMG %s bytes=%s sha256=%s\n' "$name" "$bytes" "$sha"
    [[ "$bytes" == "$size" && "$sha" == "$digest" ]] || { echo "FAIL $name differs from the GitHub digest $size $digest"; exit 1; }
    printf 'PASS GITHUB DIGEST %s %s\n' "$tag" "$name"
done < "$root/$id.tsv"
rmdir "$dl"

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
system_dirs=()
existed=()
remove_system_dirs() {
    local dir
    for dir in ${system_dirs[@]+"${system_dirs[@]}"}; do
        [[ -d "$dir" && "$dir" == /var/folders/*/"$bundle_id" ]] || continue
        if [[ " ${existed[*]-} " == *" $dir "* ]]; then
            printf 'SYSTEM FOLDER KEPT (it existed before) %s\n' "$(clean <<<"$dir")"
        else
            find "$dir" -xdev -depth -delete
            printf 'SYSTEM FOLDER REMOVED %s\n' "$(clean <<<"$dir")"
        fi
    done
    system_dirs=()
}
cleanup() {
    stop_app
    remove_system_dirs
    if [[ "$profile" == "$root/profile-$id."* && -f "$profile/.shift89-cycle" ]]; then
        find "$profile" -xdev -depth -delete
    fi
}
trap cleanup EXIT
printf 'synthetic user data\n' > "$profile/synthetic-user-data.txt"
mkdir -p "$profile/"{tmp,Applications,.Trash,Library/Caches/ShiftAnything}
# Seed the release list with the two official releases, so listing versions needs no API quota.
python3 -I - "$root/$id.tsv" "$profile/Library/Caches/ShiftAnything/releases.json" <<'PY'
from pathlib import Path
import json, sys, time
tsv, cache = sys.argv[1:]
releases = []
for line in Path(tsv).read_text().splitlines():
    tag, name, size, digest, url = line.split('\t')
    repo = '/'.join(url.split('/')[3:5])
    releases.append(dict(tag=tag, version=tag.removeprefix('v'), name=tag, published_at=None,
                         html_url=f'https://github.com/{repo}/releases/tag/{tag}', notes='',
                         prerelease=False, assets=[dict(name=name, size=int(size), sha256=digest, url=url)]))
Path(cache).write_text(json.dumps({'entries': {}, 'versions': {repo: [int(time.time()), releases[::-1]]}}) + '\n')
PY
sw_vers -productVersion
spctl --status || true
run_phase() {
    env -i HOME="$profile" CFFIXED_USER_HOME="$profile" TMPDIR="$profile/tmp" PATH=/usr/bin:/bin:/usr/sbin:/sbin \
        SHIFT89_PIN_UPDATE="${SHIFT89_PIN_UPDATE:-0}" "$root/shift123-mac-cycle" "$id" "$1" 2>&1 | clean
    return "${PIPESTATUS[0]}"
}
bundle_of() { find "$profile/Applications" -maxdepth 1 -name '*.app' -print -quit; }
check_bundle() {
    local bundle exe
    bundle=$(bundle_of)
    exe=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$bundle/Contents/Info.plist")
    /usr/bin/lipo "$bundle/Contents/MacOS/$exe" -verify_arch arm64
    /usr/bin/codesign --verify --all-architectures --deep --strict "$bundle"
    /usr/bin/codesign -dv "$bundle" 2>&1 | grep -E '^(Identifier|TeamIdentifier)='
    bundle_id=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$bundle/Contents/Info.plist")
    /usr/sbin/spctl -a -vv -t execute "$bundle" 2>&1 | clean
    printf 'BUNDLE VERSION %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
    printf 'PASS ARCHITECTURE SIGNATURE GATEKEEPER %s\n' "$1"
}
# An app that asks for a protected resource at launch would put a prompt on the person's screen:
# it is not opened here.
check_plist() {
    local bundle keys
    bundle=$(bundle_of)
    keys=$(plutil -convert xml1 -o - "$bundle/Contents/Info.plist" | grep -oE '<key>(NS[A-Za-z]*UsageDescription|SMPrivilegedExecutables|SMAuthorizedClients|NSSystemExtensionUsageDescription|LSUIElement)</key>' | sed -E 's/<\/?key>//g' | sort -u | tr '\n' ' ' || true)
    printf 'INFO.PLIST usage keys: %s\n' "${keys:-none}"
    local extras=""
    for dir in Library/SystemExtensions Library/LoginItems Library/LaunchServices Library/LaunchAgents Library/LaunchDaemons; do
        [[ -e "$bundle/Contents/$dir" ]] && extras="$extras $dir"
    done
    printf 'BUNDLE helpers:%s\n' "${extras:- none}"
    # Any usage description is a permission the app may ask for: none is opened here.
    if grep -qE 'UsageDescription|SMPrivilegedExecutables' <<<"$keys" || [[ -n "$extras" ]]; then
        printf 'NOT OPENED ON THIS MAC %s: its Info.plist asks for a protected resource\n' "$1"
        exit 5
    fi
}
open_and_read() {
    local pids pid
    wait_idle
    check_disk
    run_phase "$1"
    pids=""
    for _ in $(seq 1 60); do
        pids=$(pgrep -f "^$profile/Applications/" || true)
        [[ -n "$pids" ]] && break
        sleep 1
    done
    [[ -n "$pids" ]] || { echo "FAIL no process"; exit 1; }
    sleep "${SHIFT89_SETTLE:-8}"
    check_prompts "$1"
    printf 'PROCESSES %s\n' "$(pgrep -fl "^$profile/Applications/" | clean | cut -c1-200 | tr '\n' ';')"
    printf 'VERSION WHILE OPEN %s\n' "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$(bundle_of)/Contents/Info.plist")"
    # The window as text, through the accessibility tree; no screenshot is taken.
    pid=$(pgrep -f "^$profile/Applications/[^/]*\.app/Contents/MacOS/" | awk 'NR==1' || true)
    [[ -n "$pid" ]] || { echo "FAIL the app exited before its window was read"; exit 1; }
    orca computer list-windows --app "pid:$pid" 2>&1 | clean | sed 's/^/WINDOWS /' | head -5 || true
    orca computer get-app-state --app "pid:$pid" --no-screenshot --max-elements 25 2>&1 | clean | sed 's/^/TEXT /' | head -40 || true
    check_prompts "$1"
    stop_app
}

wait_idle
check_disk
run_phase install
check_bundle install
# macOS keeps a per-app shader cache under the per-user cache folder, outside any HOME. Note now,
# before the app first runs, which of these folders exist, so only the ones this cycle made go.
system_dirs=("$(getconf DARWIN_USER_CACHE_DIR)$bundle_id" "$(getconf DARWIN_USER_TEMP_DIR)$bundle_id")
for dir in "${system_dirs[@]}"; do
    if [[ -e "$dir" ]]; then
        existed+=("$dir")
        printf 'SYSTEM FOLDER EXISTED BEFORE %s\n' "$(clean <<<"$dir")"
    fi
done
check_plist install
open_and_read open-old
wait_idle
check_disk
run_phase update
check_bundle update
check_plist update
open_and_read open-new
run_phase remove
test "$(cat "$profile/synthetic-user-data.txt")" = 'synthetic user data'
check_prompts remove
remove_system_dirs
# Nothing of the app outside the worktree: files under the person's Library or the per-user
# temporary folders written since the cycle started, named after the app or its bundle id.
names=(-iname "*$id*")
[[ -n "${bundle_id:-}" ]] && names+=(-o -iname "*$bundle_id*")
leftovers=$(find "$HOME/Library/Application Support" "$HOME/Library/Caches" "$HOME/Library/Preferences" "$HOME/Library/Saved Application State" \
    "$HOME/Library/HTTPStorages" "$HOME/Library/WebKit" "$HOME/Library/Logs" "$(getconf DARWIN_USER_CACHE_DIR)" "$(getconf DARWIN_USER_TEMP_DIR)" \
    -maxdepth 1 -newer "$stamp" \( "${names[@]}" \) 2>/dev/null | clean | tr '\n' ' ' || true)
printf 'OUTSIDE THE WORKTREE %s\n' "${leftovers:-nothing}"
[[ -z "$leftovers" ]] || { echo "FAIL the cycle left files outside the worktree"; exit 6; }
rm -f "$stamp"
printf 'PASS NATIVE CYCLE %s, private Trash and synthetic data preserved\n' "$id"
