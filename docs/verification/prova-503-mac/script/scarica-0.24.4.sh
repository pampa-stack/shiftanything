#!/bin/bash
D=$HOME/lavori/prova-503/dl; mkdir -p $D; cd $D || exit 1
echo "ora: $(date -u +%FT%TZ)"
F=photocraft-0.24.4-macos-universal.dmg; W=32b91f22983d69f8e74eaa7c5545bb5ebd5568cbb9ac24fb114b7876b54c93e6
curl -sfL -o $F https://github.com/storytold/photocraft/releases/download/v0.24.4/$F || { echo "FERMO: download"; exit 1; }
G=$(shasum -a 256 $F | awk '{print $1}'); echo "$F digest GitHub=$W scaricato=$G $([ "$G" = "$W" ] && echo UGUALE || echo DIVERSO)"
echo "FINITO $(date -u +%FT%TZ)"
