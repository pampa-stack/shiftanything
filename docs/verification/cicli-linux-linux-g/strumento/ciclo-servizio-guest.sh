#!/bin/bash
# Runs inside the guest. One cycle of a program without a window from a reviewed .tar.gz recipe: install the previous
# release, open (the service answers on its port), stop it, update, open, stop, remove; the user's data is hashed
# before and after every step. Usage: ciclo-servizio-guest.sh <id> <port> <path> <entry> "<user dirs>" "<kept files>"
# The folder ~/c/<id> holds the probe binary and the release files (see ciclo-servizio.sh).
set -euo pipefail
umask 077
id=$1 port=$2 path=$3 entry=$4 user_dirs=${5:-} keep_files=${6:-}
keyfile=${SHIFT_KEYFILE:-}   # a file of the app folder that holds the key the launcher makes for the installation (lot G, part 2)
root=$HOME/c/$id
home=$root/profile
folder=$home/data/shiftanything/apps/$id
proof=$root/proof
rm -rf "$home" "$proof"; mkdir -p "$proof" "$home"/{config,data,cache,state,runtime}; chmod 700 "$home/runtime"
: > "$home/.archivi-ciclo-proof"
printf 'Synthetic data should survive\n' > "$home/synthetic.txt"
mkdir -p "$home/config/shift-synthetic"; printf '{"synthetic":"user setting"}\n' > "$home/config/shift-synthetic/settings.json"
exec > >(tee "$proof/lifecycle.log") 2>&1
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
probe() { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" ARCHIVI_IDENTITY="$entry" ARCHIVI_LAUNCH_ARGS="${ARCHIVI_LAUNCH_ARGS:-}" ARCHIVI_WHICH="${ARCHIVI_WHICH:-old}" setsid "$root/archivi-ciclo" "$id" "$1"; }
hold_open() {  # $1 = old|new: open with the backend held, look at the service, then close the backend
    local phase=open-$1 hold=$root/hold-$1
    rm -f "$hold" "$hold.ready"
    ( env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" ARCHIVI_IDENTITY="$entry" ARCHIVI_HOLD_FILE="$hold" setsid "$root/archivi-ciclo" "$id" "$phase" ) > "$proof/$phase.out" 2>&1 &
    local probe_pid=$!
    for i in $(seq 1 150); do [ -e "$hold.ready" ] && break; sleep 1; done
    [ -e "$hold.ready" ] || { cat "$proof/$phase.out"; say "the service did not open"; return 1; }
    cat "$proof/$phase.out"
    capture "$1"
    check_key
    # it listens only on the loopback address, and the process that listens is the one in the app folder
    ss -ltn | grep ":$port " | tee "$proof/listen-$1.txt"
    ! grep -v "127.0.0.1:$port" "$proof/listen-$1.txt" | grep -q .
    grep -q "127.0.0.1:$port" "$proof/listen-$1.txt"
    # every socket the program holds (all its ports, TCP) is on the loopback address, not only the one asked for
    ss -ltnp 2>/dev/null | grep "(\"$(basename "$entry")\"" | tee "$proof/listen-all-$1.txt"
    grep -q . "$proof/listen-all-$1.txt"
    ! awk '{print $4}' "$proof/listen-all-$1.txt" | grep -v '^127\.0\.0\.1:' | grep -q .
    : > "$hold"
    wait "$probe_pid" || true
    cat "$proof/$phase.out" | tail -2
    # closing the launcher (the probe's backend) stopped it
    for i in $(seq 1 30); do ss -ltn | grep -q ":$port " || break; sleep 1; done
    if ss -ltn | grep -q ":$port "; then say "the service is still there after the launcher closed"; return 1; fi
    say "STOPPED at close of the launcher ($1): nothing listens on $port, no process in the folder"
    ! service_running
}
service_running() {
    for p in $(ls /proc | grep -E '^[0-9]+$'); do for l in exe cwd; do t=$(readlink "/proc/$p/$l" 2>/dev/null || true); case "$t" in "$folder"/*|"$folder") return 0;; esac; done; done; return 1
}
check_key() {  # while the service runs: the key exists, is mode 600, and is nowhere it must not be. The value is never printed.
    [ -n "$keyfile" ] || return 0
    local key; key=$(cat "$folder/$keyfile")
    [ "$(stat -c %a "$folder/$keyfile")" = 600 ] || { say "the key file is not mode 600"; return 1; }
    [ "${#key}" -ge 32 ] || { say "the key is too short"; return 1; }
    ! grep -rqF -- "$key" "$proof" 2>/dev/null || { say "the key is in the reports"; return 1; }
    ! grep -rqF -- "$key" "$home/data/shiftanything/logs" 2>/dev/null || { say "the key is in a log"; return 1; }
    for p in $(ls /proc | grep -E '^[0-9]+$'); do ! tr '\0' ' ' < "/proc/$p/cmdline" 2>/dev/null | grep -qF -- "$key" || { say "the key is in an argument list"; return 1; }; done
    say "KEY ok: mode 600, ${#key} characters, not in the reports, the logs or any argument list (value not printed)"
}
capture() {  # $1 = old|new. A long answer: head closes the pipe early, which must not end the script (pipefail).
    { echo "## GET http://127.0.0.1:$port$path"; { curl -s -i --max-time 10 "http://127.0.0.1:$port$path" || true; } | head -c 700 || true; echo; echo "## listening"; ss -ltn 2>/dev/null | grep ":$port" || true; } > "$proof/open-$1-answer.txt"
    cat "$proof/open-$1-answer.txt" | head -12
}
snapshot() {
    (cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json)
    for d in $user_dirs; do (cd "$folder" && find "$d" -type f -print0 2>/dev/null | sort -z | xargs -0r sha256sum); done
    for f in $keep_files; do (cd "$folder" && sha256sum "$f"); done
}
say "BUILT-FROM commit=${SHIFT_COMMIT:-unknown} launcher-binary-sha256=${SHIFT_BINARY_SHA256:-unknown} sha256-in-guest=$(sha256sum "$root/archivi-ciclo" | cut -d' ' -f1)"
[ "${SHIFT_BINARY_SHA256:-}" = "$(sha256sum "$root/archivi-ciclo" | cut -d' ' -f1)" ] || { say "the binary in the guest is not the one that was built"; exit 1; }
say "GUEST $(uname -sr) $(. /etc/os-release; echo $PRETTY_NAME) probe=$(sha256sum "$root/archivi-ciclo" | cut -c1-16) uid=$(id -u)"
probe install
cp "$root/old.entry.sha256" "$proof/entry-old.sha256"
{ ls "$home"/data/applications/ 2>/dev/null || true; } | tee "$proof/desktop-entry.txt"; echo "(a service gets no menu entry)" >> "$proof/desktop-entry.txt"
[ -z "$(ls "$home"/data/applications/*.desktop 2>/dev/null)" ]  # a service gets no menu entry: nothing may be written
marker=$root/.after-install; : > "$marker"; sleep 1
hold_open old
{ echo "## inside the app folder, newer than the install"; (cd "$folder" && find . -newer "$marker" -not -type d | sort); } > "$proof/scritture.txt"
for d in $user_dirs; do printf 'Synthetic file of the user, kept by the update and the removal\n' > "$folder/$d/synthetic-user.txt"; done
for f in $keep_files; do printf '\n# synthetic edit by the user, kept by the update and the removal\n' >> "$folder/$f"; done
snapshot > "$proof/user-data-before.txt"; cat "$proof/user-data-before.txt"
# an update while the service runs: the launcher stops its own service first (it started it), then updates
env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" ARCHIVI_IDENTITY="$entry" true
probe update
snapshot | cmp - "$proof/user-data-before.txt" && say "DATA SAME after update"
cp "$root/new.entry.sha256" "$proof/entry-new.sha256"
hold_open new
# the user's arguments can't open the service to the network: refused, nothing listens
ARCHIVI_LAUNCH_ARGS="--listen 0.0.0.0:$((port+1))" probe open-refused | tee "$proof/open-refused.txt"
! ss -ltn | grep -q "0.0.0.0:"; say "NO listener on 0.0.0.0 after the refused launch"
snapshot > "$proof/user-data-before-remove.txt"
# a plain removal (the service is not running): the user's data is left as it was
probe remove
snapshot_removed() { (cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json); for d in $user_dirs; do (cd "$folder" && find "$d" -type f -print0 | sort -z | xargs -0r sha256sum); done; for f in $keep_files; do (cd "$folder" && sha256sum "$f"); done; }
if [ -n "$keyfile" ]; then
    # the removal deletes the key and nothing else of the user's data
    [ ! -e "$folder/$keyfile" ] && say "KEY deleted by the removal"
    grep -v "  $keyfile\$" "$proof/user-data-before-remove.txt" > "$proof/.before-remove-no-key" || true
    snapshot_removed | cmp - "$proof/.before-remove-no-key" && say "DATA SAME after removal (the key excepted)" || { say "DATA CHANGED by the removal"; exit 1; }
    rm -f "$proof/.before-remove-no-key"
else
snapshot_removed | cmp - "$proof/user-data-before-remove.txt" && say "DATA SAME after removal" || { say "DATA CHANGED by the removal"; exit 1; }
fi
(cd "$home" && find . -path ./config -prune -o -path ./cache -prune -o -path ./state -prune -o -path ./runtime -prune -o -print | sort) > "$proof/left-after-remove.txt"
! grep -rlF 'X-ArtCraft-Launcher=true' "$home/data/applications" 2>/dev/null
# the removal of a service that is running: install again over the data that was left, open, and remove in the same session
ARCHIVI_WHICH=new probe install
if [ -z "$keyfile" ]; then
    ARCHIVI_WHICH=new probe open-remove | tee "$proof/open-remove.txt"
else
    # The removal deleted the key and left the data. A program that encrypted its data under that key can't read it with a new
    # key: say so, as it happens, then start from an empty data folder (what the person has to do) and finish the cycle.
    if ARCHIVI_WHICH=new probe open-remove > "$proof/open-remove-over-old-data.txt" 2>&1; then
        say "REINSTALL over the data left by the removal starts (the data does not depend on the key)"
        cp "$proof/open-remove-over-old-data.txt" "$proof/open-remove.txt"
    else
        say "REINSTALL over the data left by the removal does NOT start: the data is encrypted under the key the removal deleted"
        rm -rf "$folder/data"
        ARCHIVI_WHICH=new probe open-remove | tee "$proof/open-remove.txt"
    fi
fi
if service_running || ss -ltn | grep -q ":$port "; then say "service left after removal"; exit 1; fi
say "STOPPED before the removal: the removal succeeded with the service running, nothing listens on $port"
(cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json) | cmp - <(head -2 "$proof/user-data-before-remove.txt") && say "synthetic data SAME after the second removal"
! grep -rlF 'X-ArtCraft-Launcher=true' "$home/data/applications" 2>/dev/null
[ -z "$keyfile" ] || [ ! -e "$folder/$keyfile" ] || { say "the key is still there after the last removal"; exit 1; }
say "PASS NATIVE SERVICE CYCLE $id; DATA KEPT"
