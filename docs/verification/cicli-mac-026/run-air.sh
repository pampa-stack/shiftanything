#!/bin/bash
# Text-only Air cycle, adapted from the Pro #105/#104 run.sh: install the
# previous release, update with a plain check, open, remove. Usage: run.sh <app-id>, from the proof
# root <worktree>/.prova/proof, which holds lotto-cycle, <app-id>.tsv and .shift-owned. Everything
# (profile, Keychain, downloads, Applications, Trash) stays inside that root; nothing is captured.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
# shellcheck source=permission-keys.sh
source "$root/permission-keys.sh"
[[ $(uname -m) == arm64 && "$(basename "$root")" == proof && "$(basename "$(dirname "$root")")" == .prova && -O "$root" && -f "$root/.shift-owned" && -f "$root/$id.tsv" ]]
# MAIN assigned the unused Air explicitly on 7 December, exempting its idle wait.
[[ -f "$root/.air-authorized" ]] || { echo "STOP Air authorization marker missing"; exit 77; }
echo "AIR assigned by MAIN; no personal-input idle wait"
free=$(df -g "$root" | awk 'NR==2 {print $4}'); (( free >= 9 )) || { echo "STOP disk $free GiB"; exit 3; }
out="$root/out/$id"
mkdir -p "$out"
profile=$(mktemp -d "$root/profile-$id.XXXXXXXX")
touch "$profile/.shift89-cycle"
printf '%s\n' "$profile" "$out/outside-before.txt" >> "$root/cleanup-paths.txt"
stop_app() {
    local pids
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -z "$pids" ]] && return 0
    kill -TERM $pids 2>/dev/null || true
    sleep 5
    pids=$(pgrep -f "^$profile/Applications/" || true)
    [[ -n "$pids" ]] && kill -KILL $pids 2>/dev/null || true
    [[ -z "$(pgrep -f "^$profile/Applications/" || true)" ]] || { echo "FAIL app processes survived cleanup"; return 1; }
    echo "PASS APP PROCESSES ABSENT"
    return 0
}
# The person's own Keychain settings, read before anything runs; they must never change.
real_default=$(security default-keychain -d user)
real_list=$(security list-keychains -d user)
cleanup() {
    local status=$? left
    stop_app || status=1
    if [[ "$(security default-keychain -d user)" != "$real_default" || "$(security list-keychains -d user)" != "$real_list" ]]; then
        echo "FAIL personal Keychain settings changed: stop, no automatic write"
        status=1
    fi
    # Checked on every exit, also after a failure: new top-level names only, never contents.
    if [[ -f "$out/outside-before.txt" ]]; then
        left=$(outside | diff "$out/outside-before.txt" - | grep '^>' || true)
        rm -f "$out/outside-before.txt"
        if [[ -n "$left" ]]; then
            printf 'LEFT OUTSIDE THE PROFILE %s\n' "$(printf '%s' "$left" | tr '\n' ' ')"
            status=1
        else
            printf 'PASS NO NEW NAME OUTSIDE THE PROFILE\n'
        fi
    fi
    if [[ "$profile" == "$root/profile-$id."* && -f "$profile/.shift89-cycle" ]]; then
        python3 -I -B - "$root" "$profile" <<'CLEANPY'
from pathlib import Path
import shutil,sys
root,profile=map(Path,sys.argv[1:]); planned=set((root/'cleanup-paths.txt').read_text().splitlines())
assert str(profile) in planned and profile.parent==root and (profile/'.shift89-cycle').is_file()
shutil.rmtree(profile)
assert not profile.exists()
print("PASS PROFILE REMOVED")
CLEANPY
    fi
    if (( status == 0 )); then
        printf 'PASS NATIVE CYCLE %s, private Trash and synthetic data preserved\n' "$id"
    fi
    exit "$status"
}
trap cleanup EXIT
# Top-level names only (never contents) of the personal folders an app could write to despite
# the profile: a file added inside an existing folder, or a changed one, is not seen.
outside() {
    local d
    for d in Preferences "Application Support" Caches Containers "Group Containers" "Saved Application State" HTTPStorages Logs WebKit LaunchAgents Cookies; do
        { ls -1A "$HOME/Library/$d" 2>/dev/null || true; } | sed "s|^|~/Library/$d/|"
    done
    ls -1A "$HOME" | sed 's|^|~/|'
    ls -1A /Applications | sed 's|^|/Applications/|'
    security default-keychain -d user | sed 's|^|KEYCHAIN |'
}
outside > "$out/outside-before.txt"
printf 'synthetic user data\n' > "$profile/synthetic-user-data.txt"
mkdir -p "$profile/"{tmp,Applications,.Trash,Library/Caches/ShiftAnything,Library/Keychains}
touch "$profile/.shift280-profile"
python3 -B "$root/keychain-session.py" "$profile" --timeout "${SHIFT_CYCLE_SECONDS:-300}" -- /bin/bash "$root/run-air-inner.sh" "$id" "$profile" "$out"
