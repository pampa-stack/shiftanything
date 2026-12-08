#!/bin/bash
# Runs INSIDE the guest (Ubuntu 24.04, Xvfb + xfwm4): opens the installed app through the launcher's
# `Launch` command, waits for the app's window to settle, and saves one capture of THAT WINDOW (xwd -id),
# never of the screen.
# Usage: mostra.sh <id> <phase open-old|open-new> <settle seconds> <window name regex>
# Env: PROBE (the cycle tool), OUT (output folder), LOT_MIN_AREA (smallest window that counts as the
# main one, default 90000 px), LOT_STABLE (identical captures in a row, 4 s apart, default 4).
set -uo pipefail
id=$1 phase=$2 settle=${3:-20} pattern=${4:-.}
probe=${PROBE:?} out=${OUT:?}
here=$(cd "$(dirname "$0")" && pwd)
min_area=${LOT_MIN_AREA:-90000} need=${LOT_STABLE:-4}
export DISPLAY=:88 LC_ALL=C.UTF-8 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 GDK_BACKEND=x11
mkdir -p "$out"
Xvfb "$DISPLAY" -screen 0 1920x1080x24 -nolisten tcp -ac > "$out/$phase-xvfb.log" 2>&1 &
xvfb=$!
for ((n=0;n<50;n++)); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep .2; done
xfwm4 --compositor=off > "$out/$phase-wm.log" 2>&1 &
sleep 1
"$probe" "$id" "$phase" || { echo "FAIL probe $phase"; exit 40; }

# The largest visible top-level window whose name matches: prints "<id> <area>", or nothing.
largest() {
    local best=0 pick='' candidate area name
    for candidate in $(xdotool search --onlyvisible --name '.' 2>/dev/null); do
        name=$(xdotool getwindowname "$candidate" 2>/dev/null)
        [[ $name =~ $pattern ]] || continue
        area=$(xwininfo -id "$candidate" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w*h+0}')
        if (( area > best && area > 200*150 && area < 1920*1080*2 )); then best=$area pick=$candidate; fi
    done
    [[ -n $pick ]] && echo "$pick $best"
}

# SHIFT_LOT_KEYS: for an app that starts hidden and shows its window only on a keyboard shortcut (a launcher such as ueli):
# the keys are sent once the app has had time to start, and the result is recorded.
if [[ -n ${SHIFT_LOT_KEYS:-} ]]; then
    ( sleep 15; for k in $SHIFT_LOT_KEYS; do echo "KEY $k" >> "$out/$phase-keys.txt"; xdotool key --clearmodifiers "$k"; sleep 3; done ) &
fi
window='' area=0
for ((n=0;n<$((settle*2+240));n++)); do
    read -r window area < <(largest) && break
    sleep .5
done
if [[ -z $window ]]; then
    echo "FAIL no window $phase"; xwininfo -root -tree > "$out/$phase-tree.txt"; ps aux > "$out/$phase-ps.txt"; exit 41
fi
sleep "$settle"
prev='' same=0 spread=0 sum=''
for ((n=0;n<60;n++)); do
    if read -r candidate area < <(largest); then window=$candidate; else sleep 4; continue; fi
    if xwd -silent -id "$window" > "$out/$phase.xwd" 2>/dev/null && python3 -I "$here/xwd2png.py" "$out/$phase.xwd" "$out/$phase.png" 2>/dev/null; then
        sum=$(sha256sum "$out/$phase.png" | cut -d' ' -f1)
        spread=$(python3 -I - "$out/$phase.png" <<'PY'
import sys
from PIL import Image, ImageStat
print(1 if max(ImageStat.Stat(Image.open(sys.argv[1]).convert("L")).stddev) > 1.5 else 0)
PY
)
        # A capture counts only when the picture is as large as the window the window manager reports now
        # (a window that is still being laid out is captured cropped).
        geometry=$(xwininfo -id "$window" 2>/dev/null | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w"x"h}')
        picture=$(python3 -I -c 'import sys; from PIL import Image; print("x".join(map(str, Image.open(sys.argv[1]).size)))' "$out/$phase.png")
        if [[ $sum == "$prev" && $spread == 1 && $area -ge $min_area && $geometry == "$picture" ]]; then same=$((same+1)); else same=0; fi
        prev=$sum
        (( same >= need )) && break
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
ps -eo pid,args --sort=pid | grep -v -E 'ps -eo|grep' > "$out/$phase-ps.txt"
# Close the app so the next step (update, remove) does not meet a running copy.
pids=$(xprop -id "$window" _NET_WM_PID 2>/dev/null | awk '{print $3}')
xdotool windowclose "$window" 2>/dev/null || true
sleep 3
for p in $pids; do kill "$p" 2>/dev/null || true; done
# Apps that start helpers (an AppImage runner, a bundled Tor) leave them behind when only the window process is killed:
# the launcher then rightly refuses to update a running app. Stop everything that runs from the app's mount or from ~/Applications.
pkill -u "$(id -u)" -f '/tmp/\.mount_' 2>/dev/null || true
pkill -u "$(id -u)" -f "$HOME/Applications/" 2>/dev/null || true
sleep 2
kill "$xvfb" 2>/dev/null || true
# An app whose window never stops changing (a loading dialog) keeps its last capture; the log says so.
if (( same < need )); then echo "NOT_STABLE $phase: the last capture is kept, identical_in_a_row=$same"; fi
exit 0
