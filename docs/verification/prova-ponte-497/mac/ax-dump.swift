// Prova ponte #497: sola lettura dell'albero di Accessibilità di un processo (ruolo | titolo | descrizione | valore). Arg: pid [filtro]. Solo processi sotto ~/lavori/prova-ponte-497/ (fisso).
import Foundation
import ApplicationServices
import Darwin
let a = Array(CommandLine.arguments.dropFirst())
guard a.count >= 1, let pid = Int32(a[0]), AXIsProcessTrusted() else { exit(77) }
var pbuf = [CChar](repeating: 0, count: 4096)
let plen = proc_pidpath(pid, &pbuf, 4096)
guard plen > 0, String(cString: pbuf).hasPrefix(NSHomeDirectory() + "/lavori/prova-ponte-497/") else { print("RIFIUTO: processo fuori da ~/lavori/prova-ponte-497/"); exit(76) }
let flt = a.count > 1 ? a[1].lowercased() : ""
func attr(_ e: AXUIElement, _ k: String) -> CFTypeRef? { var v: CFTypeRef?; return AXUIElementCopyAttributeValue(e, k as CFString, &v) == .success ? v : nil }
func t(_ e: AXUIElement, _ k: String) -> String { attr(e, k).map { String(describing: $0) } ?? "" }
var n = 0
func walk(_ e: AXUIElement, _ d: Int) {
  n += 1; guard d < 60, n < 20000 else { return }
  let f = [t(e, "AXTitle"), t(e, "AXDescription"), t(e, "AXValue")].filter { !$0.isEmpty }
  let line = "\(d) \(t(e, "AXRole")) | \(f.joined(separator: " | "))"
  if flt.isEmpty || line.lowercased().contains(flt) { print(String(line.prefix(200))) }
  for c in (attr(e, "AXChildren") as? [AXUIElement] ?? []) { walk(c, d + 1) }
}
walk(AXUIElementCreateApplication(pid), 0)
