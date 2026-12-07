import Foundation
import ApplicationServices
let args=Array(CommandLine.arguments.dropFirst())
guard args.count>=1, let pid=Int32(args[0]), AXIsProcessTrusted() else { fputs("AX not trusted or missing PID; no prompt requested\n",stderr);exit(77) }
let app=AXUIElementCreateApplication(pid)
func attr(_ e:AXUIElement,_ key:String)->CFTypeRef? {var v:CFTypeRef?;return AXUIElementCopyAttributeValue(e,key as CFString,&v) == .success ? v:nil}
func string(_ e:AXUIElement,_ key:String)->String {guard let v=attr(e,key) else{return ""};return String(describing:v)}
func children(_ e:AXUIElement,_ key:String="AXChildren")->[AXUIElement] {attr(e,key) as? [AXUIElement] ?? []}
var windowValue:CFTypeRef?
let windowStatus=AXUIElementCopyAttributeValue(app,"AXWindows" as CFString,&windowValue)
guard let window=(windowValue as? [AXUIElement])?.first else {print("NO WINDOWS AXStatus=\(windowStatus.rawValue) trusted=\(AXIsProcessTrusted())");exit(1)}
struct Entry {let element:AXUIElement;let depth:Int;let role:String;let text:String;let value:String}
var entries:[Entry]=[]
func walk(_ e:AXUIElement,_ depth:Int){if depth>35 || entries.count>=3000{return};let role=string(e,"AXRole");let fields=[role,string(e,"AXTitle"),string(e,"AXDescription"),string(e,"AXValue")];entries.append(Entry(element:e,depth:depth,role:role,text:fields.filter{ !$0.isEmpty }.joined(separator:" | "),value:string(e,"AXValue")));let cs=children(e);for c in cs {walk(c,depth+1)}}
walk(window,0)
// WebKit can expose a modal only through the focused element, leaving AXWebArea children empty.
if let focused=attr(app,"AXFocusedUIElement"),CFGetTypeID(focused)==AXUIElementGetTypeID(), !entries.contains(where: {CFEqual($0.element, focused)}) {
 var cursor=focused as! AXUIElement, branch=focused as! AXUIElement
 for _ in 0..<12 {
  if string(cursor,"AXRole")=="AXWebArea" {break}
  branch=cursor
  guard let parent=attr(cursor,"AXParent"),CFGetTypeID(parent)==AXUIElementGetTypeID() else{break}
  cursor=parent as! AXUIElement
 }
 if !CFEqual(branch,window) {walk(branch,0)}
}
guard args.count < 2 || args[1] == "tree" else { exit(64) }
let query = args.count > 2 ? args[2] : ""
for (index, entry) in entries.enumerated() where query.isEmpty || entry.text.localizedCaseInsensitiveContains(query) {
    print("\(index) \(String(repeating: " ", count: entry.depth))\(entry.text)")
}
