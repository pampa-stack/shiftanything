"""Save one QMP screendump of the Windows VM as PNG: qmpshot.py <vm-root> <name> <out.png>."""
import json, socket, sys, struct, zlib, time, os
root, name, out = sys.argv[1:]
ppm = os.path.join(root, 'run', name + '.ppm')
s = socket.socket(socket.AF_UNIX); s.connect(os.path.join(root, 'run', 'control.qmp')); f = s.makefile('rw')
def cmd(c, **a):
    f.write(json.dumps({'execute': c, 'arguments': a} if a else {'execute': c}) + '\n'); f.flush()
    while True:
        r = json.loads(f.readline())
        if 'return' in r or 'error' in r: return r
json.loads(f.readline()); print(cmd('qmp_capabilities'))
print(cmd('screendump', filename=ppm))
time.sleep(1)
data = open(ppm, 'rb').read(); os.remove(ppm)
parts = data.split(b'\n', 3); w, h = map(int, parts[1].split()); px = parts[3]
raw = b''.join(b'\x00' + px[y*w*3:(y+1)*w*3] for y in range(h))
def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
open(out, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))
print('PNG', w, h, out)
