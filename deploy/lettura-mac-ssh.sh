#!/bin/bash
# Comando forzato per la chiave del giro su VPS1.
set -euo pipefail
if [[ "$(id -u)" == 0 ]]; then
  exit 64
fi
case "$(TZ=Europe/Rome /bin/date +%H)" in
  0[0-6]) ;;
  *) echo 'Letture Mac disponibili dalle 00:00 alle 07:00 (Europe/Rome)' >&2; exit 75 ;;
esac
case "${SSH_ORIGINAL_COMMAND:-}" in
  'shiftanything-mac-read --version') printf '%s\n' 'shiftanything-mac-read 1'; exit 0 ;;
  shiftanything-mac-read) ;;
  *) exit 64 ;;
esac
cd -- "$(dirname -- "$0")/.."
export PATH="/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
exec python3 -B tools/lettura_statica_mac.py --stdio
