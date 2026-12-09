#!/bin/bash
# Dentro il contenitore shift-ponte-497, come root: stato prima (snapshot + schermata), un solo clic su Installa (xdotool), stato dopo.
set -u
[ "$(id -u)" = 0 ] && [ "$(hostname)" = shift-ponte-497 ] && [ -f /.dockerenv ] && [ "$(tr -d '\0' </proc/1/comm)" = sleep ] || { echo "RIFIUTO: non sono nel contenitore di prova shift-ponte-497"; exit 3; }
S=/home/ubuntu/prof/.local/share/shiftanything/automation/snapshot.json
snap() { python3 -I -c "import json,sys;print(json.load(open(sys.argv[1])).get('launcher_update'))" $S; }
# porta la finestra dell'app (la più larga) a 0,0 e 1440x900, così il banner è tutto in vista e il clic cade sul pulsante
W=""; for id in $(DISPLAY=:99 xdotool search --onlyvisible --name . 2>/dev/null); do g=$(DISPLAY=:99 xdotool getwindowgeometry --shell $id 2>/dev/null); w=$(echo "$g" | sed -n 's/^WIDTH=//p'); [ "${w:-0}" -ge 1000 ] && W=$id && break; done
[ -n "$W" ] || { echo "FERMO: finestra dell'app non trovata"; exit 1; }
DISPLAY=:99 xdotool windowmove $W 0 0 windowsize $W 1440 900; sleep 3
echo "finestra $W: $(DISPLAY=:99 xdotool getwindowgeometry $W | tr '\n' ' ')"
echo "== PRIMA $(date -u +%FT%TZ)"; echo "dpkg: $(dpkg-query -W -f='${Version}' shiftanything)  binario: $(sha256sum /usr/bin/shiftanything | cut -d' ' -f1)"
echo "pid: $(pgrep -x shiftanything)"; echo "snapshot launcher_update: $(snap)"
DISPLAY=:99 import -window $W /tmp/prima.png
echo "== AZIONE $(date -u +%FT%TZ)"
DISPLAY=:99 xdotool mousemove 1390 70 click 1; echo "click Installa (1390,70) inviato"
for i in $(seq 1 20); do sleep 3; v=$(dpkg-query -W -f='${Version}' shiftanything); [ "$v" != 0.24.0 ] && break; done
echo "== DOPO $(date -u +%FT%TZ) (dopo $((i*3)) s)  dpkg: $v  pid: $(pgrep -x shiftanything)"
sleep 40
echo "== DOPO 40 s $(date -u +%FT%TZ)"
/usr/bin/shiftanything --version; echo "binario: $(sha256sum /usr/bin/shiftanything | cut -d' ' -f1)"
echo "snapshot launcher_update: $(snap)"
DISPLAY=:99 import -window $W /tmp/dopo.png
