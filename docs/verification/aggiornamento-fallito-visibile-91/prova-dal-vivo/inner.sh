#!/usr/bin/env bash
set -uo pipefail
cd /fixture
export DISPLAY=:99 GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2
export HOME=/fixture/home
export XDG_CONFIG_HOME=$HOME/config XDG_DATA_HOME=$HOME/data XDG_CACHE_HOME=$HOME/cache XDG_STATE_HOME=$HOME/state
export XDG_RUNTIME_DIR=/fixture/xdg-runtime
export APPIMAGE_EXTRACT_AND_RUN=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 GIO_USE_VFS=local
mkdir -p "$HOME"/{config,data,cache,state} "$XDG_RUNTIME_DIR" screenshots
chmod 700 "$XDG_RUNTIME_DIR"
Xvfb "$DISPLAY" -screen 0 1440x900x24 -nolisten tcp -ac >xvfb.log 2>&1 &
xpid=$!
trap 'kill $gui_pid $xpid 2>/dev/null || true' EXIT
for i in $(seq 40); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep .25; done
/opt/app >desktop.log 2>&1 &
gui_pid=$!
capture() { CAPTURE="$1" python3 -c "
import os
from PIL import ImageGrab
ImageGrab.grab(xdisplay=os.environ['DISPLAY']).save('screenshots/'+os.environ['CAPTURE']+'.png')"; }
for t in 20 40 60; do
  sleep 20
  # A narrow window (WIDTH set): the footer must still show the update check.
  if [[ -n "${WIDTH:-}" ]]; then xdotool search --onlyvisible --name 'Sh' windowsize "$WIDTH" 900 >/dev/null 2>&1 || true; sleep 2; fi
  capture "t$t" || true
  cp "$XDG_DATA_HOME"/*/automation/snapshot.json "snapshot-t$t.json" 2>/dev/null || find "$HOME" -name snapshot.json -exec cp {} "snapshot-t$t.json" \; 2>/dev/null
done
