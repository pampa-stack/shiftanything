import CoreGraphics
import Foundation
// Every window the window server holds for the given PIDs: number, layer, on screen, alpha, bounds, name.
let pids = Set(CommandLine.arguments.dropFirst().compactMap { Int32($0) })
let list = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
for w in list {
    guard let pid = w[kCGWindowOwnerPID as String] as? Int32, pids.contains(pid) else { continue }
    let b = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
    print(pid, w[kCGWindowNumber as String] ?? "-", "layer=\(w[kCGWindowLayer as String] ?? "-")",
          "onscreen=\(w[kCGWindowIsOnscreen as String] ?? false)", "alpha=\(w[kCGWindowAlpha as String] ?? "-")",
          "\(b["Width"] ?? 0)x\(b["Height"] ?? 0)", "name=\(w[kCGWindowName as String] ?? "")")
}
