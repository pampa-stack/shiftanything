#!/bin/bash
# Sola lettura: l'app di Pampa in /Applications (versione, processi, percorso del binario). Non la tocca.
A=$(ls -d /Applications/Sh*ftAnything.app 2>/dev/null | head -1)
echo "app in /Applications: ${A:-assente}  versione: $(defaults read "$A/Contents/Info" CFBundleShortVersionString 2>/dev/null)  ora: $(date -u +%FT%TZ)"
ps -axo pid=,lstart=,command= | grep "/Applications/Sh\*ftAnything.app/Contents/MacOS" | grep -v grep | sed 's/^ *//' | cut -c1-140
