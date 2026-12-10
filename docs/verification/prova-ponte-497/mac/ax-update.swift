// Prova ponte #497 only: one AXPress on the Install button of the launcher update banner.
// Args: pid inspect|install available current. Acts only on a process whose binary is under ~/lavori/prova-ponte-497/ (fixed, not an argument).
import Foundation
import ApplicationServices
import Darwin
let args = Array(CommandLine.arguments.dropFirst())
guard args.count == 4, let pid = Int32(args[0]), ["inspect", "install"].contains(args[1]), AXIsProcessTrusted() else { exit(77) }
var pbuf = [CChar](repeating: 0, count: 4096)
let plen = proc_pidpath(pid, &pbuf, 4096)
let ppath = String(cString: pbuf)
let provaDir = NSHomeDirectory() + "/lavori/prova-ponte-497/"
guard plen > 0, ppath.hasPrefix(provaDir) else { print("RIFIUTO: il processo \(pid) non sta sotto ~/lavori/prova-ponte-497/: \(ppath)"); exit(76) }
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
  guard buttons.count == 1, texts.contains("Aggiornamento Sh*ftAnything \(args[2])"), texts.contains("Versione in uso: \(args[3])"),
        (attr(buttons[0], "AXEnabled") as? Bool) == true else { exit(80) }
  let r = AXUIElementPerformAction(buttons[0], kAXPressAction as CFString)
  print("ONE UPDATER INSTALL ACTION status=\(r.rawValue)")
  guard r == .success else { exit(81) }
}
