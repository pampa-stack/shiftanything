#!/usr/bin/env python3
"""Write assets/nightly-icons/artcraft-launcher.png: the Pre-Release icon of the launcher itself (#151).

The deep navy backplate the other nightly icons use (#1c243c, rounded square) behind the Sh*ftAnything icon
(assets/shiftanything/icon.png) as a rounded badge. Nothing from the ArtCraft brand folder is read.

    pip install 'pillow>=12'
    python3 packaging/nightly-launcher-icon.py
"""

import os

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SIZE = 256
SCALE = 4  # draw big, shrink once: smooth corners
BACKPLATE = (28, 36, 60)  # #1c243c
PLATE_RADIUS = 56
BADGE = 168
BADGE_RADIUS = 32


def rounded_mask(size, radius):
    big = Image.new("L", (size * SCALE, size * SCALE), 0)
    ImageDraw.Draw(big).rounded_rectangle((0, 0, size * SCALE - 1, size * SCALE - 1), radius=radius * SCALE, fill=255)
    return big.resize((size, size), Image.Resampling.LANCZOS)


def main():
    plate = Image.new("RGBA", (SIZE, SIZE), BACKPLATE + (255,))
    plate.putalpha(rounded_mask(SIZE, PLATE_RADIUS))
    with Image.open(os.path.join(ROOT, "assets/shiftanything/icon.png")) as source:
        badge = source.convert("RGB").resize((BADGE, BADGE), Image.Resampling.LANCZOS)
    offset = (SIZE - BADGE) // 2
    plate.paste(badge, (offset, offset), rounded_mask(BADGE, BADGE_RADIUS))
    plate.save(os.path.join(ROOT, "assets/nightly-icons/artcraft-launcher.png"), optimize=True)


if __name__ == "__main__":
    main()
