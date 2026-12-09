#!/bin/bash
set -u
W=$HOME/lavori/prova-ponte-497-linux; mkdir -p $W; cd $W
echo "ora: $(date -u +%FT%TZ)"
curl -sfL -o SHA256SUMS-0.24.0.txt https://github.com/pampa-stack/shiftanything/releases/download/v0.24.0/SHA256SUMS.txt
f=ShiftAnything-0.24.0-linux-amd64.deb
curl -sfL -o $f https://github.com/pampa-stack/shiftanything/releases/download/v0.24.0/$f
echo "deb atteso=$(grep " $f\$" SHA256SUMS-0.24.0.txt|awk '{print $1}') ottenuto=$(sha256sum $f|awk '{print $1}')"
docker rm -f shift-ponte-497 >/dev/null 2>&1
docker run -d --name shift-ponte-497 --memory 4g ubuntu:24.04 sleep 7200 >/dev/null && echo "contenitore creato"
docker cp $f shift-ponte-497:/tmp/$f
docker exec shift-ponte-497 bash -c 'export DEBIAN_FRONTEND=noninteractive; apt-get update -qq >/dev/null 2>&1; apt-get install -y -qq xvfb xdotool dbus dbus-x11 policykit-1 polkitd pkexec x11-apps imagemagick ca-certificates curl >/dev/null 2>&1; echo apt-rc=$?; apt-get install -y -qq /tmp/ShiftAnything-0.24.0-linux-amd64.deb >/tmp/apt-deb.log 2>&1; echo deb-rc=$?; tail -3 /tmp/apt-deb.log; dpkg-query -W shiftanything; /usr/bin/shiftanything --version; sha256sum /usr/bin/shiftanything'
