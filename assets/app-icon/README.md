# Launcher app icon

The app icon of every package is the **Sh*ftAnything icon**, [`assets/shiftanything/icon.png`](../shiftanything/icon.png)
(the Promptica mark supplied by the operator, recorded in `ATTRIBUTION.md`). It is **not** the ArtCraft "A" mark: that mark is an
ArtCraft trademark and [`docs/brand/LICENSE-brand.txt`](../../docs/brand/LICENSE-brand.txt) does not let a
modified version of the launcher carry it (#138).

## Files

- `artcraft-launcher-1024.png`: 1024 px render on Apple's icon grid (artwork 824 px, rounded corners,
  transparent margin).
- `artcraft-launcher.icns`: macOS bundle icon (`CFBundleIconFile`), made from the same grid renders.
- `artcraft-launcher.ico`: Windows icon, 16–256 px, embedded in the `.exe` by
  `apps/artcraft-launcher/build.rs` and used by the MSI.
- `hicolor/<size>/apps/ai.storyteller.artcraft-launcher.png` (16–512) and
  `hicolor/scalable/apps/ai.storyteller.artcraft-launcher.svg` (the 512 px PNG inside an SVG): Linux icon theme.
  File names and the id keep the `artcraft-launcher` form because desktop files, Flatpak, the MSI and pinned
  shortcuts refer to them; renaming is a separate change.
- `SOURCE.json`: the source and the SHA-256 of every file here.

## Regenerate

Run `packaging/icons.sh` on any OS (python3 with Pillow, and cargo for `cargo xtask ico` / `icns`). Never edit these
files by hand. `python3 -m unittest discover -s tools/tests -p test_icone_marchio.py` checks that the files match
`SOURCE.json`, that none is a rendering of the ArtCraft mark (`tools/icone-artcraft-vietate.json`) and that the
packages name only our icon files.
