#!/usr/bin/env bash
# Regenerate every packaged app icon of the launcher from the Sh*ftAnything icon, assets/shiftanything/icon.png
# (the Promptica mark supplied by the operator, ATTRIBUTION.md). Nothing here is drawn from the ArtCraft "A" mark: that mark is
# an ArtCraft trademark that docs/brand/LICENSE-brand.txt allows only unmodified and only in ArtCraft Launcher
# itself, so no package we publish may carry an icon made from it (#138). tools/tests/test_icone_marchio.py
# checks the result.
#
# - assets/app-icon/hicolor/<size>/apps/<id>.png and the .ico (Windows exe and MSI): the icon as is.
# - assets/app-icon/artcraft-launcher-1024.png and the .icns (macOS): the icon on Apple's 824/1024 grid,
#   rounded, with a transparent margin.
# - assets/app-icon/hicolor/scalable/apps/<id>.svg: an SVG that carries the 512 px PNG (the Linux packages
#   and their tests expect a scalable entry).
# - assets/app-icon/SOURCE.json: the source and the SHA-256 of every output.
#
# Needs python3 with Pillow (as packaging/macos/dmg/generate.py does) and cargo: the .ico and .icns are packed
# by `cargo xtask ico` / `cargo xtask icns`, so this runs on any OS. The outputs are committed, so packaging
# (and the Rust build, which embeds the .ico on Windows) never needs these tools.
#
#   packaging/icons.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
SOURCE="$ROOT/assets/shiftanything/icon.png"
ID="ai.storyteller.artcraft-launcher"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

command -v python3 >/dev/null || { echo "error: python3 not found" >&2; exit 1; }
python3 -c "import PIL" 2>/dev/null || { echo "error: Pillow not found (pip install pillow)" >&2; exit 1; }

# Plain and macOS renders of every size we need, into $TMP (flat-<size>.png and mac-<size>.png).
python3 - "$SOURCE" "$TMP" <<'PY'
import sys
from PIL import Image, ImageDraw

source, out = sys.argv[1], sys.argv[2]
icon = Image.open(source).convert("RGBA")
if icon.size != (1024, 1024):
    sys.exit(f"error: {source} must be 1024 x 1024, it is {icon.size}")

def flat(size):
    return icon.resize((size, size), Image.LANCZOS)

def mac(size):
    # Apple's icon grid: the artwork is 824 of 1024, with rounded corners (radius 185.4) and a transparent margin.
    scale = 4
    big = 1024 * scale
    inner = 824 * scale
    mask = Image.new("L", (big, big), 0)
    offset = (big - inner) // 2
    ImageDraw.Draw(mask).rounded_rectangle((offset, offset, offset + inner - 1, offset + inner - 1), radius=185.4 * scale, fill=255)
    canvas = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    canvas.paste(icon.resize((inner, inner), Image.LANCZOS), (offset, offset))
    canvas.putalpha(mask)
    return canvas.resize((size, size), Image.LANCZOS)

for size in (16, 20, 24, 32, 40, 48, 64, 128, 256, 512):
    flat(size).save(f"{out}/flat-{size}.png", optimize=True)
for size in (16, 32, 64, 128, 256, 512, 1024):
    mac(size).save(f"{out}/mac-{size}.png", optimize=True)
PY

rm -rf "$DIR/hicolor" "$DIR/artcraft-launcher.svg"
for s in 16 24 32 48 64 128 256 512; do
  mkdir -p "$DIR/hicolor/${s}x${s}/apps"
  cp "$TMP/flat-$s.png" "$DIR/hicolor/${s}x${s}/apps/$ID.png"
done
cp "$TMP/mac-1024.png" "$DIR/artcraft-launcher-1024.png"

# Linux scalable entry: the 512 px PNG inside an SVG.
mkdir -p "$DIR/hicolor/scalable/apps"
python3 - "$TMP/flat-512.png" "$DIR/hicolor/scalable/apps/$ID.svg" <<'PY'
import base64, sys
png = base64.b64encode(open(sys.argv[1], "rb").read()).decode()
open(sys.argv[2], "w", encoding="utf-8").write(
    '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="512" height="512" viewBox="0 0 512 512">\n'
    f'<image width="512" height="512" xlink:href="data:image/png;base64,{png}"/>\n</svg>\n')
PY

# Windows .ico.
ICO_PNGS=()
for s in 16 20 24 32 40 48 64 128 256; do ICO_PNGS+=("$TMP/flat-$s.png"); done
(cd "$ROOT" && cargo run -q -p xtask -- ico "$DIR/artcraft-launcher.ico" "${ICO_PNGS[@]}")

# macOS .icns.
ICNS_PNGS=()
for s in 16 32 64 128 256 512 1024; do ICNS_PNGS+=("$TMP/mac-$s.png"); done
(cd "$ROOT" && cargo run -q -p xtask -- icns "$DIR/artcraft-launcher.icns" "${ICNS_PNGS[@]}")

# SOURCE.json: what the icons come from and the SHA-256 of each file, for tools/tests/test_icone_marchio.py.
python3 - "$ROOT" <<'PY'
import hashlib, json, pathlib, sys

root = pathlib.Path(sys.argv[1])
directory = root / "assets/app-icon"
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
files = {str(p.relative_to(root)): sha(p) for p in sorted(directory.rglob("*")) if p.is_file() and p.suffix in {".png", ".svg", ".ico", ".icns"}}
manifest = {
    "source": "assets/shiftanything/icon.png",
    "source_sha256": sha(root / "assets/shiftanything/icon.png"),
    "files": files,
}
(directory / "SOURCE.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
PY
echo "icons written to $DIR"
