#!/bin/bash
# Protected native lifecycle, derived from our run-preliminary.sh.
# Usage: run-native.sh <app-id>
# from <worktree>/.prova/proof with preliminary-jobs.json and .shift-owned.
# Private HOME/Keychain/Trash; no outside-entry deletion. No images.
set -euo pipefail
umask 077
root="$(cd "$(dirname "$0")" && pwd -P)"
id=$1
# shellcheck source=permission-keys.sh
source "$root/permission-keys.sh"
[[ $id =~ ^[a-z0-9-]+$ && $(uname -m) == arm64 && "$(basename "$root")" == proof && "$(basename "$(dirname "$root")")" == .prova && -O "$root" && -f "$root/.shift-owned" && -f "$root/preliminary-jobs.json" ]]
# MAIN assigned the unused Air explicitly on 7 December, exempting its idle wait.
[[ -f "$root/.air-authorized" ]] || { echo "STOP Air authorization marker missing"; exit 77; }
if [[ "$id" == labplot ]]; then
    guard=(--preferences-only)
    # Both opens can spend up to 300 seconds in Gatekeeper before TCC sampling.
    cycle_seconds=1800
else
    /usr/bin/python3 -B "$root/prepare-identity-seed.py" "$root" "$id"
    guard=(--identity-guard "$root/app-identities-$id.json")
    cycle_seconds=300
fi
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
    if [[ "$id" != labplot && -f "$out/outside-before.txt" ]]; then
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
        python3 -I -B - "$root" "$profile" "$out" <<'CLEANPY'
from pathlib import Path
import os,shutil,sys
root,profile,out=map(Path,sys.argv[1:]); planned=set((root/'cleanup-paths.txt').read_text().splitlines())
assert str(profile) in planned and profile.parent==root and (profile/'.shift89-cycle').is_file()
assert not os.path.ismount(profile/'tmp/mount'), 'STOP: private image still mounted; profile retained'
for path in sorted((profile/'Library/Preferences').rglob('*.plist')):
    print('PRIVATE PREFERENCE PATH', path.relative_to(profile))
backup=profile/'.outside-backup'
if backup.exists():
    retained=out/('outside-backup-'+profile.name)
    with (root/'cleanup-paths.txt').open('a') as plan:
        plan.write(str(retained)+'\n')
    assert not retained.exists() and not backup.is_symlink()
    backup.rename(retained)
    shutil.copy2(profile/'outside-cleanup-paths.txt', retained/'cleanup-paths.txt')
    shutil.copy2(profile/'outside-baseline.json', retained/'baseline-metadata.json')
    print('BACKUP RETAINED PRIVATE', retained)
shutil.rmtree(profile)
assert not profile.exists()
print("PASS PROFILE REMOVED")
CLEANPY
    fi
    if (( status == 0 )) && [[ "$id" == labplot || "$id" == wireshark ]]; then
        printf 'PASS preference isolation with direct test launch %s\n' "$id"
    elif (( status == 0 )); then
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
if [[ "$id" != labplot ]]; then
    outside > "$out/outside-before.txt"
fi
printf 'synthetic user data\n' > "$profile/synthetic-user-data.txt"
mkdir -p "$profile/"{tmp,Applications,.Trash,Library/Caches/ShiftAnything,Library/Keychains}
touch "$profile/.shift280-profile"
/usr/bin/python3 -B "$root/keychain-session.py" "$profile" "${guard[@]}" --timeout "${SHIFT_CYCLE_SECONDS:-$cycle_seconds}" -- /usr/bin/python3 -B "$root/native-cycle.py" "$id" "$profile" "$out"
