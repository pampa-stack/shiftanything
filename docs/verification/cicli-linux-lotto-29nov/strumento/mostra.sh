#!/bin/bash
# Runs INSIDE the container (Ubuntu 24.04, Xvfb + xfwm4, no network): opens the installed app through
# the launcher's `Launch` command, waits, and saves one capture of the app's own window.
# Usage: mostra.sh <id> <phase open-old|open-new> <settle seconds>
set -uo pipefail
id=$1 phase=$2 settle=${3:-20}
probe=${PROBE:?} out=${OUT:?}
export DISPLAY=:88 APPIMAGE_EXTRACT_AND_RUN=1 LIBGL_ALWAYS_SOFTWARE=1 LC_ALL=C.UTF-8
mkdir -p "$out"
Xvfb "$DISPLAY" -screen 0 1280x800x24 -nolisten tcp -ac > "$out/$phase-xvfb.log" 2>&1 &
for ((n=0;n<50;n++)); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep .2; done
xfwm4 --compositor=off > "$out/$phase-wm.log" 2>&1 &
sleep 1
"$probe" "$id" "$phase" || { echo "FAIL probe $phase"; exit 40; }
window=''
for ((n=0;n<$((settle*2+240));n++)); do
    best=0
    for candidate in $(xdotool search --onlyvisible --name '.' 2>/dev/null); do
        area=$(xwininfo -id "$candidate" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h+0}')
        if (( area > best && area > 200*150 && area < 1280*800*2 )); then best=$area; window=$candidate; fi
    done
    [[ -n $window ]] && break
    sleep .5
done
[[ -n $window ]] || { echo "FAIL no window $phase"; xwininfo -root -tree > "$out/$phase-tree.txt"; ps aux > "$out/$phase-ps.txt"; exit 41; }
sleep "$settle"
# The window may have been replaced while the app settled (splash, then main window): take the largest again.
best=0
for candidate in $(xdotool search --onlyvisible --name '.' 2>/dev/null); do
    area=$(xwininfo -id "$candidate" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h+0}')
    if (( area > best && area > 200*150 && area < 1280*800*2 )); then best=$area; window=$candidate; fi
done
{
    echo "title=$(xdotool getwindowname "$window" 2>/dev/null)"
    xprop -id "$window" WM_CLASS WM_NAME _NET_WM_PID 2>/dev/null
    xwininfo -id "$window" | grep -E 'Width|Height'
} > "$out/$phase-window.txt"
xwd -silent -id "$window" | convert xwd:- "png:$out/$phase.png"
echo "GUI $phase window=$window $(head -1 "$out/$phase-window.txt")"
# The app's own small log files: they often name the version that was running.
mkdir -p "$out/$phase-logs"
find "$HOME" -type f -name '*.log' -size -300k -not -path "$HOME/data/shiftanything/*" 2>/dev/null | head -8 | while read -r log; do
    cp -- "$log" "$out/$phase-logs/$(echo "${log#"$HOME"/}" | tr '/' '_')" 2>/dev/null || true
done
ps -eo pid,args --sort=pid | grep -v -E 'ps -eo|grep' > "$out/$phase-ps.txt"
