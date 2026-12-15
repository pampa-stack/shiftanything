#!/usr/bin/env bash
# Tracing would print the signing key: off before anything touches it, even when bash -x or SHELLOPTS turned it on.
set +x
# Create signed updater assets locally from the verified release DMG, DEB and Windows NSIS setup.
set -euo pipefail
umask 077
export LC_ALL=C
# Key and password come only from the environment (op run). They leave it here, so the checks below never see
# them, and reach only sign-updater-assets.sh, which hands them to the signer alone.
signing_key="${TAURI_SIGNING_PRIVATE_KEY-}"
signing_password="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD-}"
key_path_set="${TAURI_SIGNING_PRIVATE_KEY_PATH+set}"
unset TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD TAURI_SIGNING_PRIVATE_KEY_PATH

usage() {
  printf '%s\n' 'Usage: package-tauri-updater.sh VERSION DMG DMG_SHA256 DEB DEB_SHA256 WINDOWS_SETUP WINDOWS_SHA256 RELEASE_OWNER/REPO NEW_OUTPUT_DIRECTORY' \
    'Requires APPLE_TEAM_ID and TAURI_SIGNING_PRIVATE_KEY (with TAURI_SIGNING_PRIVATE_KEY_PASSWORD for an encrypted key),' \
    'set by op run from 1Password references: packaging/RELEASE.md.' \
    'SHIFT_RELEASE_COMMIT is the full commit of the three packages; windows-receipt.json sits next to the setup.' \
    'SHIFT_TAURI_CLI names the Tauri CLI by absolute path; SHIFT_OPENSSL an OpenSSL 3 binary (default: openssl) to verify the signatures.' \
    'WINDOWS_SETUP comes from packaging/windows/release-nsis.ps1, WINDOWS_SHA256 from its windows-receipt.json.' \
    'SHIFT_LAUNCHER_UPDATE_PUBKEY, the key compiled into the launchers, must be packaging/updater-public-key.txt.' \
    'All updater signatures must match SHIFT_UPDATER_SIGNING_PUBKEY, the key the previous launchers trust;' \
    'it defaults to SHIFT_LAUNCHER_UPDATE_PUBKEY and differs only in a release that changes the key (packaging/RELEASE.md).' \
    'Each launcher reads latest-<ID of its key>.json: the script writes the file of the signing key (and of the compiled key in a bridge release).' \
    'SHIFT_LEGACY_LATEST_JSON with SHIFT_LEGACY_LATEST_SHA256 (its exact SHA-256), the bridge latest.json of #497 (v0.26.0 bytes), replaces latest.json byte for byte until 23 Dec 2026; unset, latest.json is this release.' \
    'SHIFT_KEY_BRIDGE_FILES, colon-separated, lists the latest-<ID>.json files of earlier keys still in use; they are carried into the release.'
}
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }
if [[ $# = 1 && ( "$1" = --help || "$1" = -h ) ]]; then usage; exit 0; fi
[[ $# = 9 ]] || { usage >&2; exit 2; }
version=$1
input_dmg=$2
expected_dmg_hash=$3
input_deb=$4
expected_deb_hash=$5
input_setup=$6
expected_setup_hash=$7
repo=$8
output=$9
[[ "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || fail 'Expected a three-part stable version.'
[[ "$expected_dmg_hash" =~ ^[a-f0-9]{64}$ && "$expected_deb_hash" =~ ^[a-f0-9]{64}$ && "$expected_setup_hash" =~ ^[a-f0-9]{64}$ ]] \
  || fail 'Provide the three release receipt SHA-256 values in lowercase.'
[[ "$repo" =~ ^[A-Za-z0-9]([A-Za-z0-9-]{0,37}[A-Za-z0-9])?/[A-Za-z0-9][A-Za-z0-9._-]{0,99}$ ]] \
  || fail 'Provide the approved GitHub release owner and repository as OWNER/REPO.'
[[ "$(uname -s)" = Darwin && "$(uname -m)" = arm64 ]] || fail 'Run this tool on macOS Apple Silicon.'
[[ -f "$input_dmg" && -f "$input_deb" && -f "$input_setup" ]] || fail 'All three packages must exist.'
# The packages come from one commit: SHIFT_RELEASE_COMMIT. The Windows receipt, written by the build, must name it.
[[ "${SHIFT_RELEASE_COMMIT:-}" =~ ^[0-9a-f]{40}$ ]] || fail 'Set SHIFT_RELEASE_COMMIT to the full commit the three packages were built from.'
# These tools run from that commit, with no local change, and the commit is already on main.
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
[[ "$(git -C "$repo_root" rev-parse HEAD)" = "$SHIFT_RELEASE_COMMIT" ]] || fail 'Check out SHIFT_RELEASE_COMMIT before signing its packages.'
[[ -z "$(git -C "$repo_root" status --porcelain)" ]] || fail 'The checkout has local changes: sign from a clean checkout of SHIFT_RELEASE_COMMIT.'
git -C "$repo_root" merge-base --is-ancestor "$SHIFT_RELEASE_COMMIT" refs/remotes/origin/main \
  || fail 'SHIFT_RELEASE_COMMIT is not on origin/main: merge it, then git fetch.'
receipt="$(dirname -- "$input_setup")/windows-receipt.json"
[[ -f "$receipt" ]] || fail 'Keep windows-receipt.json from release-nsis.ps1 next to the Windows setup.'
python3 - "$receipt" "$SHIFT_RELEASE_COMMIT" "$version" "$expected_setup_hash" <<'PY' || fail 'The Windows receipt does not match the release commit, version and setup hash.'
import json, sys
receipt = json.load(open(sys.argv[1], encoding="utf-8-sig"))
sys.exit(0 if (receipt.get("commit"), receipt.get("version"), receipt.get("sha256")) == tuple(sys.argv[2:5]) else 1)
PY
# The catalog edition built into the packages is made only at release (#344): refuse to sign updates when the edition of the built
# commit, not of this folder, is older than its lists (#369).
python3 "$(dirname "${BASH_SOURCE[0]}")/../tools/catalogo_remoto.py" check --release --commit "$SHIFT_RELEASE_COMMIT" >&2 \
  || fail 'The catalog edition of SHIFT_RELEASE_COMMIT is older than the lists: run tools/catalogo_remoto.py release and merge it first (packaging/RELEASE.md, step 1).'
[[ "${APPLE_TEAM_ID:-}" =~ ^[A-Z0-9]{10}$ ]] || fail 'Configure the Apple Developer signing team.'
[[ -n "${SHIFT_LAUNCHER_UPDATE_PUBKEY:-}" ]] || fail 'Set SHIFT_LAUNCHER_UPDATE_PUBKEY to the updater public key compiled into the launchers.'
recorded_key="$(cd "$(dirname "${BASH_SOURCE[0]}")" && tr -d '[:space:]' < updater-public-key.txt)"
[[ "$(tr -d '[:space:]' <<< "$SHIFT_LAUNCHER_UPDATE_PUBKEY")" = "$recorded_key" ]] \
  || fail 'SHIFT_LAUNCHER_UPDATE_PUBKEY is not packaging/updater-public-key.txt, the key the launchers are built with.'
export SHIFT_UPDATER_SIGNING_PUBKEY="${SHIFT_UPDATER_SIGNING_PUBKEY:-$SHIFT_LAUNCHER_UPDATE_PUBKEY}"
python3 "$(dirname "${BASH_SOURCE[0]}")/updater-signing-key.py" "$version" "$SHIFT_UPDATER_SIGNING_PUBKEY" >/dev/null \
  || fail 'SHIFT_UPDATER_SIGNING_PUBKEY may not sign this version.'
[[ -z "$key_path_set" ]] || fail 'Pass the signing key in TAURI_SIGNING_PRIVATE_KEY with op run, not as a file.'
[[ -n "$signing_key" ]] || fail 'Set TAURI_SIGNING_PRIVATE_KEY with op run.'
[[ ! -e "$output" && ! -L "$output" ]] || fail 'Choose a fresh output directory.'
[[ "$(/usr/sbin/spctl --status)" = 'assessments enabled' ]] || fail 'Gatekeeper assessments are required.'
# The signer gets the key: it is the Tauri CLI named by absolute path, never one found on PATH.
cli="${SHIFT_TAURI_CLI-}"
[[ "$cli" = /* && -f "$cli" && -x "$cli" ]] || fail 'Set SHIFT_TAURI_CLI to the absolute path of the official Tauri CLI.'
[[ "$("$cli" --version 2>/dev/null)" =~ ^tauri-cli\ 2\.[0-9]+\.[0-9]+ ]] || fail 'SHIFT_TAURI_CLI is not Tauri CLI 2.'
sign_help="$("$cli" signer sign --help 2>/dev/null)" || fail 'SHIFT_TAURI_CLI is not a working Tauri CLI.'
[[ "$sign_help" = *--app-version* ]] || fail 'Use a Tauri CLI that supports version-bound signatures.'

app_name='Sh*ftAnything.app'
app_id=it.promptica.shiftanything
mac_name="ShiftAnything-$version-macos-arm64.app.tar.gz"
linux_name="ShiftAnything-$version-linux-amd64.deb"
portable_name="ShiftAnything-$version-linux-amd64.tar.gz"
windows_name="ShiftAnything-$version-windows-x64-setup.exe"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
# shellcheck source=macos/check-bundle.sh
. "$here/macos/check-bundle.sh"
parent="$(cd "$(dirname -- "$output")" && pwd -P)"
case "$output" in */) fail 'Output must name a new directory without a trailing slash.' ;; esac
output="$parent/$(basename -- "$output")"
work="$(mktemp -d "$parent/.shiftanything-updater.XXXXXXXX")"
mount="$work/mount"
mounted=0
cleanup() {
  local result=$?
  if [[ "$mounted" = 1 ]] && ! hdiutil detach "$mount" -quiet; then
    printf 'error: detach %s before cleaning temporary files\n' "$mount" >&2
    exit 1
  fi
  rm -rf -- "$work"
  exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir "$mount" "$work/extracted" "$work/assets"
assets="$work/assets"
dmg="$work/source.dmg"
deb="$assets/$linux_name"
setup="$assets/$windows_name"
cp -- "$input_dmg" "$dmg"
cp -- "$input_deb" "$deb"
cp -- "$input_setup" "$setup"
sha256() { shasum -a 256 < "$1" | awk '{print $1}'; }
[[ "$(sha256 "$dmg")" = "$expected_dmg_hash" && "$(sha256 "$deb")" = "$expected_deb_hash" && "$(sha256 "$setup")" = "$expected_setup_hash" ]] \
  || fail 'A package does not match its release receipt.'
# Windows checks Authenticode in release-nsis.ps1. Here the setup must be the NSIS build of this product and version.
python3 "$here/windows/check-setup.py" "$setup" "$version" || fail 'The Windows setup is not the ShiftAnything NSIS installer for this version.'
printf 'PASS Windows NSIS setup identity and version\n'

assess() {
  local result
  result="$(/usr/sbin/spctl --assess --ignore-cache --no-cache -vv "$@" 2>&1)" || return 1
  grep -qx 'source=Notarized Developer ID' <<< "$result"
}
verify_signature() {
  local file=$1 identifier=$2 details requirement
  requirement="=anchor apple generic and identifier \"$identifier\" and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"$APPLE_TEAM_ID\""
  codesign --verify --strict --all-architectures -R "$requirement" "$file"
  details="$(codesign --display --verbose=4 "$file" 2>&1)"
  grep -q '^Timestamp=.' <<< "$details"
  if [[ "$identifier" = "$app_id" ]]; then
    grep -Eq '^CodeDirectory .*flags=0x[[:xdigit:]]+\([^)]*runtime' <<< "$details"
  fi
}
verify_app() {
  local app=$1 plist="$1/Contents/Info.plist"
  [[ -d "$app" && ! -L "$app" ]] || fail 'The expected application bundle is missing.'
  [[ "$(plutil -extract CFBundleIdentifier raw -o - "$plist")" = "$app_id" \
    && "$(plutil -extract CFBundleShortVersionString raw -o - "$plist")" = "$version" \
    && "$(plutil -extract CFBundleExecutable raw -o - "$plist")" = ShiftAnything \
    && "$(lipo -archs "$app/Contents/MacOS/ShiftAnything")" = arm64 ]] || fail 'Unexpected macOS bundle identity, version or architecture.'
  check_bundle_modes "$app"
  codesign --verify --strict --deep --all-architectures "$app"
  verify_signature "$app" "$app_id"
  xcrun stapler validate "$app" >/dev/null
  assess --type execute "$app"
}

verify_signature "$dmg" "$app_id.disk-image"
xcrun stapler validate "$dmg" >/dev/null
assess --type open --context context:primary-signature "$dmg"
hdiutil verify -quiet "$dmg"
hdiutil attach "$dmg" -readonly -nobrowse -noautoopen -mountpoint "$mount" -quiet
mounted=1
verify_app "$mount/$app_name"
# The app embeds the catalog files of the commit it was built from: they must be those of SHIFT_RELEASE_COMMIT.
python3 "$here/check-embedded-catalog.py" "$SHIFT_RELEASE_COMMIT" "$mount/$app_name/Contents/MacOS/ShiftAnything" \
  || fail 'The macOS app was not built from SHIFT_RELEASE_COMMIT.'
python3 "$here/check-update-channel.py" "$mount/$app_name/Contents/MacOS/ShiftAnything" \
  || fail 'The macOS app cannot update itself: build it with the update address and key.'
# Byte strings alone do not prove the app uses them: run the mounted launcher and compare what it reports (#724).
# The single source is packaging/updater-endpoint.txt; the file name carries the ID of the compiled key.
expected_channel="$(python3 - "$here" <<'PY'
import base64
import os
import sys
from pathlib import Path
try:
    endpoint = (Path(sys.argv[1]) / "updater-endpoint.txt").read_text(encoding="utf-8").strip()
    if not endpoint.endswith("/latest.json"):
        raise ValueError(f"unexpected endpoint {endpoint!r}")
    key = os.environ.get("SHIFT_LAUNCHER_UPDATE_PUBKEY", "")
    lines = base64.b64decode(key.strip(), validate=True).decode("utf-8").splitlines()
    record = base64.b64decode(lines[1], validate=True)
    if len(record) != 42:
        raise ValueError("unexpected updater public key")
    key_id = record[2:10][::-1].hex().upper()
    print(endpoint.replace("latest.json", f"latest-{key_id}.json"))
except Exception as error:
    print(f"error: cannot compute the expected update channel: {error}", file=sys.stderr)
    sys.exit(1)
PY
)" || fail 'Cannot compute the expected update channel.'
[[ -n "$expected_channel" ]] || fail 'Cannot compute the expected update channel.'
channel_output="$("$mount/$app_name/Contents/MacOS/ShiftAnything" --check-update-channel)" \
  || fail 'The mounted macOS app did not report its update channel.'
[[ "$channel_output" = "darwin-aarch64 $expected_channel" ]] \
  || fail "The macOS app reports '${channel_output}' instead of 'darwin-aarch64 ${expected_channel}'."
printf 'PASS macOS app update channel: %s\n' "$channel_output"
/usr/bin/tar --mac-metadata -czf "$assets/$mac_name" -C "$mount" "$app_name"
/usr/bin/tar --mac-metadata -xzpf "$assets/$mac_name" -C "$work/extracted"
verify_app "$work/extracted/$app_name"
hdiutil detach "$mount" -quiet
mounted=0
printf 'PASS notarized macOS installer and updater archive round-trip\n'

ar -p "$deb" data.tar.zst | tar -xOf - ./usr/bin/shiftanything > "$work/linux-shiftanything" \
  || fail 'Cannot read the launcher in the Debian package.'
python3 "$here/check-embedded-catalog.py" "$SHIFT_RELEASE_COMMIT" "$work/linux-shiftanything" \
  || fail 'The Debian package was not built from SHIFT_RELEASE_COMMIT.'
python3 "$here/check-update-channel.py" "$work/linux-shiftanything" \
  || fail 'The Debian package cannot update itself: build it with the update address and key.'
# The NSIS setup is an archive: 7-Zip reads the launcher out of it without running anything.
command -v 7zz >/dev/null || fail 'Install 7-Zip (7zz) to check the launcher inside the Windows setup.'
mkdir -p "$work/windows"
7zz e -y -bso0 -bsp0 -o"$work/windows" "$setup" ShiftAnything.exe >/dev/null \
  || fail 'Cannot read the launcher in the Windows setup.'
python3 "$here/check-update-channel.py" "$work/windows/ShiftAnything.exe" \
  || fail 'The Windows setup cannot update itself: build it with the update address and key.'
bash "$here/linux/portable-tar.sh" "$version" "$deb" "$expected_deb_hash" "$assets"

TAURI_SIGNING_PRIVATE_KEY="$signing_key" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$signing_password" \
  /bin/bash "$here/sign-updater-assets.sh" "$version" "$assets/$mac_name" "$deb" "$setup"
unset signing_key signing_password
# Each signature must verify with the registered signing key, not only carry its ID.
for asset in "$assets/$mac_name" "$deb" "$setup"; do
  python3 "$here/verify-updater-signature.py" "$SHIFT_UPDATER_SIGNING_PUBKEY" "$asset" "$version" \
    || fail "The signature of ${asset##*/} does not verify with SHIFT_UPDATER_SIGNING_PUBKEY."
done
python3 - "$assets" "$repo" "$version" "$mac_name" "$linux_name" "$windows_name" <<'PY'
import base64
import json
import os
from pathlib import Path
import sys

assets = Path(sys.argv[1])
repo, version, mac_name, linux_name, windows_name = sys.argv[2:]
public = os.environ["SHIFT_UPDATER_SIGNING_PUBKEY"]
lines = base64.b64decode(public.strip(), validate=True).decode("utf-8").splitlines()
if len(lines) != 2:
    sys.exit("Unexpected Tauri public key format.")
public_record = base64.b64decode(lines[1], validate=True)
if len(public_record) != 42:
    sys.exit("Unexpected Tauri public key record.")
platforms = {}
key_ids = set()
for target, name in [("darwin-aarch64", mac_name), ("linux-x86_64-deb", linux_name), ("windows-x86_64", windows_name)]:
    signature = (assets / f"{name}.sig").read_text().strip()
    lines = base64.b64decode(signature, validate=True).decode("utf-8").splitlines()
    if len(lines) != 4 or not lines[2].startswith("trusted comment: ") or f"version:{version}" not in lines[2].split("\t"):
        sys.exit(f"The Tauri signature for {target} does not bind the requested version.")
    record = base64.b64decode(lines[1], validate=True)
    if len(record) != 74:
        sys.exit(f"Unexpected Tauri signature record for {target}.")
    key_id = record[2:10]
    key_ids.add(key_id)
    if key_id != public_record[2:10]:
        sys.exit(f"The Tauri signing key for {target} does not match SHIFT_UPDATER_SIGNING_PUBKEY.")
    platforms[target] = {"signature": signature, "url": f"https://github.com/{repo}/releases/download/v{version}/{name}"}
if len(key_ids) != 1:
    sys.exit("The updater assets were signed by different keys.")
(assets / "latest.json").write_text(json.dumps({"version": version, "platforms": platforms}, indent=2) + "\n")
PY
# One update file per key (#497): a launcher reads latest-<ID of its compiled key>.json, so a key that changes later never leaves a copy
# with a file it cannot verify. latest.json stays for the launchers up to 0.27.1 (packaging/RELEASE.md, «Chiave degli aggiornamenti»).
# bash 3.2 (the macOS default) has no mapfile. A failure inside <( ) is not seen, so the names are taken from a command substitution.
key_names="$(python3 "$here/file-per-chiave.py" make "$version" "$assets" "$SHIFT_UPDATER_SIGNING_PUBKEY" "$SHIFT_LAUNCHER_UPDATE_PUBKEY")" \
  || fail 'Could not make the update file of the key.'
if [[ -n "${SHIFT_KEY_BRIDGE_FILES:-}" ]]; then
  IFS=: read -r -a bridge_files <<< "$SHIFT_KEY_BRIDGE_FILES"
  carried="$(python3 "$here/file-per-chiave.py" carry "$version" "$assets" "${bridge_files[@]}")" \
    || fail 'A file of an earlier key cannot be carried into this release.'
  key_names="$key_names"$'\n'"$carried"
fi
# latest.json is what the launchers up to 0.27.1 read (#497). Until 23 Dec 2026 it must stay the bridge, not this release: with the option it is
# the bridge file, byte for byte, after checks; without it, it is the manifest of this release.
if [[ -n "${SHIFT_LEGACY_LATEST_JSON:-}" || -n "${SHIFT_LEGACY_LATEST_SHA256:-}" ]]; then
  [[ -f "${SHIFT_LEGACY_LATEST_JSON:-}" && "${SHIFT_LEGACY_LATEST_SHA256:-}" =~ ^[a-f0-9]{64}$ ]] \
    || fail 'SHIFT_LEGACY_LATEST_JSON (a file) and SHIFT_LEGACY_LATEST_SHA256 (its exact SHA-256, lowercase) go together.'
  # The bridge is signed by the OLD key: the file must be exactly the published one, and every signature must verify on its package.
  python3 "$here/file-per-chiave.py" legacy "$version" "$assets" "$SHIFT_LEGACY_LATEST_JSON" "$SHIFT_LEGACY_LATEST_SHA256" "$(tr -d '[:space:]' < "$here/updater-retired-public-key.txt")" >/dev/null \
    || fail 'SHIFT_LEGACY_LATEST_JSON is not the bridge of #497, or its signatures do not verify with the old key.'
fi
key_files=()
while IFS= read -r name; do key_files+=("$name"); done <<< "$key_names"
[[ ${#key_files[@]} -ge 1 ]] || fail 'Expected the update file of the key.'
python3 "$here/file-per-chiave.py" check "$version" "$assets" "$SHIFT_LAUNCHER_UPDATE_PUBKEY" >/dev/null || fail 'The update files of the keys are not consistent.'
# Fixed download names (#485): four byte-for-byte copies without the version, so releases/latest/download/<name> never changes. They
# have rows in SHA256SUMS.txt with the hash of the versioned file; latest.json and the .sig files do not name them.
fixed_names="$(python3 "$here/link-fissi.py" make "$version" "$assets" "$dmg")" || fail 'Could not make the fixed download names.'
# bash 3.2 (the macOS default) has no mapfile.
fixed=()
while IFS= read -r name; do fixed+=("$name"); done <<< "$fixed_names"
[[ ${#fixed[@]} = 4 ]] || fail 'Expected four fixed download names.'
(
  cd "$assets"
  shasum -a 256 "$mac_name" "$mac_name.sig" "$linux_name" "$linux_name.sig" "$portable_name" "$windows_name" "$windows_name.sig" "${fixed[@]}" latest.json "${key_files[@]}" > SHA256SUMS.txt
  shasum -a 256 -c SHA256SUMS.txt
)
python3 "$here/link-fissi.py" check "$version" "$assets" "$expected_dmg_hash" || fail 'The fixed download names do not match the versioned files.'
# No local path or personal name may leave in the app files or in the release assets (tools/controllo_percorsi_personali.py). The list of
# names comes only from the environment (SHIFT_NOMI_PERSONE, comma or newline separated), never from the repository.
[[ -n "${SHIFT_NOMI_PERSONE:-}" ]] || fail 'Set SHIFT_NOMI_PERSONE (the list of personal names to look for) before the upload check.'
# It also reads the launcher binaries (UTF-8 and UTF-16LE) of the macOS app and of the Debian package, extracted above before the packages
# were compressed, and the archives in $assets (the update archive, the Debian package) from the inside. Release builds map the source, Cargo
# and rustup folders away with packaging/remap-paths.sh; this is the proof that they did.
python3 "$here/../tools/controllo_percorsi_personali.py" --assets "$assets" \
  --file "$work/extracted/$app_name/Contents/MacOS/ShiftAnything" --file "$work/linux-shiftanything" >&2 \
  || fail 'A local path or a personal name is in the app files, in a launcher binary or in the release assets: remove it before the upload.'
# A fresh directory reserves the destination. The manifest is exposed only once its assets exist.
mkdir -- "$output"
for file in "$mac_name" "$mac_name.sig" "$linux_name" "$linux_name.sig" "$portable_name" "$windows_name" "$windows_name.sig" "${fixed[@]}" SHA256SUMS.txt latest.json "${key_files[@]}"; do
  mv -- "$assets/$file" "$output/$file"
done
printf 'PASS local updater assets ready for GitHub release v%s in %s\n' "$version" "$output"
