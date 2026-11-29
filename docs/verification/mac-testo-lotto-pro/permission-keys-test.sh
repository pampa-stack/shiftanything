#!/bin/bash
# Checks permission_keys on throwaway bundles: one clean, one per kind of permission it must refuse.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd -P)"
source "$here/permission-keys.sh"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/permission-keys.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
make_bundle() {
    local app="$tmp/$1.app"
    mkdir -p "$app/Contents/MacOS"
    /usr/libexec/PlistBuddy -c 'Add :CFBundleIdentifier string test.permission' "$app/Contents/Info.plist" >/dev/null
    printf '%s' "$app"
}
fail=0
clean=$(make_bundle clean)
permission_keys "$clean" >/dev/null || { echo "FAIL clean bundle refused"; fail=1; }
for key in NSAppleEventsUsageDescription NSMicrophoneUsageDescription NSCameraUsageDescription NSLocalNetworkUsageDescription; do
    app=$(make_bundle "$key")
    /usr/libexec/PlistBuddy -c "Add :$key string why" "$app/Contents/Info.plist" >/dev/null
    out=$(permission_keys "$app") && { echo "FAIL $key accepted"; fail=1; }
    [[ "$out" == *"$key"* ]] || { echo "FAIL $key not named: $out"; fail=1; }
done
ext=$(make_bundle extension)
mkdir -p "$ext/Contents/Library/SystemExtensions"
permission_keys "$ext" >/dev/null && { echo "FAIL system extension accepted"; fail=1; }
# A signed entitlement alone (no usage key) is refused too: ad-hoc signature on a tiny copy of true(1).
signed=$(make_bundle entitled)
cp /usr/bin/true "$signed/Contents/MacOS/entitled"
/usr/libexec/PlistBuddy -c 'Add :CFBundleExecutable string entitled' "$signed/Contents/Info.plist" >/dev/null
cat > "$tmp/ent.plist" <<'PL'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>com.apple.security.automation.apple-events</key><true/></dict></plist>
PL
/usr/bin/codesign -f -s - --entitlements "$tmp/ent.plist" "$signed" 2>/dev/null
permission_keys "$signed" >/dev/null && { echo "FAIL apple-events entitlement accepted"; fail=1; }
# The App Sandbox entitlement alone is refused: its container lives outside the profile.
sandboxed=$(make_bundle sandboxed)
cp /usr/bin/true "$sandboxed/Contents/MacOS/sandboxed"
/usr/libexec/PlistBuddy -c 'Add :CFBundleExecutable string sandboxed' "$sandboxed/Contents/Info.plist" >/dev/null
sed 's/automation.apple-events/app-sandbox/' "$tmp/ent.plist" > "$tmp/sandbox.plist"
/usr/bin/codesign -f -s - --entitlements "$tmp/sandbox.plist" "$sandboxed" 2>/dev/null
permission_keys "$sandboxed" >/dev/null && { echo "FAIL app-sandbox entitlement accepted"; fail=1; }
# A usage key in a helper bundle inside the app is refused like one in the app itself.
nested=$(make_bundle nested)
mkdir -p "$nested/Contents/Library/Helpers/Helper.app/Contents"
/usr/libexec/PlistBuddy -c 'Add :NSCameraUsageDescription string why' "$nested/Contents/Library/Helpers/Helper.app/Contents/Info.plist" >/dev/null
permission_keys "$nested" >/dev/null && { echo "FAIL nested helper key accepted"; fail=1; }
(( fail == 0 )) && echo "PASS permission_keys: 1 clean bundle opened, 8 refused"
exit $fail
