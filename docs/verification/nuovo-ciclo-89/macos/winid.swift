import CoreGraphics
import Foundation
// On-screen normal windows of the given PIDs, largest first: number, size, name.
let pids = Set(CommandLine.arguments.dropFirst().compactMap { Int32($0) })
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
var found: [(Int, Int, String)] = []
for w in list {
    guard let pid = w[kCGWindowOwnerPID as String] as? Int32, pids.contains(pid),
          (w[kCGWindowLayer as String] as? Int) == 0,
          let number = w[kCGWindowNumber as String] as? Int else { continue }
    let b = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
    let width = (b["Width"] as? Double).map { Int($0) } ?? 0
    let height = (b["Height"] as? Double).map { Int($0) } ?? 0
    if width * height < 200 * 150 { continue }
    found.append((number, width * height, "\(width)x\(height) name=\(w[kCGWindowName as String] ?? "")"))
}
for (number, _, rest) in found.sorted(by: { $0.1 > $1.1 }) { print(number, rest) }
