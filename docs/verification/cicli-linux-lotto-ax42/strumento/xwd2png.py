"""Convert a 24- or 32-bit-depth ZPixmap XWD screen dump (as written by `xwd -root`) to PNG."""
import struct
import sys

from PIL import Image

src, dst = sys.argv[1], sys.argv[2]
data = open(src, "rb").read()
fields = struct.unpack(">25I", data[:100])
header_size, version, pixmap_format, depth, width, height = fields[:6]
byte_order, bits_per_pixel, bytes_per_line = fields[7], fields[11], fields[12]
ncolors = fields[19]
if version != 7 or pixmap_format != 2 or (depth, bits_per_pixel) not in ((24, 24), (24, 32), (32, 32)):
    sys.exit(f"unsupported XWD: version={version} format={pixmap_format} depth={depth} bpp={bits_per_pixel}")
pixels = data[header_size + ncolors * 12 :]
little = byte_order == 0
mode = {(32, True): "BGRX", (32, False): "XRGB", (24, True): "BGR", (24, False): "RGB"}[(bits_per_pixel, little)]
Image.frombuffer("RGB", (width, height), pixels, "raw", mode, bytes_per_line, 1).save(dst)
