"""Crops a PNG made by qmpshot-ax42.py to a rectangle, for an app whose window is a transparent full-screen overlay with one
visible piece of its own interface (Capptivo's recording bar): crop-rect.py <png> <left> <top> <right> <bottom>."""
import struct, sys, zlib
path = sys.argv[1]; l, t, r, b = map(int, sys.argv[2:6])
data = open(path, 'rb').read()
assert data[:8] == b'\x89PNG\r\n\x1a\n'
pos, idat, ihdr = 8, b'', None
while pos < len(data):
    n, k = struct.unpack('>I4s', data[pos:pos + 8]); body = data[pos + 8:pos + 8 + n]; pos += 12 + n
    if k == b'IHDR': ihdr = body
    elif k == b'IDAT': idat += body
w, h, depth, ctype, _, _, inter = struct.unpack('>IIBBBBB', ihdr)
assert (depth, ctype, inter) == (8, 2, 0), 'only the PNGs of qmpshot-ax42.py'
raw = zlib.decompress(idat); stride = 1 + w * 3
assert all(raw[y * stride] == 0 for y in range(h)), 'rows must be unfiltered'
l, t, r, b = max(0, l), max(0, t), min(w, r), min(h, b)
rows = b''.join(b'\x00' + raw[y * stride + 1 + l * 3:y * stride + 1 + r * 3] for y in range(t, b))
def chunk(k, d): return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d) & 0xffffffff)
open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', r - l, b - t, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows, 9)) + chunk(b'IEND', b''))
print(f'{path}: {w}x{h} -> {r - l}x{b - t}')
