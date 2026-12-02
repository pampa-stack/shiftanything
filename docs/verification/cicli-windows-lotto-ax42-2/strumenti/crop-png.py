"""Crops the rows below `bottom` off a PNG made by qmpshot-ax42.py (8-bit RGB, no interlace), for windows taller
than the screen's work area whose capture would otherwise include the taskbar: crop-png.py <png> <bottom>."""
import struct, sys, zlib
path, bottom = sys.argv[1], int(sys.argv[2])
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
keep = min(bottom, h)
def chunk(k, d): return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d) & 0xffffffff)
out = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, keep, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw[:keep * stride], 9)) + chunk(b'IEND', b'')
open(path, 'wb').write(out); print(f'{path}: {w}x{h} -> {w}x{keep}')
