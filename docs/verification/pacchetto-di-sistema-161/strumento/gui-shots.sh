#!/bin/bash
# Inside the guest: the launcher's own window under Xvfb (no window manager, software Vulkan), on a system with Ubuntu's
# input-remapper 2.0.1-1: the card, the menu with the Uninstall item off, and (lists removed) the unknown-origin card.
set -u
cd ~
export XDG_RUNTIME_DIR=/run/user/$(id -u) DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sudo apt-get remove -y input-remapper >/dev/null 2>&1; sudo apt-get install -y input-remapper >/dev/null 2>&1
python3 - <<PY
import json,os
p=os.path.expanduser("~/.local/share/shiftanything/installed.json")
d=json.load(open(p)); d.pop("system_packages",None); json.dump(d,open(p,"w"))
PY
dpkg-query -W -f='${Package} ${Version} ${db:Status-Status}\n' input-remapper
shot() { xwd -root -out /tmp/$1.xwd; python3 xwd_a_png.py /tmp/$1.xwd /tmp/$1.png --ritaglio 0 0 1213 823; }
start() {
  pkill -x artcraft-launcher; pkill Xvfb; sleep 1
  (Xvfb :99 -screen 0 1280x860x24 >/tmp/xvfb.log 2>&1 &); sleep 2
  (nohup dbus-run-session -- ./artcraft-launcher > /tmp/gui.log 2>&1 &); sleep 30
  W=$(xdotool search --name "ftAnything" | head -1); xdotool windowfocus $W; sleep 1
  xdotool mousemove 261 89; sleep 1; xdotool click 1; sleep 6
}
start; shot card-from-sources
xdotool mousemove 383 484; sleep 1; xdotool click 1; sleep 3
xdotool mousemove 440 470; sleep 1; xdotool mousemove 449 472; sleep 3; shot menu-uninstall-off
xdotool key Escape; sleep 1
sudo mkdir -p /var/lib/apt/lists.keep && sudo sh -c 'mv /var/lib/apt/lists/* /var/lib/apt/lists.keep/ 2>/dev/null; true'
start; shot card-origin-unknown
pkill -x artcraft-launcher; pkill Xvfb
sudo sh -c 'mv /var/lib/apt/lists.keep/* /var/lib/apt/lists/'; sudo rmdir /var/lib/apt/lists.keep
