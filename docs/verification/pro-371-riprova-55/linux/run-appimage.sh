#!/usr/bin/env bash
# One #55 AppImage cycle in the Ubuntu 24.04 x64 guest: install the previous release, open,
# update, open, remove. Usage: run-appimage.sh <app-id> <display>, from ~/shift55, which holds
# shift55-appimage, <id>-old.json, <id>-new.json, xwd2png.py and .shift-owned.
set -euo pipefail
umask 077
[[ $(hostname) == shift-launcher-qa && $(id -un) == qa && $(dpkg --print-architecture) == amd64 ]]
root="$(cd "$(dirname "$0")" && pwd -P)"
id=${1:?app}
display=${2:?display}
[[ $root == "$HOME/shift55" && -f $root/.shift-owned && $display =~ ^[0-9]{2,3}$ ]]
out="$root/out/$id"
mkdir -p "$out"
export PATH=/usr/bin:/bin
if [[ $id == neovide ]]; then
    # Neovide needs Neovim on PATH: the official archive, checked by digest.
    [[ $(sha256sum "$root/nvim-linux-x86_64.tar.gz" | cut -d' ' -f1) == 474430d53e6264f6d6dd18db42d6dc9df3a1b56ca9e88a325bbf860e1a811d87 ]]
    rm -rf "$root/nvim-linux-x86_64"
    tar -xzf "$root/nvim-linux-x86_64.tar.gz" -C "$root"
    export PATH="$root/nvim-linux-x86_64/bin:$PATH"
    nvim --version | head -1
fi
export HOME="$root/profile-$id"
rm -rf "$HOME"
mkdir -p "$HOME"
export XDG_DATA_HOME="$HOME/data" XDG_CONFIG_HOME="$HOME/config" XDG_CACHE_HOME="$HOME/cache" XDG_STATE_HOME="$HOME/state"
export XDG_RUNTIME_DIR="$HOME/runtime" TMPDIR="$HOME/tmp" DISPLAY=:$display XAUTHORITY="$HOME/runtime/xauth" LIBGL_ALWAYS_SOFTWARE=1
mkdir -m700 "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR" "$TMPDIR" "$HOME/Applications"
: > "$HOME/.shift55-appimage-proof"
printf 'Synthetic data should survive\n' > "$HOME/synthetic.txt"
say() { printf '%s\t%s\n' "$(date -Is)" "$*"; }
say "DISK AVAILABLE $(df -B1 --output=avail "$HOME" | tail -1)"
probe() { timeout 900 "$root/shift55-appimage" "$id" "$1"; }
xpid='' wpid=''
stop_display() {
    # Everything started from the profile: the AppImage, its mount under TMPDIR and helpers that
    # outlive the window (the launcher refuses to replace or remove a running AppImage).
    local pattern="$HOME/"
    pkill -u qa -f "$pattern" 2>/dev/null || true
    for ((n=0;n<30;n++)); do pgrep -u qa -f "$pattern" >/dev/null || break; sleep .5; done
    pkill -KILL -u qa -f "$pattern" 2>/dev/null || true
    [[ -z $wpid ]] || kill "$wpid" 2>/dev/null || true
    [[ -z $xpid ]] || kill "$xpid" 2>/dev/null || true
    xpid='' wpid=''
    sleep 2
}
cleanup() {
    stop_display
    [[ $HOME == "$root/profile-$id" && -f $HOME/.shift55-appimage-proof ]] && rm -rf "$HOME"
}
trap cleanup EXIT
open_gui() {
    local phase=$1 window='' candidate best=0 area
    : > "$XAUTHORITY"
    xauth -f "$XAUTHORITY" add "$DISPLAY" . "$(mcookie)"
    Xvfb "$DISPLAY" -auth "$XAUTHORITY" -screen 0 1440x960x24 -nolisten tcp > "$out/$phase-xvfb.log" 2>&1 & xpid=$!
    for ((n=0;n<50;n++)); do xdpyinfo >/dev/null 2>&1 && break; sleep .2; done
    xfwm4 --compositor=off --display="$DISPLAY" > "$out/$phase-wm.log" 2>&1 & wpid=$!
    sleep 1
    probe "$phase"
    # The largest visible top-level window opened after the launch.
    for ((n=0;n<120;n++)); do
        best=0 window=''
        for candidate in $(xdotool search --onlyvisible --name '.' 2>/dev/null); do
            area=$(xwininfo -id "$candidate" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h+0}')
            if (( area > best && area > 200*150 )); then best=$area window=$candidate; fi
        done
        [[ -n $window ]] && break
        sleep .5
    done
    [[ -n $window ]] || { say "FAIL no window $phase"; return 1; }
    sleep 20
    xdotool getwindowname "$window" > "$out/$phase-window.txt" 2>/dev/null || true
    xwininfo -id "$window" | grep -E 'Width|Height' >> "$out/$phase-window.txt"
    xwd -silent -root -out "$out/$phase.xwd"
    python3 -I "$root/xwd2png.py" "$out/$phase.xwd" "$out/$phase.png"
    rm -f "$out/$phase.xwd"
    say "GUI $phase window=$window $(head -1 "$out/$phase-window.txt")"
    stop_display
}
probe install
open_gui open-old
probe update
open_gui open-new
probe remove
grep -qx 'Synthetic data should survive' "$HOME/synthetic.txt"
say "PASS NATIVE APPIMAGE CYCLE $id; DATA PRESERVED"
