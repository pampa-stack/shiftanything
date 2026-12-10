#!/usr/bin/env bash
# Tracing would print the key: off before anything touches it, even when bash -x or SHELLOPTS turned it on.
set +x
# Sign updater assets with the Tauri signer, taking the key only from the environment.
#
# Usage: SHIFT_TAURI_CLI=/path/to/tauri TAURI_SIGNING_PRIVATE_KEY=... [TAURI_SIGNING_PRIVATE_KEY_PASSWORD=...] \
#        sign-updater-assets.sh VERSION ASSET...
# Start it under `op run`, so 1Password puts the values in the environment and masks them in the output.
# The key and password leave this script's environment at once and reach only the signer, as environment
# variables of that one command. Nothing the signer prints is shown, on success or on failure: a message
# could carry the key. A key file (TAURI_SIGNING_PRIVATE_KEY_PATH) is refused. The signer is the Tauri CLI that
# SHIFT_TAURI_CLI names by absolute path, never one found on PATH, so the key reaches that program alone.
set -euo pipefail
umask 077
export LC_ALL=C

key="${TAURI_SIGNING_PRIVATE_KEY-}"
password="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD-}"
path_set="${TAURI_SIGNING_PRIVATE_KEY_PATH+set}"
unset TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD TAURI_SIGNING_PRIVATE_KEY_PATH

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }
[[ -z "$path_set" ]] || fail 'Pass the key in TAURI_SIGNING_PRIVATE_KEY (op run), not as a file.'
[[ -n "$key" ]] || fail 'Set TAURI_SIGNING_PRIVATE_KEY with op run.'
# A value read with a final newline is still the key: Tauri does not open an encrypted key that ends with one.
key="${key%$'\n'}"
password="${password%$'\n'}"
[[ $# -ge 2 ]] || fail 'Usage: sign-updater-assets.sh VERSION ASSET...'
version=$1
shift
[[ "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || fail 'Expected a three-part stable version.'
cli="${SHIFT_TAURI_CLI-}"
[[ "$cli" = /* && -f "$cli" && -x "$cli" ]] || fail 'Set SHIFT_TAURI_CLI to the absolute path of the Tauri CLI.'
# Asked without the key in its environment: the key is already out of this script's environment.
[[ "$("$cli" --version 2>/dev/null)" =~ ^tauri-cli\ 2\.[0-9]+\.[0-9]+ ]] || fail 'SHIFT_TAURI_CLI is not Tauri CLI 2.'

for asset in "$@"; do
  [[ -f "$asset" && ! -L "$asset" ]] || fail "Missing asset ${asset##*/}."
  rm -f -- "$asset.sig"
  signed=0
  if [[ -n "$password" ]]; then
    TAURI_SIGNING_PRIVATE_KEY="$key" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$password" \
      "$cli" signer sign --app-version "$version" "$asset" </dev/null >/dev/null 2>&1 || signed=1
  else
    TAURI_SIGNING_PRIVATE_KEY="$key" \
      "$cli" signer sign --app-version "$version" "$asset" </dev/null >/dev/null 2>&1 || signed=1
  fi
  [[ "$signed" = 0 ]] || fail "Tauri signer could not sign ${asset##*/}."
  [[ -s "$asset.sig" ]] || fail "Missing Tauri signature for ${asset##*/}."
done
unset key password
