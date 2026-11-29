#!/bin/bash
# One cycle of an AppImage app: install the previous release, open, update, open, remove.
# Install, update and remove run on the host (they download; the profile is a folder of the worktree);
# the two opens run in the Docker guest with no network, on the SAME folder at the same path.
# Usage: run-ciclo.sh <id> [settle seconds]   (after prepara.sh and `cargo build -p artcraft-launcher-native --bin lotto-appimage`)
set -euo pipefail
umask 077
id=${1:?id} settle=${2:-20}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd -P)
w=$root/target/lotto/$id
bin=$root/target/debug/lotto-appimage
image=shift-lotto-29nov-qa
proof=$w/proof
test -x "$bin" && test -f "$w/old.sha256" && test -f "$w/new.sha256"
home=$w/profile
rm -rf "$home" "$w/tmp" "$proof/out"
mkdir -p "$proof/out"
mkdir -m700 "$home" "$home/config" "$home/data" "$home/cache" "$home/state" "$home/runtime" "$home/Applications" "$w/tmp"
: > "$home/.lotto-appimage-proof"
printf 'Synthetic data should survive\n' > "$home/synthetic.txt"
mkdir -p "$home/config/shift-synthetic"
printf '{"synthetic":"user setting"}\n' > "$home/config/shift-synthetic/settings.json"
exec > >(tee "$proof/lifecycle.log") 2>&1
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
say "HOST $(uname -sm) disk-avail-bytes=$(df -B1 --output=avail "$w" | tail -1)"
env_host=(env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/runtime" TMPDIR="$w/tmp")
probe() { timeout 2400 "${env_host[@]}" "$bin" "$id" "$1"; }
show() {
    local phase=$1 status=0
    # A fresh /tmp per opening: the previous Xvfb leaves its lock file there.
    rm -rf "$w/tmp-$phase"
    mkdir -m 1777 "$w/tmp-$phase"
    timeout 1800 docker run --rm --network none --user "$(id -u):$(id -g)" --cap-drop ALL --security-opt no-new-privileges \
        --shm-size 1g --memory 6g --pids-limit 4096 \
        -v "$w:$w" -v "$bin:$bin:ro" -v "$here/mostra.sh:/mostra.sh:ro" -v "$w/tmp-$phase:/tmp" \
        -e WEBKIT_DISABLE_COMPOSITING_MODE=1 -e WEBKIT_DISABLE_DMABUF_RENDERER=1 -e GDK_BACKEND=x11 \
        -e HOME="$home" -e XDG_CONFIG_HOME="$home/config" -e XDG_DATA_HOME="$home/data" -e XDG_CACHE_HOME="$home/cache" \
        -e XDG_STATE_HOME="$home/state" -e XDG_RUNTIME_DIR="$home/runtime" -e TMPDIR=/tmp \
        -e PROBE="$bin" -e OUT="$proof/out" -e LOTTO_MIN_AREA="${LOTTO_MIN_AREA:-100000}" -e LOTTO_STABLE="${LOTTO_STABLE:-6}" -e LOTTO_SPREAD="${LOTTO_SPREAD:-0.005}" \
        "$image" dbus-run-session -- bash /mostra.sh "$id" "$phase" "$settle" || status=$?
    say "CONTAINER $phase exit=$status"
    chmod -R u+rwX "$w/tmp-$phase" 2>/dev/null || true
    rm -rf "$w/tmp-$phase"
    return "$status"
}
cleanup() {
    # Profile and downloads are disposable; only the proof folder stays.
    chmod -R u+rwX "$home" "$w/tmp" 2>/dev/null || true
    # What the launcher logged about each opening, kept for the proof before the profile goes.
    rm -rf "$proof/launcher-logs"
    cp -r "$home/data/shiftanything/logs" "$proof/launcher-logs" 2>/dev/null || true
    rm -rf "$home" "$w/tmp" "$w/dl"
    rm -rf "$w"/tmp-*
    say "profile removed"
}
trap cleanup EXIT
desktop=$home/data/applications
probe install
ls -la "$home/Applications" "$desktop"
cat "$desktop"/*.desktop | tee "$proof/desktop-entry.txt"
show open-old
ls "$home/config" | sort > "$proof/config-after-open-old.txt"
(cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json) > "$proof/user-data-before.txt"
probe update
(cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json) | cmp - "$proof/user-data-before.txt"
show open-new
probe remove
(cd "$home" && sha256sum synthetic.txt config/shift-synthetic/settings.json) | cmp - "$proof/user-data-before.txt"
ls "$home/config" | sort > "$proof/config-after-remove.txt"
comm -23 "$proof/config-after-open-old.txt" "$proof/config-after-remove.txt" | tee "$proof/config-lost.txt"
test ! -s "$proof/config-lost.txt"
(cd "$home" && find . -path ./config -prune -o -path ./cache -prune -o -path ./state -prune -o -path ./runtime -prune -o -print | sort) > "$proof/left-after-remove.txt"
ls "$home/Applications" | wc -l | grep -qx 0
# The launcher's own menu entry is gone; an app may have written entries of its own (a URL handler).
! grep -rlF 'X-ArtCraft-Launcher=true' "$desktop" 2>/dev/null
say "PASS NATIVE APPIMAGE CYCLE $id; DATA KEPT"
