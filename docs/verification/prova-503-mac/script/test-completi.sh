#!/bin/bash
source ~/.cargo/env
cd ~/lavori/prova-503/repo || exit 1
export CARGO_TARGET_DIR=$HOME/lavori/prova-503/target
echo "inizio $(date -u +%FT%TZ)"
cargo test --locked -p artcraft-launcher-native --no-fail-fast 2>&1 | grep -E "^test result|^failures:|FAILED|failed|panicked|Running" | sed "s#$HOME#<home>#g" | tail -40
echo "rc=${PIPESTATUS[0]} fine $(date -u +%FT%TZ)"
