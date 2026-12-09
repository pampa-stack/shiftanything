import ctypes, sys, time
x = ctypes.CDLL("libX11.so.6"); t = ctypes.CDLL("libXtst.so.6")
x.XOpenDisplay.restype = ctypes.c_void_p
d = x.XOpenDisplay(None)
px, py = int(sys.argv[1]), int(sys.argv[2])
t.XTestFakeMotionEvent(ctypes.c_void_p(d), 0, px, py, 0); x.XFlush(ctypes.c_void_p(d)); time.sleep(0.3)
t.XTestFakeButtonEvent(ctypes.c_void_p(d), 1, 1, 0); t.XTestFakeButtonEvent(ctypes.c_void_p(d), 1, 0, 0); x.XFlush(ctypes.c_void_p(d))
