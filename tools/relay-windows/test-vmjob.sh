#!/bin/bash
set -euo pipefail
script=$(cd "$(dirname "$0")" && pwd)/vmjob.sh
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export SHIFT_RELAY=$tmp/relay
mkdir -p "$SHIFT_RELAY/jobs" "$SHIFT_RELAY/out"
printf 'job\n' > "$tmp/job"
for id in '../escape' 'a..b' '/absolute' '-option' ''; do
  if "$script" "$id" "$tmp/job" 1 > "$tmp/result" 2>&1; then
    echo "accepted invalid id: $id" >&2; exit 1
  fi
done
printf 'old\n' > "$SHIFT_RELAY/out/used"
if "$script" used "$tmp/job" 1 > "$tmp/result" 2>&1 || [[ -e $SHIFT_RELAY/jobs/used.ps1 ]]; then
  echo 'reused id was accepted' >&2; exit 1
fi
(
  while [[ ! -f $SHIFT_RELAY/jobs/new.ps1 ]]; do sleep 0.1; done
  printf 'partial' > "$SHIFT_RELAY/out/.new.part"
  sleep 2
  printf ' complete\n' >> "$SHIFT_RELAY/out/.new.part"
  mv -- "$SHIFT_RELAY/out/.new.part" "$SHIFT_RELAY/out/new"
) &
producer=$!
"$script" new "$tmp/job" 5 > "$tmp/result"
wait "$producer"
[[ $(cat "$tmp/result") == 'partial complete' ]] || { echo 'incomplete output' >&2; exit 1; }
(
  while [[ ! -f $SHIFT_RELAY/jobs/readerror.ps1 ]]; do sleep 0.1; done
  printf 'output\n' > "$SHIFT_RELAY/out/.readerror.part"
  chmod 000 "$SHIFT_RELAY/out/.readerror.part"
  mv -- "$SHIFT_RELAY/out/.readerror.part" "$SHIFT_RELAY/out/readerror"
) &
producer=$!
if "$script" readerror "$tmp/job" 5 > "$tmp/result" 2>/dev/null; then
  echo 'output read failure reported as success' >&2; exit 1
fi
wait "$producer"
echo 'relay client tests passed'
