// The on-screen windows of the given process ids: owner, pid, layer and size, no pixels and no
// title (the window list needs no screen-recording permission for these). run.sh uses it to see
// whether a system prompt is on screen. Build: swiftc -O winlist.swift -o <proof root>/winlist
import CoreGraphics

let pids = Set(CommandLine.arguments.dropFirst().compactMap { Int($0) })
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
for window in list {
    let pid = window[kCGWindowOwnerPID as String] as? Int ?? 0
    guard pids.contains(pid) else { continue }
    let owner = window[kCGWindowOwnerName as String] as? String ?? ""
    let layer = window[kCGWindowLayer as String] as? Int ?? 0
    let bounds = window[kCGWindowBounds as String] as? [String: Any] ?? [:]
    print("WINDOW owner=\(owner) pid=\(pid) layer=\(layer) w=\(bounds["Width"] ?? 0) h=\(bounds["Height"] ?? 0)")
}
