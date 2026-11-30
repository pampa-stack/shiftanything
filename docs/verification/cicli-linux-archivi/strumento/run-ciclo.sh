#!/bin/bash
# One cycle of an app folder from a .tar.gz: install the previous release, open, update, open, remove.
# Install, update and remove run on the host (they download; the profile is a folder of the worktree);
# the two opens run in the Docker guest with no network, on the SAME folder at the same path.
# Usage: run-ciclo.sh <id> [settle seconds]   (after prepara.sh, and `cargo build -p artcraft-launcher-native --bin archivi-ciclo`)
# Env: ARCHIVI_USER_DIRS  folders inside the app folder where the app keeps the user's data (space separated, default none);
#      ARCHIVI_HASH_PATHS  files or folders the app writes (hashed only: settings, caches); ARCHIVI_SYNTHETIC  files the cycle adds for the user, next to what the archive ships;
#      ARCHIVI_KEEP_FILES  files of the app folder the layout keeps (`keep`): edited by the cycle, hashed before and after the update and the removal;
#      ARCHIVI_LAUNCH_ARGS  arguments of the two opens; ARCHIVI_IMAGE  the guest image (default shift-archivi-min);
#      ARCHIVI_IDENTITY  the file that differs between the versions (as given to prepara.sh);
#      ARCHIVI_AUDIO=1  start a sound server with a silent output in the guest (image `shift-archivi-audio`);
#      ARCHIVI_BROWSER  the browser an app opens its page in (the guest has one only for the web apps);
#      ARCHIVI_PROBE_IN_GUEST=1  run install, update and remove in the guest too (an app that needs programs the host doesn't have);
#      ARCHIVI_AFTER  a script of this folder run in the guest once the window is up (a first-start question to answer): `<script> <phase> <window id>`;
#      ARCHIVI_MIN_AREA, ARCHIVI_STABLE, ARCHIVI_SPREAD  see mostra.sh; ARCHIVI_ENTRY  the start file (default: read from the first install).
set -euo pipefail
umask 077
id=${1:?id} settle=${2:-20}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd -P)
w=$root/target/archivi/ciclo/$id
bin=$root/target/debug/archivi-ciclo
image=${ARCHIVI_IMAGE:-shift-archivi-min}
proof=$w/proof
user_dirs=${ARCHIVI_USER_DIRS:-}
keep_files=${ARCHIVI_KEEP_FILES:-}
hash_paths=${ARCHIVI_HASH_PATHS:-}
synthetic=${ARCHIVI_SYNTHETIC:-}
test -x "$bin" && test -f "$w/old.sha256" && test -f "$w/new.sha256" && test -f "$w/old.entry.sha256"
home=$w/profile
folder=$home/data/shiftanything/apps/$id
rm -rf "$home" "$w/tmp" "$proof/out"
mkdir -p "$proof/out"
mkdir -m700 "$home" "$home/config" "$home/data" "$home/cache" "$home/state" "$home/runtime" "$w/tmp"
: > "$home/.archivi-ciclo-proof"
# What the user has outside the app folder: it must be the same at the end.
printf 'Synthetic data should survive\n' > "$home/synthetic.txt"
mkdir -p "$home/config/shift-synthetic"
printf '{"synthetic":"user setting"}\n' > "$home/config/shift-synthetic/settings.json"
exec > >(tee "$proof/lifecycle.log") 2>&1
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
say "HOST $(uname -sm) disk-avail-bytes=$(df -B1 --output=avail "$w" | tail -1) image=$image"
env_host=(env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" TMPDIR="$w/tmp" ARCHIVI_IDENTITY="${ARCHIVI_IDENTITY:-}")
probe() {
    if [[ ${ARCHIVI_PROBE_IN_GUEST:-} == 1 ]]; then
        # The install checks what the app needs from the system (programs, libraries) where it runs: for an app that
        # needs a Java runtime or curl, that has to be the guest, which has network for the download.
        timeout 2400 docker run --rm --network host --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges --memory 4g \
            -v "$w:$w" -v "$bin:$bin:ro" -e PATH=/usr/bin:/bin -e HOME="$home" -e XDG_CONFIG_HOME="$home/config" -e XDG_DATA_HOME="$home/data" \
            -e XDG_CACHE_HOME="$home/cache" -e XDG_STATE_HOME="$home/state" -e XDG_RUNTIME_DIR="$home/runtime" -e TMPDIR="$w/tmp" \
            -e ARCHIVI_IDENTITY="${ARCHIVI_IDENTITY:-}" "$image" "$bin" "$id" "$1"
    else
        timeout 2400 "${env_host[@]}" "$bin" "$id" "$1"
    fi
}
show() {
    local phase=$1 status=0
    # A fresh /tmp per opening: the previous Xvfb leaves its lock file there.
    rm -rf "$w/tmp-$phase"
    mkdir -m 1777 "$w/tmp-$phase"
    timeout 1800 docker run --rm --network none --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges \
        --shm-size 1g --memory 6g --pids-limit 4096 \
        -v "$w:$w" -v "$bin:$bin:ro" -v "$here/mostra.sh:/mostra.sh:ro" -v "$here:/strumento:ro" -v "$w/tmp-$phase:/tmp" \
        -e BROWSER="${ARCHIVI_BROWSER:-}" -e WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 -e WEBKIT_DISABLE_COMPOSITING_MODE=1 -e WEBKIT_DISABLE_DMABUF_RENDERER=1 -e GDK_BACKEND=x11 \
        -e HOME="$home" -e XDG_CONFIG_HOME="$home/config" -e XDG_DATA_HOME="$home/data" -e XDG_CACHE_HOME="$home/cache" \
        -e XDG_STATE_HOME="$home/state" -e XDG_RUNTIME_DIR="$home/runtime" -e TMPDIR=/tmp \
        -e PROBE="$bin" -e OUT="$proof/out" -e ARCHIVI_AFTER="${ARCHIVI_AFTER:-}" -e ARCHIVI_AUDIO="${ARCHIVI_AUDIO:-}" -e ARCHIVI_LAUNCH_ARGS="${ARCHIVI_LAUNCH_ARGS:-}" \
        -e ARCHIVI_MIN_AREA="${ARCHIVI_MIN_AREA:-100000}" -e ARCHIVI_STABLE="${ARCHIVI_STABLE:-6}" -e ARCHIVI_SPREAD="${ARCHIVI_SPREAD:-0.005}" \
        "$image" dbus-run-session -- bash /mostra.sh "$id" "$phase" "$settle" || status=$?
    say "CONTAINER $phase exit=$status"
    chmod -R u+rwX "$w/tmp-$phase" 2>/dev/null || true
    rm -rf "$w/tmp-$phase"
    return "$status"
}
cleanup() {
    # ARCHIVI_KEEP=1 keeps the profile for a look after a failed run (remove it by hand afterwards).
    if [[ ${ARCHIVI_KEEP:-} == 1 ]]; then say "profile kept in $home"; return; fi
    # Profile and downloads are disposable; only the proof folder stays.
    chmod -R u+rwX "$home" "$w/tmp" 2>/dev/null || true
    rm -rf "$proof/launcher-logs"
    cp -r "$home/data/shiftanything/logs" "$proof/launcher-logs" 2>/dev/null || true
    rm -rf "$home" "$w/tmp" "$w"/tmp-*
    say "profile removed"
}
trap cleanup EXIT
# Hashes of the user's files: the synthetic ones, and every file the app wrote in its data folders.
snapshot() {
    (cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json)
    for d in $user_dirs; do (cd "$folder" && find "$d" -type f -print0 2>/dev/null | sort -z | xargs -0r sha256sum); done
    for f in $keep_files $synthetic; do (cd "$folder" && sha256sum "$f"); done
    for d in $hash_paths; do (cd "$folder" && find "$d" -type f -print0 2>/dev/null | sort -z | xargs -0r sha256sum); done
}
desktop=$home/data/applications
probe install
cp "$w/old.entry.sha256" "$proof/entry-old.sha256"
ls -la "$desktop" | tee "$proof/menu-after-install.txt"
cat "$desktop"/*.desktop | tee "$proof/desktop-entry.txt"
grep -q '^Exec=' "$desktop"/*.desktop
marker=$w/.after-install
: > "$marker"; sleep 1
show open-old
# Where the app wrote, inside its folder and in the profile: what the layout has to keep.
{
    echo "## inside the app folder, newer than the install"
    (cd "$folder" && find . -newer "$marker" -not -type d | sort)
    echo "## in the profile, outside the app folder and the launcher's own data"
    (cd "$home" && find . -newer "$marker" -not -type d -not -path "./data/shiftanything/*" -not -path "./cache/*" -not -path "./config/xfce4/*" -not -path "./.dotnet/*" -not -path "./.config/xfce4/*" -not -path "./.cache/*" | sort)
} > "$proof/scritture.txt"
# A synthetic file in each data folder, as the user would have: the update has to carry it.
for d in $user_dirs; do mkdir -p "$folder/$d"; printf 'Synthetic file of the user, kept by the update and the removal\n' > "$folder/$d/synthetic-user.txt"; done
# A file of the folder that the layout keeps (`keep`): the user edits it, and the update has to carry the edit.
for f in $keep_files; do printf '\n# synthetic edit by the user, kept by the update and the removal\n' >> "$folder/$f"; done
# Files the user added next to what the archive ships (a model, a character, a preset): created with a fixed content.
for f in $synthetic; do mkdir -p "$(dirname "$folder/$f")"; printf 'Synthetic file of the user (%s), kept by the update and the removal\n' "$f" > "$folder/$f"; done
snapshot > "$proof/user-data-before.txt"
probe update
snapshot | cmp - "$proof/user-data-before.txt"
cp "$w/new.entry.sha256" "$proof/entry-new.sha256"
show open-new
snapshot > "$proof/user-data-before-remove.txt"
probe remove
snapshot | cmp - "$proof/user-data-before-remove.txt"
(cd "$home" && find . -path ./config -prune -o -path ./cache -prune -o -path ./state -prune -o -path ./runtime -prune -o -print | sort) > "$proof/left-after-remove.txt"
# The launcher's menu entry is gone; an app may have written entries of its own.
! grep -rlF 'X-ArtCraft-Launcher=true' "$desktop" 2>/dev/null
say "PASS NATIVE APP FOLDER CYCLE $id; DATA KEPT"
