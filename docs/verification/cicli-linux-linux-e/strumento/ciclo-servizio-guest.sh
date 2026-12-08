#!/bin/bash
# Runs inside the guest. One cycle of a program without a window from a reviewed .tar.gz recipe: install the previous
# release, open (the service answers on its port), stop it, update, open, stop, remove; the user's data is hashed
# before and after every step. Usage: ciclo-servizio-guest.sh <id> <port> <path> <entry> "<user dirs>" "<kept files>"
# The folder ~/c/<id> holds the probe binary and the release files (see ciclo-servizio.sh).
set -euo pipefail
umask 077
id=$1 port=$2 path=$3 entry=$4 user_dirs=${5:-} keep_files=${6:-}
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
probe() { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" ARCHIVI_IDENTITY="$entry" setsid "$root/archivi-ciclo" "$id" "$1"; }
stop_service() {
    for p in $(ls /proc | grep -E '^[0-9]+$'); do
        for l in exe cwd; do
            t=$(readlink "/proc/$p/$l" 2>/dev/null || true)
            case "$t" in "$folder"/*|"$folder") kill "$p" 2>/dev/null && say "STOP pid $p ($l $t)"; break;; esac
        done
    done
    for i in $(seq 1 30); do
        left=0
        for p in $(ls /proc | grep -E '^[0-9]+$'); do t=$(readlink "/proc/$p/cwd" 2>/dev/null || true); e=$(readlink "/proc/$p/exe" 2>/dev/null || true); case "$t$e" in *"$folder"*) left=1;; esac; done
        [ $left = 0 ] && return 0; sleep 1
    done
    say "the service did not stop"; return 1
}
capture() {  # $1 = old|new
    { echo "## GET http://127.0.0.1:$port$path"; curl -s -i --max-time 10 "http://127.0.0.1:$port$path" | head -c 700; echo; echo "## listening"; ss -ltn 2>/dev/null | grep ":$port" || true; } > "$proof/open-$1-answer.txt"
    cat "$proof/open-$1-answer.txt" | head -12
}
snapshot() {
    (cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json)
    for d in $user_dirs; do (cd "$folder" && find "$d" -type f -print0 2>/dev/null | sort -z | xargs -0r sha256sum); done
    for f in $keep_files; do (cd "$folder" && sha256sum "$f"); done
}
say "GUEST $(uname -sr) $(. /etc/os-release; echo $PRETTY_NAME) probe=$(sha256sum "$root/archivi-ciclo" | cut -c1-16)"
probe install
cp "$root/old.entry.sha256" "$proof/entry-old.sha256"
cat "$home"/data/applications/*.desktop | tee "$proof/desktop-entry.txt"
grep -q '^Exec=' "$home"/data/applications/*.desktop
marker=$root/.after-install; : > "$marker"; sleep 1
probe open-old
capture old
stop_service
{ echo "## inside the app folder, newer than the install"; (cd "$folder" && find . -newer "$marker" -not -type d | sort); } > "$proof/scritture.txt"
for d in $user_dirs; do printf 'Synthetic file of the user, kept by the update and the removal\n' > "$folder/$d/synthetic-user.txt"; done
for f in $keep_files; do printf '\n# synthetic edit by the user, kept by the update and the removal\n' >> "$folder/$f"; done
snapshot > "$proof/user-data-before.txt"; cat "$proof/user-data-before.txt"
probe update
snapshot | cmp - "$proof/user-data-before.txt" && say "DATA SAME after update"
cp "$root/new.entry.sha256" "$proof/entry-new.sha256"
probe open-new
capture new
stop_service
snapshot > "$proof/user-data-before-remove.txt"
probe remove
snapshot_removed() { (cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json); for d in $user_dirs; do (cd "$folder" && find "$d" -type f -print0 | sort -z | xargs -0r sha256sum); done; for f in $keep_files; do (cd "$folder" && sha256sum "$f"); done; }
snapshot_removed | cmp - "$proof/user-data-before-remove.txt" && say "DATA SAME after removal"
(cd "$home" && find . -path ./config -prune -o -path ./cache -prune -o -path ./state -prune -o -path ./runtime -prune -o -print | sort) > "$proof/left-after-remove.txt"
! grep -rlF 'X-ArtCraft-Launcher=true' "$home/data/applications" 2>/dev/null
say "PASS NATIVE SERVICE CYCLE $id; DATA KEPT"
