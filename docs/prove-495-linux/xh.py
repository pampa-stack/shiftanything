#!/usr/bin/env python3
"""Helper X11 minimo (ctypes): cattura della sola finestra dell'app (PNG) e clic XTest. Uso: xh.py shot out.png | click x y | tree"""
import ctypes, ctypes.util, sys
from PIL import Image
X=ctypes.CDLL(ctypes.util.find_library('X11')); T=ctypes.CDLL(ctypes.util.find_library('Xtst'))
X.XOpenDisplay.restype=ctypes.c_void_p
X.XDefaultRootWindow.restype=ctypes.c_ulong
X.XGetImage.restype=ctypes.c_void_p
d=X.XOpenDisplay(None)
if not d: sys.exit("no display")
root=X.XDefaultRootWindow(ctypes.c_void_p(d))
class Attr(ctypes.Structure):
    _fields_=[("x",ctypes.c_int),("y",ctypes.c_int),("width",ctypes.c_int),("height",ctypes.c_int),("border",ctypes.c_int),("depth",ctypes.c_int),("visual",ctypes.c_void_p),("root",ctypes.c_ulong),("cls",ctypes.c_int),("bg",ctypes.c_int),("wg",ctypes.c_int),("bs",ctypes.c_int),("bp",ctypes.c_ulong),("bpx",ctypes.c_ulong),("su",ctypes.c_int),("cmap",ctypes.c_ulong),("mi",ctypes.c_int),("map_state",ctypes.c_int),("allm",ctypes.c_long),("yourm",ctypes.c_long),("dnp",ctypes.c_long),("ovr",ctypes.c_int),("scr",ctypes.c_void_p)]
def wins():
    r=ctypes.c_ulong(); p=ctypes.c_ulong(); ch=ctypes.POINTER(ctypes.c_ulong)(); n=ctypes.c_uint()
    X.XQueryTree(ctypes.c_void_p(d),ctypes.c_ulong(root),ctypes.byref(r),ctypes.byref(p),ctypes.byref(ch),ctypes.byref(n))
    out=[]
    for i in range(n.value):
        a=Attr(); X.XGetWindowAttributes(ctypes.c_void_p(d),ctypes.c_ulong(ch[i]),ctypes.byref(a))
        if a.map_state==2 and a.width>200: out.append((ch[i],a.x,a.y,a.width,a.height))
    return out
def shot(path):
    w=max(wins(),key=lambda t:t[3]*t[4]) if wins() else None
    if not w: sys.exit("nessuna finestra")
    wid,x,y,W,H=w
    img=X.XGetImage(ctypes.c_void_p(d),ctypes.c_ulong(root),x,y,W,H,ctypes.c_ulong(0xffffffff),2)
    # XImage: width,height,xoffset,format,data
    class XI(ctypes.Structure): _fields_=[("width",ctypes.c_int),("height",ctypes.c_int),("xoffset",ctypes.c_int),("format",ctypes.c_int),("data",ctypes.c_void_p),("bo",ctypes.c_int),("bu",ctypes.c_int),("bbo",ctypes.c_int),("bp",ctypes.c_int),("depth",ctypes.c_int),("bpl",ctypes.c_int),("bpp",ctypes.c_int)]
    xi=ctypes.cast(img,ctypes.POINTER(XI)).contents
    raw=ctypes.string_at(xi.data,xi.bpl*H)
    Image.frombuffer("RGB",(W,H),raw,"raw","BGRX",xi.bpl,1).save(path); print("finestra",W,"x",H,"->",path)
def click(x,y):
    X.XWarpPointer(ctypes.c_void_p(d),0,ctypes.c_ulong(root),0,0,0,0,x,y); X.XFlush(ctypes.c_void_p(d))
    T.XTestFakeButtonEvent(ctypes.c_void_p(d),1,1,0); T.XTestFakeButtonEvent(ctypes.c_void_p(d),1,0,0); X.XFlush(ctypes.c_void_p(d))
c=sys.argv[1]
if c=="shot": shot(sys.argv[2])
elif c=="click": click(int(sys.argv[2]),int(sys.argv[3]))
elif c=="tree": print(wins())
