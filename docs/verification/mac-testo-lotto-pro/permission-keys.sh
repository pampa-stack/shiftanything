#!/bin/bash
# permission_keys <bundle.app>: prints every permission that macOS could ask about once the app runs
# and returns 1 if there is one: usage keys in the Info.plist of the app and of every bundle inside
# it (helpers, XPC services, login items), signed entitlements, bundled system extensions, login
# items and privileged helpers. The lot opens only apps with none: a key the app uses only later
# still counts. The App Sandbox counts too: its container is made in the person's real ~/Library,
# outside the profile.
permission_keys() {
    local bundle=$1 found=() key ent plist dir
    [[ -f "$bundle/Contents/Info.plist" ]] || { echo "PERMISSION no Info.plist"; return 1; }
    while IFS= read -r -d '' plist; do
        for key in NSAppleEventsUsageDescription NSAccessibilityUsageDescription NSScreenCaptureUsageDescription \
            NSMicrophoneUsageDescription NSCameraUsageDescription NSAudioCaptureUsageDescription \
            NSSystemExtensionUsageDescription NSInputMonitoringUsageDescription NSSpeechRecognitionUsageDescription \
            NSLocalNetworkUsageDescription NSBluetoothAlwaysUsageDescription NSBluetoothPeripheralUsageDescription \
            NSLocationUsageDescription NSLocationWhenInUseUsageDescription NSLocationAlwaysAndWhenInUseUsageDescription \
            NSContactsUsageDescription NSCalendarsUsageDescription NSCalendarsFullAccessUsageDescription \
            NSRemindersUsageDescription NSRemindersFullAccessUsageDescription NSPhotoLibraryUsageDescription \
            NSDesktopFolderUsageDescription NSDocumentsFolderUsageDescription NSDownloadsFolderUsageDescription \
            NSRemovableVolumesUsageDescription NSNetworkVolumesUsageDescription NSHomeKitUsageDescription \
            NSMotionUsageDescription NSFocusStatusUsageDescription; do
            /usr/libexec/PlistBuddy -c "Print :$key" "$plist" >/dev/null 2>&1 && found+=("$key")
        done
    done < <(find "$bundle/Contents" -name Info.plist -print0 2>/dev/null)
    ent=$(/usr/bin/codesign -d --entitlements :- "$bundle" 2>/dev/null || true)
    for key in com.apple.security.automation.apple-events com.apple.security.device.camera \
        com.apple.security.device.audio-input com.apple.security.device.microphone \
        com.apple.security.device.bluetooth com.apple.security.personal-information. \
        com.apple.developer.system-extension.install com.apple.developer.endpoint-security.client \
        com.apple.developer.networking.networkextension com.apple.security.app-sandbox; do
        [[ "$ent" == *"<key>$key"* ]] && found+=("$key")
    done
    for dir in Library/SystemExtensions Library/LoginItems Library/LaunchServices; do
        [[ -d "$bundle/Contents/$dir" ]] && found+=("Contents/$dir")
    done
    if (( ${#found[@]} )); then
        printf 'PERMISSION %s\n' "$(printf '%s\n' "${found[@]}" | sort -u | tr '\n' ' ')"
        return 1
    fi
    printf 'PERMISSION none\n'
}
