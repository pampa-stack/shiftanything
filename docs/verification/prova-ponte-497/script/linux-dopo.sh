#!/bin/bash
# Dentro il contenitore shift-ponte-497, come root: attende (fino a 180 s) che l'app riavviata riporti 0.26.0 / idle, poi legge lo stato e fotografa la finestra.
set -u
[ "$(id -u)" = 0 ] && [ "$(hostname)" = shift-ponte-497 ] && [ -f /.dockerenv ] && [ "$(tr -d '\0' </proc/1/comm)" = sleep ] || { echo "RIFIUTO: non sono nel contenitore di prova shift-ponte-497"; exit 3; }
S=/home/ubuntu/prof/.local/share/shiftanything/automation/snapshot.json
snap() { python3 -I -c "import json,sys;print(json.load(open(sys.argv[1])).get('launcher_update'))" $S; }
for i in $(seq 1 36); do snap | grep -q "'current': '0.26.0', 'status': 'idle'" && break; sleep 5; done
echo "== DOPO (stato finale) $(date -u +%FT%TZ) (attesa $((i*5)) s)"
echo "dpkg: $(dpkg-query -W -f='${Version}' shiftanything)  CLI: $(/usr/bin/shiftanything --version)  binario: $(sha256sum /usr/bin/shiftanything | cut -d' ' -f1)"
echo "pid: $(pgrep -x shiftanything)"; echo "snapshot launcher_update: $(snap)"
W=""; for id in $(DISPLAY=:99 xdotool search --onlyvisible --name . 2>/dev/null); do w=$(DISPLAY=:99 xdotool getwindowgeometry --shell $id 2>/dev/null | sed -n 's/^WIDTH=//p'); [ "${w:-0}" -ge 1000 ] && W=$id && break; done
[ -n "$W" ] || { echo "FERMO: finestra dell'app non trovata"; exit 1; }
DISPLAY=:99 xdotool windowmove $W 0 0 windowsize $W 1440 900; sleep 3
DISPLAY=:99 import -window $W /tmp/dopo.png; echo "finestra $W ripresa in /tmp/dopo.png"
