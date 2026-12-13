// Own read-only observer for the MAIN-authorized macOS verification exception.
import Foundation
import AppKit
import ApplicationServices
import CoreGraphics
import Darwin

let expectedExecutable = "/System/Library/CoreServices/CoreServicesUIAgent.app/Contents/MacOS/CoreServicesUIAgent"
func expectedOwner(_ pid: Int32, _ executable: String) -> Bool {
    pid > 0 && executable == expectedExecutable
}
func ownerWindowCount(_ pid: Int32, _ windows: [[String: Any]]) -> Int {
    windows.filter { ($0[kCGWindowOwnerPID as String] as? NSNumber)?.int32Value == pid }.count
}
if CommandLine.arguments == [CommandLine.arguments[0], "--test"] {
    // Recorded owner PID/path from the Air; window controls are tested separately.
    let recorded: [[String: Any]] = [[kCGWindowOwnerPID as String: 645]]
    precondition(expectedOwner(645, expectedExecutable))
    precondition(!expectedOwner(645, "/tmp/CoreServicesUIAgent"))
    precondition(ownerWindowCount(645, recorded) == 1)
    precondition(ownerWindowCount(646, recorded) == 0)
    precondition(ownerWindowCount(645, []) == 0)
    precondition(ownerWindowCount(645, recorded + recorded) == 2)
    print("PASS verification owner identity and CG window counts")
    exit(0)
}

guard CommandLine.arguments.count == 2,
      let pid = Int32(CommandLine.arguments[1]), pid > 0,
      AXIsProcessTrusted() else {
    fputs("STOP verification observer unavailable or wrong owner; no permission requested\n", stderr)
    exit(77)
}
// sys/proc_info.h: PROC_PIDPATHINFO_MAXSIZE is 4 * MAXPATHLEN; Swift cannot import that macro.
var pathBuffer = [CChar](repeating: 0, count: 4 * Int(MAXPATHLEN))
let pathSize = proc_pidpath(pid, &pathBuffer, UInt32(pathBuffer.count))
let executable = String(decoding: pathBuffer.prefix(while: { $0 != 0 }).map { UInt8(bitPattern: $0) }, as: UTF8.self)
guard pathSize > 0, expectedOwner(pid, executable) else {
    fputs("STOP verification owner executable mismatch\n", stderr)
    exit(77)
}
guard let metadata = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]] else {
    fputs("STOP verification CG enumeration failed\n", stderr)
    exit(77)
}
switch ownerWindowCount(pid, metadata) {
case 1: break
case 0:
    fputs("STOP verification CG window not present; evidence incomplete\n", stderr)
    exit(1)
default:
    fputs("STOP multiple verification CG windows\n", stderr)
    exit(77)
}
var incomplete = false
func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    switch AXUIElementCopyAttributeValue(element, name as CFString, &value) {
    case .success: return value
    case .noValue, .attributeUnsupported: return nil
    default:
        incomplete = true
        return nil
    }
}
func text(_ element: AXUIElement, _ name: String) -> String {
    attribute(element, name) as? String ?? ""
}
let app = AXUIElementCreateApplication(pid)
guard let windows = attribute(app, "AXWindows") as? [AXUIElement] else {
    fputs("STOP verification windows unreadable\n", stderr)
    exit(1)
}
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
let payload: [String: Any] = ["owner": "CoreServicesUIAgent", "pid": pid, "executable": executable,
                            "windows": observed, "incomplete": incomplete]
do {
    let data = try JSONSerialization.data(withJSONObject: payload, options: [.sortedKeys])
    FileHandle.standardOutput.write(data)
    print("")
} catch {
    fputs("STOP verification observer serialization failed\n", stderr)
    exit(1)
}
