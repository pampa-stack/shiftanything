// Own read-only AX probe. Never reads titles, descriptions, values or clipboard history.
import Foundation
import ApplicationServices
guard CommandLine.arguments.count == 2,
      let pid = Int32(CommandLine.arguments[1]), AXIsProcessTrusted() else { exit(77) }
let app = AXUIElementCreateApplication(pid)
var value: CFTypeRef?
var found = false
if AXUIElementCopyAttributeValue(app, "AXWindows" as CFString, &value) == .success,
   let windows = value as? [AXUIElement] {
for window in windows {
    var role: CFTypeRef?
    if AXUIElementCopyAttributeValue(window, "AXRole" as CFString, &role) == .success,
       let role = role as? String { print(role); found = true }
}
}
for attribute in ["AXMenuBar", "AXExtrasMenuBar"] {
    value = nil
    if AXUIElementCopyAttributeValue(app, attribute as CFString, &value) == .success,
       let element = value {
        var role: CFTypeRef?
        if AXUIElementCopyAttributeValue(element as! AXUIElement, "AXRole" as CFString, &role) == .success,
           let role = role as? String { print(role); found = true }
    }
}
if !found { print("NO WINDOW OR MENU BAR; no content read"); exit(1) }
