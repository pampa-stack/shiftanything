#!/bin/bash
# Sull'AX42: scarica il DEB 0.24.0 ufficiale, si ferma se l'hash è DIVERSO da SHA256SUMS.txt, crea il contenitore usa e getta
# shift-ponte-497 (hostname uguale al nome) e vi installa i pacchetti e il DEB. Solo il proprio contenitore e la propria cartella.
set -u
W=$HOME/lavori/prova-ponte-497-linux; mkdir -p "$W"; cd "$W" || exit 1
echo "ora: $(date -u +%FT%TZ)"
f=ShiftAnything-0.24.0-linux-amd64.deb; R=https://github.com/pampa-stack/shiftanything/releases/download/v0.24.0
curl -sfL -o SHA256SUMS-0.24.0.txt $R/SHA256SUMS.txt && curl -sfL -o $f $R/$f || { echo "FERMO: download fallito"; exit 1; }
exp=$(grep " $f\$" SHA256SUMS-0.24.0.txt | awk '{print $1}'); got=$(sha256sum $f | awk '{print $1}')
if [ -z "$exp" ] || [ "$exp" != "$got" ]; then echo "$f SHA256SUMS=${exp:-assente} scaricato=$got DIVERSO"; echo "FERMO: hash diverso"; exit 1; fi
echo "$f SHA256SUMS=$exp scaricato=$got UGUALE"
docker rm -f shift-ponte-497 >/dev/null 2>&1
docker run -d --name shift-ponte-497 --hostname shift-ponte-497 --memory 4g ubuntu:24.04 sleep 7200 >/dev/null && echo "contenitore creato: $(docker exec shift-ponte-497 hostname)"
docker cp $f shift-ponte-497:/tmp/$f
docker exec shift-ponte-497 bash -c 'export DEBIAN_FRONTEND=noninteractive
apt-get update 2>&1 | tail -2
apt-get install -y -qq xvfb xdotool dbus dbus-x11 polkitd pkexec x11-apps imagemagick ca-certificates curl >/tmp/apt1.log 2>&1; echo "pacchetti base rc=$?"
apt-get install -y -qq /tmp/ShiftAnything-0.24.0-linux-amd64.deb >/tmp/apt2.log 2>&1; echo "deb rc=$?"
dpkg-query -W shiftanything; /usr/bin/shiftanything --version; sha256sum /usr/bin/shiftanything'
echo "PREP-FINITO $(date -u +%FT%TZ)"
