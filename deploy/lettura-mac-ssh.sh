#!/bin/bash
# Comando forzato per la chiave del bot Linux nell'account dedicato sul Mac.
set -euo pipefail
if [[ "$(id -u)" == 0 || "${SSH_ORIGINAL_COMMAND:-}" != shiftanything-mac-read ]]; then
  exit 64
fi
cd -- "$(dirname -- "$0")/.."
export PATH="/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
exec python3 -B tools/lettura_statica_mac.py --stdio
