"""One QMP screendump of the Windows VM, cropped to a window: qmpshot-ax42.py <vm-root> <out.png> <job output>.
The job output's last `WINDOW L T R B title` line gives the bounds; without one nothing is written."""
import json, os, socket, struct, sys, time, zlib
root, out, job = sys.argv[1:]
lines = [l.split() for l in open(job, encoding='utf-8', errors='replace') if l.startswith('WINDOW ')]
if not lines:
    print('NO_WINDOW: no capture'); sys.exit(0)
l, t, r, b = map(int, lines[-1][1:5])
ppm = os.path.join(root, 'run', 'sax42-shot.ppm')
s = socket.socket(socket.AF_UNIX); s.connect(os.path.join(root, 'run', 'control.qmp')); f = s.makefile('rw')
def cmd(c, **a):
    f.write(json.dumps({'execute': c, 'arguments': a} if a else {'execute': c}) + '\n'); f.flush()
    while True:
        x = json.loads(f.readline())
        if 'return' in x or 'error' in x: return x
json.loads(f.readline()); cmd('qmp_capabilities'); print(cmd('screendump', filename=ppm))
time.sleep(1)
data = open(ppm, 'rb').read(); os.remove(ppm)
parts = data.split(b'\n', 3); w, h = map(int, parts[1].split()); px = parts[3]
l, t, r, b = max(0, l), max(0, t), min(w, r), min(h, b)
# A window taller than the work area is drawn under the taskbar: leave the taskbar's 48 rows out (not for a full-screen window).
if t >= 0 and b > h - 48:
    b = h - 48
if r - l < 50 or b - t < 50:
    print(f'WINDOW_TOO_SMALL {l} {t} {r} {b}'); sys.exit(1)
raw = b''.join(b'\x00' + px[(y * w + l) * 3:(y * w + r) * 3] for y in range(t, b))
def chunk(k, d): return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d) & 0xffffffff)
open(out, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', r - l, b - t, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))
print(f'SCREEN {w}x{h} CROP {l} {t} {r} {b} PNG {r - l}x{b - t} {out}')
