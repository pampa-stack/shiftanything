// Sola lettura: elenco delle finestre a schermo (CGWindowListCopyWindowInfo) con proprietario e livello.
import CoreGraphics
let ws = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
for w in ws { let o = w["kCGWindowOwnerName"] as? String ?? ""; let n = w["kCGWindowName"] as? String ?? ""; let l = w["kCGWindowLayer"] as? Int ?? -1
  if l > 0 && !["Window Server","Dock","SystemUIServer","Control Center","Notification Center"].contains(o) || o == "UserNotificationCenter" || o.contains("Authoriz") || o.contains("SecurityAgent") || o.hasPrefix("Sh") { print("\(o) | \(n) | layer \(l)") } }
