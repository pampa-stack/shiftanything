# Attribution

Every non-code asset in this repository, with its author, source and license. ArtCraft
Launcher's own code and original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)). When you add an asset, add a row here
in the same change; third-party assets must be permissively licensed and keep their license file
next to them.

## Bundled in the app

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/` (all files) | Launcher app icon of the packages: the Sh*ftAnything icon (`assets/shiftanything/icon.png`) resized, rounded for the macOS grid and packed into `.ico` / `.icns` | Promptica Sh*ftAnything mark, supplied by the operator (see the `assets/shiftanything/icon.png` paragraph below) | Rendered by `packaging/icons.sh` from `assets/shiftanything/icon.png`; each file's SHA-256 is in [`assets/app-icon/SOURCE.json`](assets/app-icon/SOURCE.json) and `tools/tests/test_icone_marchio.py` checks it. Replaces the ArtCraft "A" mark renders (#138); see [`assets/app-icon/README.md`](assets/app-icon/README.md) | MIT OR Apache-2.0, like the code (#206; see [`assets/shiftanything/LICENSE`](assets/shiftanything/LICENSE)); these files are renders of it. Not the ArtCraft trademark. |
| `packaging/macos/dmg/` (all files) | macOS DMG window background and layout | ArtCraft Launcher contributors, with the Sh*ftAnything icon | Original work, see [`packaging/macos/dmg/README.md`](packaging/macos/dmg/README.md); the badge is `assets/shiftanything/icon.png`, linked from `background.svg` and rendered into `background.tiff` (since #151 no ArtCraft mark) | MIT OR Apache-2.0, like the code; the icon keeps the terms of `assets/shiftanything/icon.png` (see the Sh*ftAnything fork section). The TIFF carries LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `assets/social/linkedin.svg` | LinkedIn logo, linking to ArtCraft's company page | Fonticons, Inc. ([Font Awesome Free](https://fontawesome.com) 6.7.2) | Font Awesome Free `svgs/brands/linkedin.svg`; white fill and a square view box, see [`assets/social/README.md`](assets/social/README.md) | CC BY 4.0. The logo is a trademark of LinkedIn Corporation. |
| `assets/social/x.svg`, `youtube.svg`, `tiktok.svg`, `instagram.svg`, `discord.svg` | X, YouTube, TikTok, Instagram and Discord logos, linking to ArtCraft's accounts | [Simple Icons](https://simpleicons.org/) contributors | Simple Icons, `fill` set to white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0. The logos are trademarks of X Corp., Google LLC, TikTok / ByteDance, Meta Platforms, Inc. and Discord Inc. |
| `assets/social/github.svg`, `assets/social/globe.svg` | GitHub logo (linking to ArtCraft's GitHub) and a globe (linking to ArtCraft's website) | [Simple Icons](https://simpleicons.org/) contributors; [Lucide](https://lucide.dev) contributors | Simple Icons `github.svg` and Lucide `globe.svg` (lucide-static 0.468.0), white for tinting; see [`assets/social/README.md`](assets/social/README.md) | CC0 1.0 (GitHub logo; a trademark of GitHub, Inc.); ISC (globe) |
| `assets/ui-icons/settings.svg`, `assets/ui-icons/bell.svg` | Settings gear and announcements bell in the window header | [Lucide](https://lucide.dev) contributors (portions from Feather, Cole Bemis) | Lucide `settings.svg` and `bell.svg` (lucide-static 0.468.0), white for tinting; see [`assets/ui-icons/README.md`](assets/ui-icons/README.md) | ISC (portions MIT) |
| (not bundled) the pictures on each app's details page | Screenshots of the Craft Apps, fetched when a page is opened and kept in the launcher's cache folder | The apps' contributors | [storytold/craft-launcher-assets](https://github.com/storytold/craft-launcher-assets), pinned to a tag (`SCREENSHOTS_REV` in `crates/core/src/details.rs`); each picture's source and license are listed in that repository's `ATTRIBUTION.md` | Each app's own license for the interface (MIT OR Apache-2.0); the work shown in them is public domain or made in the app, as that file says |
| `docs/brand/artcraft-logo.svg`, `artcraft-logo-white.svg` | ArtCraft wordmark, kept in `docs/brand/` as supplied; nothing draws it since #151 | ArtCraft Team | Supplied brand files, unmodified (same as PhotoCraft's `docs/brand/`) | **Not open source; not MIT or Apache-2.0.** ArtCraft trademark, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| `docs/brand/artcraft-mark-64.png`, `artcraft-mark-black-44.png` | ArtCraft "A" mark, kept in `docs/brand/` as supplied; no package uses it as an icon since #138 (the tray uses `assets/shiftanything/icon.png`) | ArtCraft Team | Rendered unmodified from `docs/brand/artcraft-mark.svg` and `artcraft-mark-black.svg` by the old `packaging/icons.sh` | **Not open source; not MIT or Apache-2.0.** ArtCraft trademark, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| `assets/fonts/Inter-Variable.ttf` | Inter 4.001, variable (body text) | The Inter Project Authors (Rasmus Andersson) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/inter> (`Inter[opsz,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt) |
| `assets/fonts/Archivo-Variable.ttf` | Archivo 2.001, variable (headings and app names) | The Archivo Project Authors (Omnibus-Type) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/archivo> (`Archivo[wdth,wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-Archivo.txt`](assets/fonts/OFL-Archivo.txt) |
| `assets/fonts/GeistMono-Variable.ttf` | Geist Mono 1.701, variable (labels and buttons) | The Geist Project Authors (Vercel) | Google Fonts, <https://github.com/google/fonts/tree/main/ofl/geistmono> (`GeistMono[wght].ttf`, renamed) | SIL OFL 1.1, [`assets/fonts/OFL-GeistMono.txt`](assets/fonts/OFL-GeistMono.txt) |
| (dependency) `epaint_default_fonts/fonts/NotoEmoji-Regular.ttf` | Noto Emoji Regular, monochrome emoji fallback for arbitrary release-note, feed and alert text | The Noto Project Authors (Google) | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts> | SIL OFL 1.1, `epaint_default_fonts/fonts/OFL.txt`; see also the dependency `README` and egui `README.md` |
| (dependency) `epaint_default_fonts/fonts/emoji-icon-font.ttf` | emoji-icon-font, monochrome symbol/emoji fallback | John Slegers | Bundled transitively by `egui 0.37`'s `monochrome_emoji_fonts` feature from `epaint_default_fonts`; <https://github.com/jslegers/emoji-icon-font> | MIT, Copyright (c) 2014 John Slegers, `epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt` |
| (dependency) `epaint_default_fonts/fonts/egui-icons.ttf` | egui-icons, five-glyph subset of emoji-icon-font | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts); included by default_fonts independently of monochrome_emoji_fonts | MIT, Copyright (c) 2014 John Slegers; full upstream text in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Ubuntu-Light.ttf` | Ubuntu Light, default font fallback | Canonical Ltd. | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | Ubuntu Font Licence 1.0; full upstream text and copyright in `NOTICE` |
| (dependency) `epaint_default_fonts/fonts/Hack-Regular.ttf` | Hack Regular, default monospace fallback | Source Foundry Authors; Bitstream Inc.; DejaVu contributors | [Pinned egui source](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | MIT and Bitstream Vera License; DejaVu work public domain; full upstream notices in `NOTICE` |

### Craft App Suite icons

The launcher shows each Craft app with that app's own icon. They are copied unmodified from each
app's repository; their designs belong to the ArtCraft Team and each app's contributors and are
licensed like those apps. Refresh them from the source path, never redraw them.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icons/artcraft.png` | ArtCraft Studio app icon, 128 px | ArtCraft Team and the ArtCraft contributors | [`storytold/artcraft`](https://github.com/storytold/artcraft) `crates/desktop/artcraft/icons/128x128.png`, copied unmodified | MIT OR Apache-2.0 (ArtCraft's [`LICENSE-MIT`](https://github.com/storytold/artcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/artcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/photocraft.png` | PhotoCraft app icon (nine-tailed kitsune), 128 px | ArtCraft Team and the PhotoCraft contributors | [`storytold/photocraft`](https://github.com/storytold/photocraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.photocraft.png`, copied unmodified | MIT OR Apache-2.0 (PhotoCraft's [`LICENSE-MIT`](https://github.com/storytold/photocraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/photocraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/lightcraft.png` | LightCraft app icon (lynx), 128 px | ArtCraft Team and the LightCraft contributors | [`storytold/lightcraft`](https://github.com/storytold/lightcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.lightcraft.png`, copied unmodified | MIT OR Apache-2.0 (LightCraft's [`LICENSE-MIT`](https://github.com/storytold/lightcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/lightcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/filmcraft.png` | FilmCraft app icon (owl with ear tufts), 128 px | ArtCraft Team and the FilmCraft contributors | [`storytold/filmcraft`](https://github.com/storytold/filmcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.filmcraft.png`, copied unmodified | MIT OR Apache-2.0 (FilmCraft's [`LICENSE-MIT`](https://github.com/storytold/filmcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/filmcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/designcraft.png` | DesignCraft app icon (cat in a polka-dot scarf), 128 px | ArtCraft Team and the DesignCraft contributors | [`storytold/designcraft`](https://github.com/storytold/designcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.designcraft.png`, copied unmodified | MIT OR Apache-2.0 (DesignCraft's [`LICENSE-MIT`](https://github.com/storytold/designcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/designcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/vectorcraft.png` | VectorCraft app icon (dragon), 128 px | ArtCraft Team and the VectorCraft contributors | [`storytold/vectorcraft`](https://github.com/storytold/vectorcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.vectorcraft.png`, copied unmodified | MIT OR Apache-2.0 (VectorCraft's [`LICENSE-MIT`](https://github.com/storytold/vectorcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/vectorcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/pdfcraft.png` | PdfCraft app icon (lion), 128 px | ArtCraft Team and the PdfCraft contributors | [`storytold/pdfcraft`](https://github.com/storytold/pdfcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.pdfcraft.png`, copied unmodified | MIT OR Apache-2.0 (PdfCraft's [`LICENSE-MIT`](https://github.com/storytold/pdfcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/pdfcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/effectcraft.png` | EffectCraft app icon (unicorn), 128 px | ArtCraft Team and the EffectCraft contributors | [`storytold/effectcraft`](https://github.com/storytold/effectcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.effectcraft.png`, copied unmodified | MIT OR Apache-2.0 (EffectCraft's [`LICENSE-MIT`](https://github.com/storytold/effectcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/effectcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/wordcraft.png` | WordCraft app icon (placeholder icon), 128 px | ArtCraft Team and the WordCraft contributors | [`storytold/wordcraft`](https://github.com/storytold/wordcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.wordcraft.png`, copied unmodified | MIT OR Apache-2.0 (WordCraft's [`LICENSE-MIT`](https://github.com/storytold/wordcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/wordcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/deckcraft.png` | DeckCraft app icon (placeholder icon (presentation board)), 128 px | ArtCraft Team and the DeckCraft contributors | [`storytold/deckcraft`](https://github.com/storytold/deckcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.deckcraft.png`, copied unmodified | MIT OR Apache-2.0 (DeckCraft's [`LICENSE-MIT`](https://github.com/storytold/deckcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/deckcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/gridcraft.png` | GridCraft app icon (app icon), 128 px | ArtCraft Team and the GridCraft contributors | [`storytold/gridcraft`](https://github.com/storytold/gridcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.gridcraft.png`, copied unmodified | MIT OR Apache-2.0 (GridCraft's [`LICENSE-MIT`](https://github.com/storytold/gridcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/gridcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/cadcraft.png` | CADCraft app icon (app icon), 128 px | ArtCraft Team and the CADCraft contributors | [`storytold/cadcraft`](https://github.com/storytold/cadcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.cadcraft.png`, copied unmodified | MIT OR Apache-2.0 (CADCraft's [`LICENSE-MIT`](https://github.com/storytold/cadcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/cadcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/solidcraft.png` | SolidCraft app icon (app icon), 128 px | Tangency Labs and the SolidCraft contributors | [`tangency-labs/solidcraft`](https://github.com/tangency-labs/solidcraft) `assets/icons/app/linux/exports/hicolor/128x128/apps/io.tangencylabs.solidcraft.png`, copied unmodified | MIT OR Apache-2.0, [`assets/app-icons/LICENSE-MIT-SolidCraft.txt`](assets/app-icons/LICENSE-MIT-SolidCraft.txt), [`assets/app-icons/LICENSE-APACHE-SolidCraft.txt`](assets/app-icons/LICENSE-APACHE-SolidCraft.txt) |
| `assets/app-icons/mailcraft.png` | MailCraft app icon (app icon), 128 px | UCS Care Group and the MailCraft contributors | [`UCS-Care-Group/mailcraft`](https://github.com/UCS-Care-Group/mailcraft) `assets/app-icon/hicolor/128x128/apps/io.github.billsecond.mailcraft.png`, copied unmodified | MIT OR Apache-2.0, [`assets/app-icons/LICENSE-MIT-MailCraft.txt`](assets/app-icons/LICENSE-MIT-MailCraft.txt), [`assets/app-icons/LICENSE-APACHE-MailCraft.txt`](assets/app-icons/LICENSE-APACHE-MailCraft.txt) |
| `assets/app-icons/soundcraft.png` | SoundCraft app icon (nightingale (placeholder)), 128 px | ArtCraft Team and the SoundCraft contributors | [`storytold/soundcraft`](https://github.com/storytold/soundcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.soundcraft.png`, copied unmodified | MIT OR Apache-2.0 (SoundCraft's [`LICENSE-MIT`](https://github.com/storytold/soundcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/soundcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/figcraft.png` | FigCraft app icon (chameleon), 128 px | ArtCraft Team and the FigCraft contributors | [`storytold/figcraft`](https://github.com/storytold/figcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.figcraft.png`, copied unmodified | MIT OR Apache-2.0 (FigCraft's [`LICENSE-MIT`](https://github.com/storytold/figcraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/figcraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/texturecraft.png` | TextureCraft app icon (engraved zebra), 128 px | TextureCraft project owner | [`storytold/texturecraft`](https://github.com/storytold/texturecraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.texturecraft.png`, copied unmodified | MIT OR Apache-2.0 ([icon license](https://github.com/storytold/texturecraft/blob/main/assets/app-icon/LICENSE.txt)) |
| `assets/app-icons/materialcraft.png` | MaterialCraft app icon (engraved rhino), 128 px | MaterialCraft project owner | [`storytold/materialcraft`](https://github.com/storytold/materialcraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.materialcraft.png`, copied unmodified | MIT OR Apache-2.0 ([icon license](https://github.com/storytold/materialcraft/blob/main/assets/app-icon/LICENSE.txt)) |
| `assets/app-icons/anicraft.png` | AniCraft app icon (engraved rabbit), 128 px | ArtCraft Team and the AniCraft contributors | [`storytold/AniCraft`](https://github.com/storytold/AniCraft) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.anicraft.png`, copied unmodified | MIT OR Apache-2.0 (AniCraft's [`LICENSE-MIT`](https://github.com/storytold/AniCraft/blob/main/LICENSE-MIT), [`LICENSE-APACHE`](https://github.com/storytold/AniCraft/blob/main/LICENSE-APACHE)) |
| `assets/app-icons/craft-anything.png` | Craft Anything app icon (engraved raven), 128 px | ArtCraft Team | [`storytold/craft-anything`](https://github.com/storytold/craft-anything) `assets/app-icon/hicolor/128x128/apps/ai.storyteller.craft-anything.png`, copied unmodified | **Not open source; not MIT or Apache-2.0.** Used on the terms of the ArtCraft brand assets (Craft Anything's [`assets/app-icon/LICENSE.txt`](https://github.com/storytold/craft-anything/blob/main/assets/app-icon/LICENSE.txt), [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) |
| `assets/nightly-icons/` `photocraft.png`, `vectorcraft.png`, `filmcraft.png`, `lightcraft.png`, `pdfcraft.png`, `effectcraft.png`, `anicraft.png`, `designcraft.png`, `figcraft.png`, `soundcraft.png`, `wordcraft.png`, `deckcraft.png`, `cadcraft.png`, `gridcraft.png`, `texturecraft.png`, `materialcraft.png` | Pre-Release variant of each app's icon (same artwork on a darker background), shown on the Pre-Release page | The authors of each app's icon (see that app's `assets/app-icons/` row above); background recoloured by the ArtCraft Launcher contributors | Derived from each app's own icon sources at the pinned commits listed, with their SHA-256 and the exact transform, in [`assets/nightly-icons/SOURCES.json`](assets/nightly-icons/SOURCES.json); only the background colour changes | Same as that app's icon above: MIT OR Apache-2.0 |
| `assets/nightly-icons/craft-anything.png` | Craft Anything Pre-Release icon (same artwork on a darker background) | ArtCraft Team | Derived from Craft Anything's icon sources at the pinned commit in [`assets/nightly-icons/SOURCES.json`](assets/nightly-icons/SOURCES.json); only the background colour changes | **Not open source; not MIT or Apache-2.0.** Same terms as Craft Anything's icon above ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)) |
| `assets/nightly-icons/artcraft-launcher.png` | Launcher Pre-Release icon: the Sh*ftAnything icon as a rounded badge on a navy backplate (since #151; no ArtCraft mark) | Promptica | Made from `assets/shiftanything/icon.png` by `packaging/nightly-launcher-icon.py`; hashes in [`assets/nightly-icons/SOURCES.json`](assets/nightly-icons/SOURCES.json) | Same as `assets/shiftanything/icon.png` (see the Sh*ftAnything fork section) |

## Documentation and README

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/brand/` (all files) | ArtCraft name, wordmark and mark | ArtCraft Team | getartcraft.com | Not open source; trademarks of the ArtCraft Team, [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt) |
| README app icons (linked, not copied) | Each Craft app's 64 px icon | ArtCraft Team and each app's contributors | `raw.githubusercontent.com/storytold/<app>/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.<app>.png` | MIT OR Apache-2.0 (each app's license) |

## Hosted catalog verification

| Path                                                 | Title                                     | Author        | Source                                               | License           |
| ---------------------------------------------------- | ----------------------------------------- | ------------- | ---------------------------------------------------- | ----------------- |
| `crates/core/assets/launcher-catalog-public-key.pem` | Launcher catalog Ed25519 verification key | ArtCraft Team | Maintainer-supplied website catalog signing keypair  | MIT OR Apache-2.0 |
| `crates/core/catalog.toml`                           | Bundled launcher catalog                  | ArtCraft Team | `storytold/artcraft-services` PR #205                | MIT OR Apache-2.0 |
| `crates/core/tests/fixtures/hosted-catalog.toml.sig` | Detached catalog signature test fixture   | ArtCraft Team | Signature of the bundled catalog with its pinned key | MIT OR Apache-2.0 |

## Linux release signing key

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/assets/linux-release-signing-key.asc` | ArtCraft Linux Release Signing Key (public part only; primary 2B76741B414AAD6CD33E631213A005C0B9D7C3ED) | ArtCraft Team | Handed over by Infra, who hold the key, on 2026-11-23; independently the `GPGKey` of getartcraft.com's artcraft-oci.flatpakrepo (the copy published with PhotoCraft releases is vouched for only by its own signature) | MIT OR Apache-2.0 |
| `crates/native/tests/fixtures/linux-release-signed/SHA256SUMS.txt`, `SHA256SUMS.txt.asc` | Real signed release file and its detached signature, test fixture | ArtCraft Team and PhotoCraft contributors | Exact `SHA256SUMS.txt` and `SHA256SUMS.txt.asc` of the PhotoCraft v0.23.1 release, signed by the key above in the stable release workflow | MIT OR Apache-2.0 (PhotoCraft's license) |

## External native signing test fixture (not bundled)

| Manifest | Title | Author | Source and version | License and acquisition |
|---|---|---|---|---|
| `crates/native/tests/fixtures/windows-signed-reference.json` | Signed `pwsh.exe` read-only native-verification reference | Microsoft Corporation | Official PowerShell v7.7.0 `PowerShell-7.7.0-win-x64.zip`, exact URL/archive and root-entry hashes in the manifest | MIT, upstream versioned `LICENSE.txt`; provision externally from the original release, hash before extraction, keep upstream notices alongside it. No binary is vendored, executed, bundled or installed by the test. |

## Reviewed Nightly supply table (not bundled)

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `crates/native/tests/fixtures/nightly-apps.json` | Nightly app registry table (`craft-nightly-registry/v1`): each app's targets, asset patterns, isolation identities and entrypoints | ArtCraft Team | [`storytold/craft-common-actions`](https://github.com/storytold/craft-common-actions) `nightly-apps.json` at commit `2b4eb3d9` (registry win/mac targets), copied verbatim (`crates/native/src/nightly_profile.rs` holds the hand-reviewed copy that actually admits downloads) | MIT OR Apache-2.0 |

## Native filesystem dependency

| Dependency | Author | Source and version | License |
|---|---|---|---|
| `rustix` | The rustix project developers | <https://github.com/bytecodealliance/rustix>, 1.1.5 (already locked; now directly used for Nightly held-directory operations) | MIT, selected from upstream's offered license alternatives; permission notice in `NOTICE` |

## Sh*ftAnything fork

The native engine and bundled fonts retain their upstream ArtCraft credits and MIT/Apache-2.0 licences.
`assets/shiftanything/icon.png` is the approved Promptica Sh*ftAnything mark supplied by the operator, converted from `marchi/shiftanything.webp` in the Regia design reference on 2026-11-26. Its licence is the same as the code: MIT OR Apache-2.0, at your option (#206; see [`assets/shiftanything/LICENSE`](assets/shiftanything/LICENSE)). It replaces the upstream launcher mark in the desktop window and tray. Since #138 it is also the source of every package icon: `assets/app-icon/` (hicolor, `.ico`, `.icns`, the 1024 px render) is made from it by `packaging/icons.sh`.
`crates/core/curated.json` is the editorial catalog supplied by Promptica on 2026-11-26. Repository, release, media and verification sources remain recorded per entry. Linked third-party projects and marks belong to their respective authors; inclusion is not an installation verification.

The 206-entry catalog update comes from Promptica's approved Regia data at commit `5124adce` (2026-11-26); per-entry licence and media provenance remain intact. No additional native recipe is granted by this import.
`tools/mcp_catalogo.py` adapts Promptica's supplied local catalog server, extended with the closed native approval protocol. The Python stdio server is retained as explicitly required by the build mandate; the desktop application and engine remain Rust/egui.
`assets/shiftanything/macos.svg`, `windows.png` and `linux.png` are unmodified operator-supplied design assets from the approved Doop canvas, respectively `/a/ne-Pn0I2Ou.svg`, `/a/_JZuqSLzQy.png`, `/a/7VwgzdAc_6.png`, copied 2026-11-26. Platform marks identify their respective owners; no ownership of third-party marks is claimed. Catalog logos and screenshots normally use the recorded HTTPS sources. Approved static conversions for formats outside the native decoder are bundled as documented below.

The official Promptica mark of 2026-12-09 (black serif P crossed by the ink fox) replaces the Doop-canvas `promptica.png` (`/a/zdpS6LRqTI.png`, retired). It was supplied by the operator from [`pampa-stack/promptica-prototipo`](https://github.com/pampa-stack/promptica-prototipo) branch `f/logo-ufficiale` at commit `8ad64e6bc6c2715041b443b7bbf400412276da29` (2026-12-09): canonical transparent `brand/logo-2048.png` (SHA-256 `9248729a50277e5cf3762343d45b8a4feab6ff5af9ad25a49deec332ba413817`) and its inverted dark twin `brand/logo-scuro-2048.png` (SHA-256 `b6c185a69198ccd4bdac0bf15f1867b30dc1ee1aef8d2fb18533fd0b4ee66dac`); fidelity rules in `brand/README.md` and `brand/FEDELTA.md` (the dark version is the inverted light one; the high-resolution PNG stays canonical for ink, the SVG for geometric uses). The Promptica mark identifies its owner; no ownership is claimed. Served sizes only are bundled, resized from the 2048 px canonicals with Pillow LANCZOS: `assets/shiftanything/promptica.png` and `apps/shiftanything-tauri-proof/frontend/brand/promptica.png` (light ink, 64 px, SHA-256 `3e821ff26e6b7cd34e862dded24960c70e6b295d3c4b0b932caa90e47a4c0c9f`), `assets/shiftanything/promptica-scuro.png` and `apps/shiftanything-tauri-proof/frontend/brand/promptica-scuro.png` (dark ink, 64 px, SHA-256 `7647c8fbb8fd4c6b8dabeba72163ca9df5c4035509dec1be5a0b6529cacb0b83`). The egui footer picks the ink via the appearance token; the dark-only Tauri proof footer and the dark DMG sidebar pin the dark ink.

`assets/catalog-media/` contains 15 static PNG conversions explicitly supplied and approved by the operator from Regia commit `cafc6fb9`. `manifest.json` records the official source URL, app, media slot and SHA-256 of each converted file; the per-app author, repository and licence remain in `crates/core/curated.json`. SVG/WebP images and selected GIF frames were converted by Regia without changing their content. No upstream source code, decoder or application bundle is copied. Marks and screenshots identify their original projects; no ownership of them is claimed. The operator specifically requested this catalog media import, including projects whose software licence is copyleft; it does not grant a software installation recipe.
Promptica social links reuse the existing attributed Simple Icons files in `assets/social/`; no new social artwork or font is introduced.

Catalog import 260 (205 Base / 55 Advanced), Regia `d6dbbd99`, 2026-11-26: original per-record sources retained, including distribution/platform documentation. Static media manifest now contains 18 approved PNGs, adding PDFsam Basic and AnythingLLM. No new installation capability is granted.

sh*fter seed data: operator-supplied Regia `specs/launcher-scale-anything/shifter.json` (2026-11-26), with per-feature official sources and bilingual editorial notes. Comparison evidence does not grant installation capabilities. Unicode normalization uses `unicode-normalization` 0.1.26 ((MIT OR Apache-2.0) AND Unicode-3.0), and `tinyvec` 1.13.3 (Zlib OR Apache-2.0 OR MIT), unmodified crates with their upstream notices.

Kit di lavoro / Work kits editorial data: operator-supplied Regia `specs/launcher-scale-anything/kit-di-lavoro.json`, commit 21f87b50 (2026-11-26). Each phase links its official documentation; each independent survey retains its publisher, scope, metric and source. Descriptions and rankings grant no installation capabilities.

Catalog import 298 (220 Base / 78 Advanced), Regia `e5690dca` after `863f89b5`, 2026-11-26: 24 categories, explicit complete platform scope only where documented, 26 approved static PNG conversions with original URLs and SHA-256. SH*FTER Lightroom Classic now has eight documented functions; the evidence remains informational and grants no installation capability.

SH*FTER data refresh, Regia `684e51eb` (2026-11-26): eight documented profiles, 20 documented alternatives, 50 additional commercial names for discovery only. Arq Backup notes preserve prerequisites and official evidence; suggested software never implies verified coverage or an installation recipe.

Favorite heart outline/filled SVGs in `assets/ui-icons/heart-*.svg`: original geometric artwork drawn for this fork, 2026-11-26; covered by the repository MIT/Apache-2.0 licence. No external icon or font copied.

`assets/app-icons/neovide.png` is the Neovide contributors’ MIT-licensed [0.17.4 app icon](https://github.com/neovide/neovide/blob/0.17.4/assets/neovide.svg), rendered to 128 px PNG with `sips`. SVG SHA-256 `a6870391ded090cc5f24f0cb40a8ffa67930faf109a419753ec25ac0a03177a9`, PNG SHA-256 `bea186d9d10918b0d3289bac4a2935e30050f889e25bd124adf48ba2ee02a38c`. `assets/app-icons/openscreen.png` is Siddharth Vaddem and the OpenScreen contributors’ MIT-licensed [v2.4.0 app icon](https://github.com/getopenscreen/openscreen/blob/v2.4.0/design/assets/logo-icon.png), copied unmodified. SHA-256 `68fdfd5520bc15e8ba6b2af0925eaf09adb20072bdfa83ac7d94949334cdda02`. See `NOTICE` for the notices and licence texts.

`assets/app-icons/umi-ocr.png` is the 256 px frame of Umi-OCR's own icon `UmiOCR-data/qt_res/images/icons/umiocr.ico` from the official [v2.1.5 Linux archive](https://github.com/hiroi-sora/Umi-OCR/releases/tag/v2.1.5) (hiroi-sora, MIT, [`LICENSE`](https://github.com/hiroi-sora/Umi-OCR/blob/v2.1.5/LICENSE), text in `NOTICE`), scaled to 128 px with Pillow for the Linux menu entry. ICO SHA-256 `5efa713be8e51cd1367d032f676e195697a99ffd4e5e6711617a77490adc9703`, PNG SHA-256 `a6c476579c5f48c6167cde41847534e1d0a94f4feb2445491dbe92b8b0255c5e`.

`assets/app-icons/explain-engine.svg` is the ExplainCraft (Explain engine) app icon: original artwork drawn by Promptica for this fork on the shared Doop canvas on 2026-11-29 (canvas `inr0FIufEi`, page "Icone ExplainCraft", frame `NpGupemmuS`, variant C, "E key": a tilted yellow keycap with an E built from rectangles, on the app's blue), chosen by the operator; the SVG file is that frame's inline drawing written out by hand with literal colours instead of canvas tokens; covered by the repository MIT/Apache-2.0 licence. No external icon, logo, font or generated image was copied or traced, and it does not use the ArtCraft "A" mark. `explain-engine-512.png`, `explain-engine.png` (128 px) and `explain-engine-32.png` are rendered from the SVG with `resvg` 0.50.0 (`resvg -w <size> -h <size>`); the icon carries its own background, so one version serves light and dark themes. SHA-256: SVG `fa4b0ab47f7a529a924e571a1035d51d56f91444951660bc8441af6e2f272c8a`, 512 px `7b28dba44c8a3b2180f963150ec8d3d66e298537bd42f262b99d6fe06d490d95`, 128 px `0fd4111b142010da3549130f8d37e82dee9c25fb1b520c080624dcba054654f1`, 32 px `f4fdc1abb13722ccb21e2f131305c014b8a268084a9567819ac42bcd288a8c76`.

## Reversible Tauri visual proof (operator-requested, 2026-11-27)

`apps/shiftanything-tauri-proof/frontend/{it,en,index}.html`, `design.css` and `catalog.js` export Promptica's approved Doop design, supplied by the operator in Regia. `media-provenance.json` records design source hashes and each of 19 local image slots (six apps), with official URLs and SHA-256. These are the already approved catalog logos/screenshots, not upstream application source. The three local font copies retain the OFL notices in `assets/fonts/`; brand/platform copies retain the credits above. `proof.css`, `native.js`, the Rust shell and export script are original fork work under this repository's licences.

The separate proof uses unmodified Tauri 2.12.5 (Tauri Programme within The Commons Conservancy; MIT OR Apache-2.0), <https://github.com/tauri-apps/tauri/tree/tauri-v2.12.5>. Its licence texts are included in `apps/shiftanything-tauri-proof/licenses/`. The product egui launcher is unchanged.

Build-time dependencies cssparser 0.37.0, cssparser-macros 0.7.1, dtoa-short 0.3.5 and selectors 0.38.0 are unmodified MPL-2.0 crates used only by the Tauri proof (not the egui product). Source: <https://crates.io/crates/cssparser/0.37.0>, <https://crates.io/crates/cssparser-macros/0.7.1>, <https://crates.io/crates/dtoa-short/0.3.5>, <https://crates.io/crates/selectors/0.38.0>. The crate-provided MPL licence texts are included alongside Tauri's notices; selectors uses the same MPL-2.0 terms. No MPL source is modified or vendored. These build-time packages are absent from the webview's shipped assets.

The X footer vector in the Tauri export reuses the existing attributed Simple Icons vector. Profile links explicitly supplied by the operator.

The Sh*ftAnything catalog also includes the official Ackee v3.7.1 favicon (MIT, Tobias Reich), Healthchecks v5.0.3 self-hosted favicon (BSD-3-Clause, Pēteris Caune and contributors), and SoftEther VPN Client v4.41-9787-rtm desktop icon (Apache-2.0, SoftEther VPN contributors). The images were converted to 256 px PNG without altering their design. The exact upstream URLs and SHA-256 for source and converted file are in `apps/shiftanything-tauri-proof/media-provenance.json`. The assets identify the third-party applications and do not imply endorsement. See `NOTICE` for copyright and licence terms.

Headplane v0.8.2 favicon and product screenshots are MIT-licensed by Aarnav Tale. The favicon is converted from ICO to PNG and screenshots are resized for the launcher. System Informer v4.0.26241.138 desktop icon is an unmodified PNG under the MIT licence from Winsider Seminars & Solutions, Inc. Original URLs, checksums and converted checksums are in the Tauri media manifest. The project assets identify the respective third-party software. Copyright and licence text are in `NOTICE`.

Casdoor logo `static/img/casdoor.png` is the unmodified square icon from the Apache-2.0 website repository at commit `09bf3e7b84ef2209382c5b31d29d0d585801849d`. Used to identify the original app. Copyright and licence in `NOTICE` and `LICENSE-APACHE`.

Authelia v4.39.28 favicon (converted from SVG), MeshCentral 1.3.2 favicon and Apache Guacamole 1.6.0 app icon are from the original Apache-2.0 projects and identify those apps. URLs and checksums are in the Tauri media manifest. See also `NOTICE` and `LICENSE-APACHE`.

The Trayscale v0.21.0 app icon is unmodified and MIT-licensed by DeedleFake. The Outline VPN client logo is unmodified and identifies the original product. Outline is owned by the Outline Foundation. See the [Outline Brand User Guide](https://github.com/OutlineFoundation/outline-brand/blob/d8ddfd4891fe5def3e74f559dae970c9e026bfde/outline_brand_user_guide.pdf), `NOTICE` and the Tauri media manifest.

The marks in `apps/shiftanything-tauri-proof/frontend/shifter-brands/` identify third-party products in the SH*FTER software selector and comparison. Each mark belongs to its respective owner and sits outside the launcher code licence. [Source URLs and SHA-256](docs/verification/pro-371-shifter-layout/vendor-icons.tsv) record the 48 × 48 PNG copies prepared from the publishers’ public assets on 2026-11-27.

The original Tailscale Linux systray icon is distributed under the BSD 3-Clause license. See [the upstream license](https://github.com/tailscale/tailscale/blob/v1.104.7/LICENSE), `NOTICE` and the Tauri media manifest.

The catalog includes the Sniffnet v1.6.0 and Termix v26.11.3 project icons. See the MIT notice for Sniffnet, LICENSE-APACHE for Termix, and media-provenance.json for both source URLs and hashes. The artwork identifies the original projects.

The simplewall catalog icon uses an unaltered frame from the main icon in the v.3.8.7 GPL-3.0 release, converted from ICO to PNG. The source and hashes are recorded in media-provenance.json. See NOTICE for the asset licence.

The seven screenshots in `docs/verification/chiave-api-14/` were captured by Promptica on 2026-11-29 from debug builds of branch `f/chiave-api-14`, to record the local API verification (#14): six on Ubuntu 24.04 (Xvfb, isolated profile) and one on Windows 11 (portable profile). No API key is visible in them. They are MIT OR Apache-2.0, subject to the respective rights in the embedded app media and trademarks listed above.

`docs/screenshots/shiftanything-*.png` (ten PNG files, five views in English and five in Italian) are screenshots of the Sh*ftAnything window made on 2026-11-29 for the READMEs (#112): the Tauri app (debug build of 0.22.0) on Linux under Xvfb 1440×900 without a window manager, empty isolated profile, no network, driven with `xdotool`, converted with `tools/xwd_a_png.py`, and read before the commit. Provenance of each file (SHA-256, machine, how) is in [`docs/screenshots/media-provenance.json`](docs/screenshots/media-provenance.json). They are MIT OR Apache-2.0, subject to the rights in the app media and marks they show (catalog logos and previews, recorded in the Tauri media manifest). Images captured on Mac computers are not kept in this repository, even cropped; macOS evidence is written as text in `docs/verification/`, and `tools/controllo_catture.py` blocks them ([`docs/catture-immagini.md`](docs/catture-immagini.md)). The two macOS screenshots inherited from ArtCraft Launcher's README (`docs/screenshots/artcraft-launcher-grid.png`, `-table.png`) were removed from the tree on 2026-11-29; they stay in the history.

The catalog galleries for Excalidraw, Home Assistant, Jellyfin, Langflow, Recordly, RustDesk, Stats and Syncthing use the screenshots their maintainers publish. Each upstream URL is recorded in its `crates/core/curated.json` entry. The launcher fetches these previews at runtime and caches the original bytes locally. The updated `frontend/media/{langflow,recordly,stats}-logo.png` files are the maintainers’ original PNG artwork (Langflow contributors, MIT; Recordly contributors, AGPL-3.0; Serhiy Mytko and Stats contributors, MIT). The Tauri media manifest records the exact source revisions where available and SHA-256 of the unmodified files. Each mark identifies its original application.

The Grafana OSS, RAGFlow and Umami galleries use official previews published by Grafana Labs, InfiniFlow and Umami Software. The catalog records the original URLs used for runtime downloads. The native fallback uses the same rasterized Grafana and RAGFlow marks as the Tauri catalog, with their original SVG sources and PNG checksums recorded in both media manifests.

The Rectangle, Ice, Maccy and iTerm2 galleries use images published by their maintainers. The GitHub Desktop gallery uses examples published in GitHub Docs. The launcher downloads the images listed in `crates/core/curated.json` into its local cache. No copies are bundled.

The Duplicati and Plakar Community galleries link to images from their official documentation repositories. The Apache Guacamole gallery uses the screenshots from the Apache Software Foundation's 1.6.0 manual. The catalog records the official source pages and the exact images the launcher fetches.

The NetNewsWire 7 Mac preview and icon are from Brent Simmons and the NetNewsWire contributors, who invite reuse of these images in coverage of the app. The bundled preview is a 1668 × 1022 downscale of the published light-mode screenshot. See the [official assets](https://netnewswire.com/screenshots-mac-7.html) and the native media manifest for its source URL and SHA-256. The Karabiner-Elements and Signal Desktop galleries fetch the images published in the official Karabiner documentation and Signal download page. Their source pages and exact URLs are recorded in the catalog.

The catalog includes the official MarkEdit, Capso and Vorssaint Tools icons and one preview for each app, plus an official Mist preview. Source URLs, hashes and preview resizing are recorded in `apps/shiftanything-tauri-proof/media-provenance.json`. The catalogs link to the remaining previews from the same upstream releases.

## AI repository identification images (#272)

`assets/ai-icons/SOURCES.json` records **each** image in `assets/ai-icons/`
and its identical bundled copy in
`apps/shiftanything-tauri-proof/frontend/media/ai-icons/`: project/title, owner,
original URL, repository commit when applicable, retrieval date, original and
normalized SHA-256, dimensions, byte count, declared image licence (or explicit
absence), source attempts and transformation. Project code licences are separate
metadata, never asserted to license an avatar or logo. The operator explicitly
authorized these marks/avatars in #272 solely to identify the corresponding
repository, overriding the general exclusion of third-party identity artwork.
No source code from those projects was read. No general licence to the marks or
endorsement by their owners is claimed.

Normalized with our `tools/ai_icone.py` (Pillow; SVG conversion, when necessary,
uses the separately installed ImageMagick executable). Generated fallback PNGs,
if needed, use our own letter forms in that script and are original work by
ShiftAnything contributors, MIT OR Apache-2.0, without third-party fonts or art.
The small HTML/JSON examples and generated raster in `tools/tests/test_ai_icone.py` are original test
inputs authored in this change, under the same repository licence.

`docs/verification/icone-repo-272/ai-icons-linux-1440.png` and
`ai-icons-linux-900.png` are original screenshots of our AI catalog window,
made on Linux VPS2 under Xvfb with headed Chrome 156 on 2026-12-07. They show
only the application viewport (1440×1000 and 900×1000), without desktop or Mac
pixels, and were read together with their complete accessibility trees before
commit. Capture commands, machine, dates and SHA-256 are recorded in the same
directory's `README.md` and `media-provenance.json`. Screenshots and accessibility
records are MIT OR Apache-2.0, subject to the rights in the project identity
images recorded in `assets/ai-icons/SOURCES.json` and the existing UI marks.

The benchmark variants generated by `tools/bench_ai_icone.py` derive from our
own catalog pages. The measurements in `docs/verification/icone-repo-272/benchmark.json`
and `benchmark-final.json` are original observations on Linux VPS2, 2026-12-07, MIT OR Apache-2.0.

The GanttProject Linux screenshots in `docs/verification/cicli-linux-a-7dic/ganttproject/` were captured from the named application windows in an Ubuntu guest on 2026-12-07 and read before commit; they document the package cycle. GanttProject's interface and marks belong to its authors. The captured releases are 3.3.3330 and 3.4.3400, from [the official repository](https://github.com/bardsoftware/ganttproject); the project declares GPL-3.0. The report records each release and package hash.

Linux verification screenshots in `docs/verification/controllo-totale-025/linux/` were captured on 2026-12-07 from individual Sh*ftAnything windows in an isolated Ubuntu 24.04 x64 guest using Xvfb and `xwd -id`. They show the launcher and its existing catalog content; no personal profiles or documents are used.

The eSearch screenshots in `docs/verification/cicli-linux-a-7dic/esearch/` were captured from application windows in an Ubuntu guest on 2026-12-07 and read before commit; they document the package cycle. The interface and marks belong to their authors. The captured releases are 15.7.1 and 15.8.0, from [the official repository](https://github.com/xushengfeng/eSearch); the project declares GPL-3.0. The report records each release and package hash.

The Doop Linux screenshots in `docs/verification/cicli-linux-a-7dic/doop/` were captured from application windows in an Ubuntu guest on 2026-12-07 and read before commit; they document the package cycle. Doop's interface and marks belong to its authors. The captured releases are 0.15.1 and 0.15.2, from [the official repository](https://github.com/doop-design/doop); the project declares AGPL-3.0. The report records each release and package hash.

The KoboldCpp Linux screenshots in `docs/verification/cicli-linux-a-7dic/koboldcpp/` were captured from application windows in an Ubuntu guest on 2026-12-07 and read before commit; they document the package cycle. KoboldCpp's interface and marks belong to its authors. The captured releases are 1.125.1 and 1.126.2, from [the official repository](https://github.com/LostRuins/koboldcpp); the project declares AGPL-3.0. The report records each release and package hash.

`assets/ai-icons/ai-ibm-opensource--assetopsbench.png` and its frontend copy
are original initials generated on 2026-12-12 with the letter forms in
`tools/ai_icone.py` by ShiftAnything contributors, MIT OR Apache-2.0.
`assets/ai-icons/SOURCES.json` records their provenance and content hash.

The bounded file-comparison fixtures in `crates/native/src/install/archive_tree.rs`
(`regular_file_comparison_checks_past_the_first_block_and_keeps_conflicts` and
`stream_comparison_handles_short_reads_interruptions_and_io_errors`) are original
work by the project contributors, MIT OR Apache-2.0, generated in those tests
from repeated ASCII bytes and a cycling byte sequence. Files are created only
in temporary directories; no external files, app data or third-party assets
were used (2026-12-10, #541).

## Editorial batch verification (#579)

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/verification/schede-da-script-579/candidati.jsonl` | Homebrew Cask candidate summaries | Homebrew contributors | [Homebrew Cask API](https://formulae.brew.sh/api/cask.json), 13 Dec 2026 snapshot, selected and adapted by the importer `8bef78ec` | BSD-2-Clause, [license notice](docs/verification/schede-da-script-579/LICENSE.homebrew-cask) |
| `docs/verification/schede-da-script-579/` (other JSON and JSONL files) | Generated cards, review sample and evidence | Sh*ftAnything contributors | Original bilingual text and generated reports from the 13 Dec 2026 run. [Method and upstream sources](docs/verification/schede-da-script-579/README.md) | MIT OR Apache-2.0 |
