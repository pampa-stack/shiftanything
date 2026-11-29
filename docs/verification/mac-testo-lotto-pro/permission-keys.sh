#!/bin/bash
# permission_keys <bundle.app>: prints every permission that macOS could ask about once the app runs
# (usage keys in Info.plist, signed entitlements, bundled system extensions) and returns 1 if there
# is one. The lot opens only apps with none: a key the app uses only later still counts. The App
# Sandbox counts too: its container is made in the person's real ~/Library, outside the profile.
permission_keys() {
    local bundle=$1 plist found=() key ent
    plist="$bundle/Contents/Info.plist"
    [[ -f "$plist" ]] || { echo "PERMISSION no Info.plist"; return 1; }
    for key in NSAppleEventsUsageDescription NSAccessibilityUsageDescription NSScreenCaptureUsageDescription \
        NSMicrophoneUsageDescription NSCameraUsageDescription NSSystemExtensionUsageDescription \
        NSInputMonitoringUsageDescription NSSpeechRecognitionUsageDescription; do
        /usr/libexec/PlistBuddy -c "Print :$key" "$plist" >/dev/null 2>&1 && found+=("$key")
    done
    ent=$(/usr/bin/codesign -d --entitlements :- "$bundle" 2>/dev/null || true)
    for key in com.apple.security.automation.apple-events com.apple.security.device.camera \
        com.apple.security.device.audio-input com.apple.security.device.microphone \
        com.apple.developer.system-extension.install com.apple.developer.endpoint-security.client \
        com.apple.developer.networking.networkextension com.apple.security.app-sandbox; do
        [[ "$ent" == *"<key>$key</key>"* ]] && found+=("$key")
    done
    [[ -d "$bundle/Contents/Library/SystemExtensions" ]] && found+=(Contents/Library/SystemExtensions)
    if (( ${#found[@]} )); then
        printf 'PERMISSION %s\n' "${found[*]}"
        return 1
    fi
    printf 'PERMISSION none\n'
}
