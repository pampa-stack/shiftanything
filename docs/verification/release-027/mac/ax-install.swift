// Release QA only: one AXPress on the Install button inside the launcher update banner; no keyboard or mouse events.
import Foundation
import ApplicationServices
let args = Array(CommandLine.arguments.dropFirst())
guard args.count == 2, let pid = Int32(args[0]), ["inspect", "install"].contains(args[1]), AXIsProcessTrusted() else { exit(77) }
let app = AXUIElementCreateApplication(pid)
func attr(_ e: AXUIElement, _ k: String) -> CFTypeRef? { var v: CFTypeRef?; return AXUIElementCopyAttributeValue(e, k as CFString, &v) == .success ? v : nil }
func text(_ e: AXUIElement, _ k: String) -> String { attr(e, k).map { String(describing: $0) } ?? "" }
func kids(_ e: AXUIElement) -> [AXUIElement] { attr(e, "AXChildren") as? [AXUIElement] ?? [] }
guard let windows = attr(app, "AXWindows") as? [AXUIElement], windows.count == 1, text(windows[0], "AXTitle") == "Sh*ftAnything" else { exit(78) }
var banners: [AXUIElement] = []
var n = 0
func find(_ e: AXUIElement, _ d: Int) {
  n += 1; guard d < 40, n < 50000 else { return }
  if text(e, "AXRole") == "AXGroup" && text(e, "AXTitle") == "Aggiornamento di Sh*ftAnything" { banners.append(e); return }
  for c in kids(e) { find(c, d + 1) }
}
find(windows[0], 0)
guard banners.count == 1 else { print("BANNERS=\(banners.count)"); exit(79) }
var texts: [String] = []
var buttons: [AXUIElement] = []
func walk(_ e: AXUIElement, _ d: Int) {
  let f = [text(e, "AXTitle"), text(e, "AXDescription"), text(e, "AXValue")]
  print("\(d) \(text(e, "AXRole")) | \(f.joined(separator: " | "))")
  texts += f.filter { !$0.isEmpty }
  if text(e, "AXRole") == "AXButton" && f.contains("Installa") { buttons.append(e) }
  for c in kids(e) { walk(c, d + 1) }
}
walk(banners[0], 0)
if args[1] == "install" {
  guard buttons.count == 1, texts.contains("Aggiornamento Sh*ftAnything 0.27.0"), texts.contains("Versione in uso: 0.26.0"),
        (attr(buttons[0], "AXEnabled") as? Bool) == true else { exit(80) }
  let r = AXUIElementPerformAction(buttons[0], kAXPressAction as CFString)
  print("ONE UPDATER INSTALL ACTION status=\(r.rawValue)")
  guard r == .success else { exit(81) }
}
