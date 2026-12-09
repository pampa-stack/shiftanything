#!/bin/bash
source ~/.cargo/env
cd ~/lavori/prova-503/repo || exit 1
export CARGO_TARGET_DIR=$HOME/lavori/prova-503/target
echo "inizio $(date -u +%FT%TZ)"
cargo test --locked -p artcraft-launcher-native --lib -- mac_copy mac_install finder_cleanup 2>&1 | tail -40
echo "rc=${PIPESTATUS[0]} fine $(date -u +%FT%TZ)"
