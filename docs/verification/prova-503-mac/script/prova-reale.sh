#!/bin/bash
# prova vera: il DMG ufficiale di PhotoCraft 0.24.4 passa dall'installazione di produzione (nessuna finestra: hdiutil -nobrowse, nessuna app avviata)
source ~/.cargo/env
cd ~/lavori/prova-503/repo || exit 1
export CARGO_TARGET_DIR=$HOME/lavori/prova-503/target
export CRAFT_DMG=$HOME/lavori/prova-503/dl/photocraft-0.24.4-macos-universal.dmg CRAFT_VERSION=0.24.4 CRAFT_OLD_DMG=$HOME/lavori/prova-503/dl/photocraft-0.24.3-macos-universal.dmg CRAFT_OLD_VERSION=0.24.3
echo "ora: $(date -u +%FT%TZ)  modalita: $1"
cargo test --locked -p artcraft-launcher-native --lib -- --ignored --nocapture a_real_craft_disk_image 2>&1 | grep -v "^warning: patch\|^help\|^      " | sed "s#$HOME#<home>#g" | tail -14
echo "fine $(date -u +%FT%TZ)"; hdiutil info | grep -c "artcraft\|prova-503" 
