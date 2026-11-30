#!/bin/bash
# Runs INSIDE the container (Ubuntu 24.04, Xvfb + xfwm4, no network): opens the installed app through
# the launcher's `Launch` command (app folder from a .tar.gz), waits for its window to settle, and saves one capture of the
# app's own window (not the screen).
# Usage: mostra.sh <id> <phase open-old|open-new> <settle seconds>
# Env: PROBE (the cycle tool), OUT (proof folder), ARCHIVI_MIN_AREA (smallest window that counts as the
# app's main window, default 100000 px: splash screens are smaller), ARCHIVI_STABLE (identical captures in
# a row, 4 s apart, default 6; 0 = take the first non-blank capture), ARCHIVI_SPREAD (standard deviation of
# the pixels under which a capture counts as blank, default 0.005; a page with only a menu bar is ~0.01).
set -uo pipefail
id=$1 phase=$2 settle=${3:-20}
probe=${PROBE:?} out=${OUT:?}
min_area=${ARCHIVI_MIN_AREA:-100000} need=${ARCHIVI_STABLE:-6} spread_min=${ARCHIVI_SPREAD:-0.005}
export DISPLAY=:88 LIBGL_ALWAYS_SOFTWARE=1 LC_ALL=C.UTF-8
mkdir -p "$out"
Xvfb "$DISPLAY" -screen 0 1280x800x24 -nolisten tcp -ac > "$out/$phase-xvfb.log" 2>&1 &
for ((n=0;n<50;n++)); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep .2; done
xfwm4 --compositor=off > "$out/$phase-wm.log" 2>&1 &
# ARCHIVI_AUDIO=1: a sound server with a silent output, for an app that exits when the machine has no audio output.
if [[ ${ARCHIVI_AUDIO:-} == 1 ]]; then
    # The server keeps its socket and state in the guest's own /tmp (empty at every opening): in the profile's runtime
    # folder the socket path is longer than the 108 characters a unix socket allows, and the first opening's leftovers stay.
    export PULSE_RUNTIME_PATH=/tmp/pulse-run PULSE_STATE_PATH=/tmp/pulse-state
    mkdir -p -m700 "$PULSE_RUNTIME_PATH" "$PULSE_STATE_PATH"
    pulseaudio --start --exit-idle-time=-1 > "$out/$phase-audio.log" 2>&1 || true
    # The server can take longer than a second to answer on a busy machine: wait for it, up to 60 s.
    for ((n=0;n<60;n++)); do pactl info > /dev/null 2>&1 && break; sleep 1; done
    pactl load-module module-null-sink sink_name=silent >> "$out/$phase-audio.log" 2>&1 || true
fi
sleep 1
"$probe" "$id" "$phase" || { echo "FAIL probe $phase"; exit 40; }

# The largest visible top-level window: prints "<id> <area>", or nothing.
largest() {
    local best=0 pick='' candidate area
    for candidate in $(xdotool search --onlyvisible --name '.' 2>/dev/null); do
        area=$(xwininfo -id "$candidate" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h+0}')
        if (( area > best && area > 200*150 && area < 1280*800*2 )); then best=$area pick=$candidate; fi
    done
    [[ -n $pick ]] && echo "$pick $best"
}

window='' area=0
for ((n=0;n<$((settle*2+840));n++)); do
    read -r window area < <(largest) && break
    sleep .5
done
[[ -n $window ]] || { echo "FAIL no window $phase"; xwininfo -root -tree > "$out/$phase-tree.txt"; ps aux > "$out/$phase-ps.txt"; exit 41; }
sleep "$settle"
# A first-start question the app asks (ARCHIVI_AFTER, a script of the strumento folder): keep the window as it
# is, then let the script answer it and look for the main window again.
if [[ -n ${ARCHIVI_AFTER:-} ]]; then
    xwd -silent -id "$window" 2>/dev/null | convert xwd:- "png:$out/$phase-first.png" 2>/dev/null || true
    bash "$ARCHIVI_AFTER" "$phase" "$window" > "$out/$phase-after.log" 2>&1 || true
    sleep 6
    read -r window area < <(largest) || true
fi

# Capture the largest window every 4 s. The capture counts when the window is big enough to be the
# main one, not blank, and identical to the one before; it is kept once it has stayed that way
# `need` times in a row (a splash screen or a loading state does not last that long), for at most 6
# minutes. If that never happens the last capture is kept and the log says so.
prev='' same=0 spread=0 sum=''
for ((n=0;n<90;n++)); do
    if read -r candidate area < <(largest); then window=$candidate; else sleep 4; continue; fi
    if xwd -silent -id "$window" > "$out/$phase.xwd" 2>/dev/null && convert "xwd:$out/$phase.xwd" "png:$out/$phase.png" 2>/dev/null; then
        sum=$(sha256sum "$out/$phase.png" | cut -d' ' -f1)
        spread=$(convert "$out/$phase.png" -format "%[fx:standard_deviation>$spread_min?1:0]" info:)
        if [[ $sum == "$prev" && $spread == 1 && $area -ge $min_area ]]; then same=$((same+1)); else same=0; fi
        prev=$sum
        # ARCHIVI_STABLE=0 is for an app with an animation that never repeats a frame (a spinner): the
        # first capture of a big enough, non-blank window after the settle time is kept.
        if (( need == 0 )); then [[ $spread == 1 && $area -ge $min_area ]] && break; else (( same >= need )) && break; fi
    else
        same=0
    fi
    sleep 4
done
rm -f "$out/$phase.xwd"
echo "CAPTURE $phase attempts=$((n+1)) area=$area non_blank=$spread identical_in_a_row=$same"
{
    echo "title=$(xdotool getwindowname "$window" 2>/dev/null)"
    xprop -id "$window" WM_CLASS WM_NAME _NET_WM_PID 2>/dev/null
    xwininfo -id "$window" | grep -E 'Width|Height'
} > "$out/$phase-window.txt"
echo "GUI $phase window=$window $(head -1 "$out/$phase-window.txt")"
# The app's own small log files: they often name the version that was running.
mkdir -p "$out/$phase-logs"
find "$HOME" -type f -name '*.log' -size -300k -not -path "$HOME/data/shiftanything/*" 2>/dev/null | head -8 | while read -r log; do
    cp -- "$log" "$out/$phase-logs/$(echo "${log#"$HOME"/}" | tr '/' '_')" 2>/dev/null || true
done
ps -eo pid,args --sort=pid | grep -v -E 'ps -eo|grep' > "$out/$phase-ps.txt"
if (( need == 0 )); then [[ $spread == 1 && $area -ge $min_area ]]; else (( same >= need )); fi
