#!/bin/bash
# One #55 cycle on the MacBook Air: install the previous release, update, open, capture, remove.
# Usage: run.sh <app-id> (from the proof root /private/tmp/shift55-mac.*, which holds
# shift55-cycle, winid, <app-id>.tsv and .shift-owned). Evidence goes to <root>/out/<app-id>/.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
[[ $(uname -m) == arm64 && "$root" == /private/tmp/shift55-mac.* && -O "$root" && -f "$root/.shift-owned" && -f "$root/$id.tsv" ]]
out="$root/out/$id"
mkdir -p "$out"
profile=$(mktemp -d "$root/profile-$id.XXXXXXXX")
touch "$profile/.shift55-cycle"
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
    if [[ "$profile" == "$root/profile-$id."* && -f "$profile/.shift55-cycle" ]]; then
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
    "blockbench": "JannisX11/blockbench", "lightcraft": "storytold/lightcraft", "magpie": "yetone/magpie",
    "neovide": "neovide/neovide", "ollama": "ollama/ollama", "openmausbot": "milind-soni/OpenMausBot",
    "orca": "stablyai/orca", "orca-slicer": "OrcaSlicer/OrcaSlicer", "osaurus": "osaurus-ai/osaurus",
    "simplex-chat": "simplex-chat/simplex-chat", "super-productivity": "super-productivity/super-productivity",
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
        SHIFT55_LAUNCH_ARGS="$launch_args" "$root/shift55-cycle" "$id" "$1"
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
if [[ $id == neovide ]]; then
    # Neovide needs Neovim on the login shell's PATH: the official archive, checked by digest.
    nvim="$root/nvim-macos-arm64.tar.gz"
    [[ $(shasum -a 256 "$nvim" | cut -d' ' -f1) == 1dbd148222b051ba6c307c4d17a318ed083df018a4f6a5a0ce46955ffc9ab87b ]]
    tar -xzf "$nvim" -C "$profile"
    xattr -dr com.apple.quarantine "$profile/nvim-macos-arm64" 2>/dev/null || true
    "$profile/nvim-macos-arm64/bin/nvim" --version | head -1
    launch_args=$(printf -- '--neovim-bin\n%s' "$profile/nvim-macos-arm64/bin/nvim")
fi
run_phase open
# Wait for a window of a process started from the managed bundle, then capture that window.
window=""
for _ in $(seq 1 60); do
    pids=$(pgrep -f "^$profile/Applications/" || true)
    if [[ -n "$pids" ]]; then
        window=$("$root/winid" $pids | head -1 | cut -d' ' -f1)
        [[ -n "$window" ]] && break
    fi
    sleep 1
done
printf 'PROCESSES %s\n' "$(pgrep -fl "^$profile/Applications/" | cut -c1-200 | tr '\n' ';')"
capture="-l"
if [[ -z "$window" && ( $id == ollama || $id == osaurus ) ]]; then
    # These live in the menu bar: no app window opens. Their local servers answer instead.
    if [[ $id == ollama ]]; then
        for _ in $(seq 1 30); do curl -fsS -m 2 http://127.0.0.1:11434/api/version > "$out/api-version.json" 2>/dev/null && break; sleep 1; done
        printf 'OLLAMA API %s\n' "$(cat "$out/api-version.json")"
    fi
    sleep 5
    printf 'LISTENING %s\n' "$(lsof -nP -iTCP -sTCP:LISTEN -a -p "$(pgrep -f "^$profile/Applications/" | paste -sd, -)" 2>/dev/null | awk 'NR>1 {print $1, $9}' | sort -u | tr '\n' ';')"
    capture=""
fi
[[ -n "$window" || -z "$capture" ]] || { echo "FAIL no window"; exit 1; }
sleep "${SHIFT55_SETTLE:-8}"
if [[ -n "$capture" ]]; then
    window=$("$root/winid" $(pgrep -f "^$profile/Applications/") | head -1 | cut -d' ' -f1)
    capture="-l$window"
else
    capture="-m"
fi
rm -f "$out/open-new.png" "$out/.captured"
# Terminal holds the Screen Recording permission; ssh sessions do not.
bundle=$(find "$profile/Applications" -maxdepth 1 -name '*.app' | head -1)
# Chromium-based apps stop painting a covered window: bring this copy forward first.
cat > "$root/capture-$id.command" <<EOF
#!/bin/zsh
/usr/bin/open -a "$bundle"
sleep 4
"$root/winlist" $(pgrep -f "^$profile/Applications/" | tr '\n' ' ') > "$out/windows.txt" 2>&1
/usr/sbin/screencapture -x -o $capture "$out/open-new.png"
touch "$out/.captured"
exit 0
EOF
chmod 700 "$root/capture-$id.command"
open -a Terminal "$root/capture-$id.command"
for _ in $(seq 1 30); do [[ -f "$out/.captured" ]] && break; sleep 1; done
rm -f "$root/capture-$id.command" "$out/.captured"
[[ -s "$out/open-new.png" ]] || { echo "FAIL no capture"; exit 1; }
printf 'CAPTURE %s %s\n' "$capture" "$(file -b "$out/open-new.png")"
stop_app
run_phase remove
test "$(cat "$profile/synthetic-user-data.txt")" = 'synthetic user data'
printf 'PASS NATIVE CYCLE %s, private Trash and synthetic data preserved\n' "$id"
