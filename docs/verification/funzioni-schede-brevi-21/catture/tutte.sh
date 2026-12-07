#!/bin/bash
cd "$(dirname "$0")"
for lang in it en; do
  node cattura.mjs 8811 9333 $lang before png "Cursor" "ChatGPT" "LM Studio" "AutoCAD"
  node cattura.mjs 8812 9333 $lang after png "Cursor" "ChatGPT" "LM Studio" "AutoCAD"
done
echo FINITO
