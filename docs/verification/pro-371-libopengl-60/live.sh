#!/usr/bin/env bash
# #60 live proof in the Ubuntu 24.04 guest: the Sh*ftAnything Tauri window in a throwaway
# profile, under Xvfb :61 with xfwm4. Usage: live.sh start <case> | shot <name> | click X Y | key K | stop
set -euo pipefail
live=$HOME/shift60/live
[[ $(hostname) == shift-launcher-qa && -f $HOME/shift60/.shift-owned ]]
export DISPLAY=:61
case ${1:?} in
start)
    c=${2:?case}
    export HOME=$live/home-$c
    [[ ${KEEP:-0} == 1 ]] || rm -rf "$HOME"
    mkdir -p "$HOME/Applications"
    export XDG_DATA_HOME=$HOME/data XDG_CONFIG_HOME=$HOME/config XDG_CACHE_HOME=$HOME/cache XDG_STATE_HOME=$HOME/state XDG_RUNTIME_DIR=$HOME/runtime
    mkdir -m700 -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR"
    for f in "${@:3}"; do cp "$live/../pkgs/$f" "$HOME/Applications/"; chmod +x "$HOME/Applications/$f"; done
    export LC_ALL=${SHIFT_LOCALE:-C.UTF-8} LANG=${SHIFT_LOCALE:-C.UTF-8} LIBGL_ALWAYS_SOFTWARE=1 WebKitDisableDMABufRenderer=1 GDK_BACKEND=x11
    pkill -f "^Xvfb :61" || true; sleep .5
    setsid Xvfb :61 -screen 0 1440x900x24 -nolisten tcp > "$live/xvfb.log" 2>&1 < /dev/null &
    for i in {1..40}; do xwininfo -root >/dev/null 2>&1 && break; sleep .25; done
    # The session bus outlives the launcher, as on a desktop.
    DBUS_SESSION_BUS_ADDRESS=$(dbus-daemon --session --fork --print-address=1 | head -1)
    export DBUS_SESSION_BUS_ADDRESS
    printf '%s\n' "$DBUS_SESSION_BUS_ADDRESS" > "$live/bus-$c"
    setsid xfwm4 --compositor=off > "$live/xfwm.log" 2>&1 < /dev/null &
    setsid "$HOME/../../target/debug/shiftanything-tauri-proof" >> "$live/shift-$c.log" 2>&1 < /dev/null &
    echo "started $c"
    ;;
shot) xwd -silent -root -out "$live/${2}.xwd"; python3 -I "$live/xwd2png.py" "$live/${2}.xwd" "$live/${2}.png"; rm "$live/${2}.xwd"; echo "$live/${2}.png" ;;
click) xdotool mousemove "$2" "$3" click 1 ;;
key) xdotool key "$2" ;;
stop)
    pkill -f "^/home/qa/shift60/live/home-[a-z0-9-]*/../../target/debug/shiftanything-tauri-proof" || true
    sleep 1
    for d in "$live"/home-*/runtime/doc; do [[ -d $d ]] && { fusermount3 -u "$d" 2>/dev/null || true; }; done
    for p in $(pgrep -u qa -f "xdg-document-portal|xdg-desktop-portal|xdg-permission-store|dbus-daemon|xfconfd|at-spi|xfwm4" || true); do
        if tr "\0" "\n" < /proc/$p/environ 2>/dev/null | grep -q "^XDG_RUNTIME_DIR=$live/"; then kill "$p" || true; fi
    done
    pkill -f "^Xvfb :61" || true ;;
esac
