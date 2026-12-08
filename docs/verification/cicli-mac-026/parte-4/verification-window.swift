// Own read-only observer for the MAIN-authorized macOS verification exception.
import Foundation
import AppKit
import ApplicationServices

guard CommandLine.arguments.count == 2,
      let pid = Int32(CommandLine.arguments[1]), pid > 0,
      let application = NSRunningApplication(processIdentifier: pid),
      application.bundleIdentifier == "com.apple.CoreServicesUIAgent",
      AXIsProcessTrusted() else {
    fputs("STOP verification observer unavailable or wrong owner; no permission requested\n", stderr)
    exit(77)
}
func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
}
func text(_ element: AXUIElement, _ name: String) -> String {
    attribute(element, name) as? String ?? ""
}
let app = AXUIElementCreateApplication(pid)
guard let windows = attribute(app, "AXWindows") as? [AXUIElement] else {
    fputs("STOP verification windows unreadable\n", stderr)
    exit(1)
}
var incomplete = false
var count = 0
func walk(_ element: AXUIElement, _ depth: Int, _ entries: inout [[String: String]]) {
    guard depth < 32, count < 512 else { incomplete = true; return }
    count += 1
    let role = text(element, "AXRole")
    let title = text(element, "AXTitle")
    let description = text(element, "AXDescription")
    let value = role == "AXStaticText" ? text(element, "AXValue") : ""
    entries.append(["role": role, "subrole": text(element, "AXSubrole"),
                    "text": !title.isEmpty ? title : (!description.isEmpty ? description : value)])
    var childrenValue: CFTypeRef?
    let status = AXUIElementCopyAttributeValue(element, "AXChildren" as CFString, &childrenValue)
    if status == .success, let children = childrenValue as? [AXUIElement] {
        for child in children { walk(child, depth + 1, &entries) }
    } else if status != .attributeUnsupported && status != .noValue {
        incomplete = true
    }
}
var observed: [[[String: String]]] = []
for window in windows {
    var entries: [[String: String]] = []
    walk(window, 0, &entries)
    observed.append(entries)
}
let payload: [String: Any] = ["owner": "CoreServicesUIAgent", "windows": observed, "incomplete": incomplete]
do {
    let data = try JSONSerialization.data(withJSONObject: payload, options: [.sortedKeys])
    FileHandle.standardOutput.write(data)
    print("")
} catch {
    fputs("STOP verification observer serialization failed\n", stderr)
    exit(1)
}
