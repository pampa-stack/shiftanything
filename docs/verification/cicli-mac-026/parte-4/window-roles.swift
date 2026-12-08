// Own read-only AX probe. Never reads titles, descriptions, values or clipboard history.
import Foundation
import ApplicationServices
guard CommandLine.arguments.count == 2,
      let pid = Int32(CommandLine.arguments[1]), AXIsProcessTrusted() else { exit(77) }
let app = AXUIElementCreateApplication(pid)
var value: CFTypeRef?
guard AXUIElementCopyAttributeValue(app, "AXWindows" as CFString, &value) == .success,
      let windows = value as? [AXUIElement], !windows.isEmpty else {
    print("NO WINDOWS; no content read")
    exit(1)
}
for window in windows {
    var role: CFTypeRef?
    if AXUIElementCopyAttributeValue(window, "AXRole" as CFString, &role) == .success,
       let role = role as? String { print(role) }
}
