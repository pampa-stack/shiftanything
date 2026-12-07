#!/bin/bash
set -euo pipefail
: "${HOME:?}"
[[ -f "$HOME/.shift280-profile" ]]
bundle="$HOME/KeychainProbe.app"
mkdir -p "$bundle/Contents/MacOS"
cp "$HOME/../keychain-probe" "$bundle/Contents/MacOS/keychain-probe"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>keychain-probe</string>
<key>CFBundleIdentifier</key><string>test.shiftanything.keychain280</string>
<key>CFBundleName</key><string>KeychainProbe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSBackgroundOnly</key><true/>
</dict></plist>
PLIST
/usr/bin/codesign --force --sign - "$bundle" >/dev/null 2>&1
/usr/bin/open -n -g --env "HOME=$HOME" --env "CFFIXED_USER_HOME=$HOME" \
  --env "SHIFT280_PROBE_LOG=$HOME/launch-probe.log" "$bundle" \
  --args "$HOME/Library/Keychains/shift-test.keychain-db"
for ((i=0;i<100;i++)); do
  if [[ -s "$HOME/launch-probe.log" ]]; then
    cat "$HOME/launch-probe.log"
    /usr/bin/grep -q '^PASS Security.framework:' "$HOME/launch-probe.log"
    exit $?
  fi
  sleep 0.1
done
printf '%s\n' 'FAIL LaunchServices probe did not report within 10 seconds'
exit 1
