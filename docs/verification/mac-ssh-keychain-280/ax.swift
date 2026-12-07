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
let op=args.count>1 ? args[1]:"tree", query=args.count>2 ? args[2]:""
if op=="scroll" {
 guard let e=entries.first(where:{$0.role=="AXGroup" && $0.text.contains(query)}),let pos=attr(e.element,"AXPosition"),let size=attr(e.element,"AXSize") else{exit(2)}
 var point=CGPoint.zero;var extent=CGSize.zero
 AXValueGetValue(pos as! AXValue,.cgPoint,&point);AXValueGetValue(size as! AXValue,.cgSize,&extent)
 let center=CGPoint(x:point.x+extent.width/2,y:point.y+extent.height/2)
 _=AXUIElementSetAttributeValue(app,"AXFrontmost" as CFString,kCFBooleanTrue)
 CGEvent(mouseEventSource:nil,mouseType:.mouseMoved,mouseCursorPosition:center,mouseButton:.left)?.post(tap:.cghidEventTap)
 let event=CGEvent(scrollWheelEvent2Source:nil,units:.line,wheelCount:1,wheel1:-12,wheel2:0,wheel3:0);event?.location=center;event?.post(tap:.cghidEventTap)
 print("SCROLL SENT; verify tree separately");exit(0)
}
if op=="key" {
 let keys:[String:CGKeyCode]=["Tab":48,"Escape":53,"Down":125,"Space":49,"Return":36]
 guard let code=keys[query] else{exit(2)}
 _=AXUIElementSetAttributeValue(app,"AXFrontmost" as CFString,kCFBooleanTrue)
 CGEvent(keyboardEventSource:nil,virtualKey:code,keyDown:true)?.post(tap:.cghidEventTap)
 CGEvent(keyboardEventSource:nil,virtualKey:code,keyDown:false)?.post(tap:.cghidEventTap)
 print("KEY SENT \(query); verify focused element separately")
 exit(0)
}
if op=="focused" {
 if let f=attr(app,"AXFocusedUIElement"),CFGetTypeID(f)==AXUIElementGetTypeID(){let e=f as! AXUIElement;print([string(e,"AXRole"),string(e,"AXTitle"),string(e,"AXDescription"),string(e,"AXValue")].joined(separator:" | "))}
 exit(0)
}
if op=="tree" { for (i,e) in entries.enumerated() where query.isEmpty || e.text.localizedCaseInsensitiveContains(query) {print("\(i) \(String(repeating:" ",count:e.depth))\(e.text)")} }
else {
 let roles=(op=="press" || op=="press-index") ? ["AXButton","AXCheckBox","AXRadioButton","AXPopUpButton","AXMenuButton","AXDisclosureTriangle"]:["AXTextField","AXTextArea","AXSearchField","AXComboBox"]
 let hits:[Entry]
 if op=="press-index",let index=Int(query),entries.indices.contains(index),roles.contains(entries[index].role) {hits=[entries[index]]}else{hits=entries.filter{roles.contains($0.role) && $0.text.contains(query)}}
 guard hits.count==1,let e=hits.first else {fputs("Expected one control, found \(hits.count)\n\(hits.map{$0.text}.joined(separator:"\n"))\n",stderr);exit(2)}
 var status:AXError
 if op=="press" || op=="press-index" {status=AXUIElementPerformAction(e.element,"AXPress" as CFString)}
 else if op=="value" && args.count>3 {status=AXUIElementSetAttributeValue(e.element,"AXValue" as CFString,args[3] as CFString)}
 else if op=="focus" {status=AXUIElementSetAttributeValue(e.element,"AXFocused" as CFString,kCFBooleanTrue)}
 else if op=="type" && args.count>3 {
  _=AXUIElementSetAttributeValue(app,"AXFrontmost" as CFString,kCFBooleanTrue)
  _=AXUIElementPerformAction(window,"AXRaise" as CFString)
  _=AXUIElementSetAttributeValue(e.element,"AXFocused" as CFString,kCFBooleanTrue)
  if let pos=attr(e.element,"AXPosition"),let size=attr(e.element,"AXSize") {
   var point=CGPoint.zero;var extent=CGSize.zero
   if CFGetTypeID(pos)==AXValueGetTypeID() && CFGetTypeID(size)==AXValueGetTypeID() {
    AXValueGetValue(pos as! AXValue,.cgPoint,&point);AXValueGetValue(size as! AXValue,.cgSize,&extent)
    let center=CGPoint(x:point.x+extent.width/2,y:point.y+extent.height/2)
    CGEvent(mouseEventSource:nil,mouseType:.leftMouseDown,mouseCursorPosition:center,mouseButton:.left)?.post(tap:.cghidEventTap)
    CGEvent(mouseEventSource:nil,mouseType:.leftMouseUp,mouseCursorPosition:center,mouseButton:.left)?.post(tap:.cghidEventTap)
   }
  }
  let down=CGEvent(keyboardEventSource:nil,virtualKey:0,keyDown:true),up=CGEvent(keyboardEventSource:nil,virtualKey:0,keyDown:false)
  down?.flags = .maskCommand;up?.flags = .maskCommand;down?.post(tap:.cghidEventTap);up?.post(tap:.cghidEventTap)
  let chars=Array(args[3].utf16)
  for pressed in [true,false] {let event=CGEvent(keyboardEventSource:nil,virtualKey:0,keyDown:pressed);event?.keyboardSetUnicodeString(stringLength:chars.count,unicodeString:chars);event?.post(tap:.cghidEventTap)}
  status = .success
 }
 else {exit(2)}
 print("ACTION \(op) status=\(status.rawValue) \(e.text)")
 if status != .success {exit(3)}
}
