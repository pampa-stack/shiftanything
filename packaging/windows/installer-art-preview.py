#!/usr/bin/env python3
"""Draw a preview of the MSI wizard's art without Windows (#151).

`New-InstallerArt` in package.ps1 draws the real bitmaps with System.Drawing, which exists only on Windows. This script
repeats its geometry and colours with Pillow so the art can be looked at, and checked, on any OS. It is a preview, not
the build's own output: the glyphs are Pillow's, not GDI+'s, so the text can sit a pixel or two differently. When you
change the layout in package.ps1, change it here too.

    pip install 'pillow>=12'
    python3 packaging/windows/installer-art-preview.py OUTPUT_DIRECTORY    # installer-banner.png, installer-dialog.png
"""

import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
INK = (0x12, 0x13, 0x16)
ACCENT = (0x2D, 0x81, 0xFF)
MUTED = (242, 241, 238, 153)  # ARGB in package.ps1: alpha 153 of this colour over the ink panel
LINE = (242, 241, 238, 38)
# The Craft App Suite, in the launcher's order: the same list as package.ps1.
APPS = ("photocraft", "vectorcraft", "filmcraft", "lightcraft", "pdfcraft", "effectcraft", "anicraft", "designcraft", "figcraft",
        "wordcraft", "soundcraft", "deckcraft", "cadcraft", "gridcraft", "craft-anything", "texturecraft", "materialcraft")


def over(colour, background):
    r, g, b, a = colour
    return tuple(round((c * a + k * (255 - a)) / 255) for c, k in zip((r, g, b), background))


def image(path, size):
    with Image.open(os.path.join(ROOT, path)) as source:
        return source.convert("RGBA").resize(size, Image.Resampling.LANCZOS)


def paste(canvas, picture, position):
    canvas.paste(picture, position, picture)


def banner(mark):
    canvas = Image.new("RGB", (493, 58), "white")
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((405, 0, 492, 57), fill=INK)
    draw.rectangle((405, 0, 406, 57), fill=ACCENT)
    paste(canvas, mark(36), (431, 11))
    return canvas


def dialog(mark):
    canvas = Image.new("RGB", (493, 312), "white")
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((0, 0, 163, 311), fill=INK)
    draw.rectangle((162, 0, 163, 311), fill=ACCENT)
    paste(canvas, mark(44), (16, 18))
    font_path = os.path.join(ROOT, "assets/fonts/GeistMono-Variable.ttf")
    draw.text((22, 72), "Sh*ftAnything", font=ImageFont.truetype(font_path, 14), fill="white")
    label = ImageFont.truetype(font_path, 9)
    x = 22.0
    for letter in "LAUNCHER":  # 0.15 em of spacing, like the site's labels
        draw.text((x, 94), letter, font=label, fill=over(MUTED, INK))
        x += draw.textlength(letter, font=label) + 1.35
    line = over(LINE, INK)
    left, top, cell, columns = 22, 118, 30, 4
    for index, app in enumerate(APPS):
        cx, cy = left + index % columns * cell, top + index // columns * cell
        draw.rectangle((cx, cy, cx + cell, cy + cell), outline=line)
        paste(canvas, image(f"assets/app-icons/{app}.png", (cell - 10, cell - 10)), (cx + 5, cy + 5))
    return canvas


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    icon = "assets/app-icon/hicolor/256x256/apps/ai.storyteller.artcraft-launcher.png"
    mark = lambda side: image(icon, (side, side))
    banner(mark).save(os.path.join(out, "installer-banner.png"))
    dialog(mark).save(os.path.join(out, "installer-dialog.png"))


if __name__ == "__main__":
    main()
