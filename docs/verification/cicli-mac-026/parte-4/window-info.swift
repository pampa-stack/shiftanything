// Own read-only window metadata. No image, title, owner name or window from another PID is emitted.
// Apple: https://developer.apple.com/documentation/coregraphics/cgwindowlistcopywindowinfo(_:_:)
import Foundation
import CoreGraphics

func visibleSizes(_ windows: [[String: Any]], pid: Int32) -> [(Double, Double)] {
    windows.compactMap { window in
        guard (window[kCGWindowOwnerPID as String] as? NSNumber)?.int32Value == pid,
              let bounds = window[kCGWindowBounds as String] as? [String: Any],
              let width = bounds["Width"] as? NSNumber, let height = bounds["Height"] as? NSNumber,
              width.doubleValue.isFinite, height.doubleValue.isFinite,
              width.doubleValue > 0, height.doubleValue > 0 else { return nil }
        return (width.doubleValue, height.doubleValue)
    }
}

if CommandLine.arguments == [CommandLine.arguments[0], "--test"] {
    let windows: [[String: Any]] = [
        [kCGWindowOwnerPID as String: 42, kCGWindowBounds as String: ["Width": 300, "Height": 200]],
        [kCGWindowOwnerPID as String: 7, kCGWindowBounds as String: ["Width": 300, "Height": 200]],
        [kCGWindowOwnerPID as String: 42, kCGWindowBounds as String: ["Width": 0, "Height": 200]],
        [kCGWindowOwnerPID as String: 42, kCGWindowBounds as String: ["Width": Double.nan, "Height": 200]],
    ]
    precondition(visibleSizes(windows, pid: 42).count == 1)
    precondition(visibleSizes(windows, pid: 99).isEmpty)
    print("PASS own synthetic windows: exact PID, positive finite sizes, missing PID rejected")
    exit(0)
}
guard CommandLine.arguments.count == 2, let pid = Int32(CommandLine.arguments[1]), pid > 0 else { exit(64) }
guard let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]] else {
    print("STOP no window server metadata"); exit(1)
}
let sizes = visibleSizes(windows, pid: pid)
for (width, height) in sizes {
    print("CGWINDOW pid=\(pid) width=\(width) height=\(height) onscreen=true")
}
if sizes.isEmpty { print("NO ONSCREEN WINDOW FOR PRIVATE PID \(pid)"); exit(1) }
