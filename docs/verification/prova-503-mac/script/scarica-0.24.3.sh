#!/bin/bash
D=$HOME/lavori/prova-503/dl; cd $D || exit 1
echo "ora: $(date -u +%FT%TZ)"
F=photocraft-0.24.3-macos-universal.dmg; W=d6da628a26a35c45874c2591ec8c32beb9c790190618b09cc8a9f73d5d196853
curl -sfL -o $F https://github.com/storytold/photocraft/releases/download/v0.24.3/$F || { echo "FERMO: download"; exit 1; }
G=$(shasum -a 256 $F | awk '{print $1}'); echo "$F digest GitHub=$W scaricato=$G $([ "$G" = "$W" ] && echo UGUALE || echo DIVERSO)"
echo "FINITO $(date -u +%FT%TZ)"
