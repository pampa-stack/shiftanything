//! The Craft App Suite: bundled data with a signed hosted startup snapshot.
//!
//! The list is data so a later version can fetch it from an API; [`SUITE`] is the built-in copy.
//!
//! Text here is English, the source the UI translates from: each `tagline` has a catalog row
//! keyed by the app id (`tr_ctx(app.id, app.tagline)` in `ui-egui`).

/// Who makes an app. Official apps live under [`GITHUB_OWNER`]; a community app is maintained
/// outside ArtCraft and is labelled as such wherever it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppKind {
    Official,
    Community,
}

/// One app in the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftApp {
    /// Machine name: repo, binary, package and asset stem (`photocraft`).
    pub id: &'static str,
    /// Display name (`PhotoCraft`).
    pub name: &'static str,
    /// What it's for, in a few words (English; the UI translates it by app id).
    pub tagline: &'static str,
    /// Brand colour (sRGB), for surfaces: getartcraft.com's `--app`.
    pub color: [u8; 3],
    /// The brand colour for text on a light background (the site's light `--app-ink`).
    pub ink_light: [u8; 3],
    /// The brand colour for text on a dark background (the site's dark `--app-ink`).
    pub ink_dark: [u8; 3],
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// The repo's `owner/repo` before its owner was renamed, asked whenever `repo` has no release, so
    /// the launcher works on either side of the rename (MailCraft: `UCS-Care-Group` became `UCSLabs`).
    // lean: one former name; drop it once the old name stops redirecting (storytold/craft-launcher#1593).
    pub former_repo: Option<&'static str>,
    /// Older names its release assets may carry (`PdfCraft` shipped as `PrintCraft` until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (`PdfCraft`'s MSI said `PrintCraft` until 0.2.1).
    pub former_names: &'static [&'static str],
    /// The `.app` bundle stem on macOS when it differs from `name` (`ArtCraft` for `ArtCraft Studio`).
    pub mac_bundle_name: Option<&'static str>,
    pub kind: AppKind,
    /// Who publishes it, as the card's byline shows it (`ArtCraft`, `Tangency Labs`).
    pub publisher: &'static str,
    /// The publisher its Windows installer names, when it isn't ArtCraft's (`Learning Machines LLC`).
    pub msi_publisher: Option<&'static str>,
    /// The bundle id when it isn't `ai.storyteller.<id>` (a community app brings its own).
    pub bundle: Option<&'static str>,
    /// Older bundle ids its Flatpak shipped under (`SolidCraft` was `ai.storyteller.solidcraft`).
    pub former_bundles: &'static [&'static str],
    /// Its website, when it isn't a page on getartcraft.com (a community app has its own).
    pub site: Option<&'static str>,
    /// The Apple Developer team whose Developer ID signature its macOS build must carry. `None`
    /// while those builds carry no signature the launcher can check: it then opens a copy that's
    /// there and links to the releases, but installs nothing.
    pub mac_team: Option<&'static str>,
}

/// Whether an app's ordinary version selection must leave Nightly copies to their own channel.
/// This is a product roster, independent of host adapter availability or signing configuration.
const SEPARATE_NIGHTLY_CHANNELS: &[(&str, &str)] = &[
    ("photocraft", "storytold/photocraft"),
    ("anicraft", "storytold/anicraft"),
    ("cadcraft", "storytold/cadcraft"),
    ("deckcraft", "storytold/deckcraft"),
    ("designcraft", "storytold/designcraft"),
    ("effectcraft", "storytold/effectcraft"),
    ("figcraft", "storytold/figcraft"),
    ("filmcraft", "storytold/filmcraft"),
    ("gridcraft", "storytold/gridcraft"),
    ("lightcraft", "storytold/lightcraft"),
    ("materialcraft", "storytold/materialcraft"),
    ("soundcraft", "storytold/soundcraft"),
    ("texturecraft", "storytold/texturecraft"),
    ("vectorcraft", "storytold/vectorcraft"),
    ("wordcraft", "storytold/wordcraft"),
];

impl CraftApp {
    /// This app has a separate Nightly destination on every host, even where installation refuses.
    pub fn has_separate_nightly_channel(&self) -> bool {
        self.kind == AppKind::Official && SEPARATE_NIGHTLY_CHANNELS.iter().any(|(app, repository)| self.id == *app && self.repo == *repository)
    }

    /// `ai.storyteller.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        self.bundle.map_or_else(|| format!("ai.storyteller.{}", self.id), str::to_string)
    }

    /// Some publishers use a distinct AppImage desktop identifier.
    pub fn linux_desktop_id(&self) -> String {
        match (self.id, self.repo) {
            ("localsend", "localsend/localsend") => "org.localsend.localsend_app".to_owned(),
            ("audacity", "audacity/audacity") => "org.audacityteam.Audacity4portable".to_owned(),
            ("drawio", "jgraph/drawio-desktop") => "drawio".to_owned(),
            ("cryptomator", "cryptomator/cryptomator") => "org.cryptomator.Cryptomator".to_owned(),
            ("joplin", "laurent22/joplin") => "appimagekit-joplin".to_owned(),
            ("notepadnext", "dail8859/NotepadNext") => "NotepadNext".to_owned(),
            ("rapidraw", "CyberTimon/RapidRAW") => "RapidRAW".to_owned(),
            ("rustdesk", "rustdesk/rustdesk") => "rustdesk".to_owned(),
            ("activitywatch", "ActivityWatch/activitywatch") => "aw-qt".to_owned(),
            ("orca", "stablyai/orca") => "orca-ide".to_owned(),
            ("mister-download-manager", "anefzaoui/misterdownloadmanager") => "misterdownloadmanager".to_owned(),
            ("openpencil", "open-pencil/open-pencil") => "OpenPencil".to_owned(),
            ("ultimaker-cura", "Ultimaker/Cura") => "com.ultimaker.cura".to_owned(),
            ("paseo", "getpaseo/paseo") => "Paseo".to_owned(),
            ("t3code", "pingdotgg/t3code") => "t3code".to_owned(),
            ("voice-studio", "debpalash/VoiceStudio") => "VoiceStudio".to_owned(),
            // Its Linux cycle ran with the menu entry named after the launcher's default id, before
            // the macOS recipe gave it the publisher's bundle id: keep the entry it already has.
            ("locally-uncensored", "PurpleDoubleD/locally-uncensored") => "ai.storyteller.locally-uncensored".to_owned(),
            _ => self.bundle_id(),
        }
    }

    pub fn releases_url(&self) -> String {
        if self.uses_sourceforge_releases() || self.uses_labplot_releases() || self.uses_wireshark_releases() {
            return crate::release::publisher_downloads_url(self.repo).unwrap_or_default().into();
        }
        if self.uses_tdf_releases() {
            return crate::release::LIBREOFFICE_STABLE_URL.to_string();
        }
        if self.uses_zotero_releases() {
            return crate::release::ZOTERO_CHANGELOG.to_string();
        }
        if self.uses_blender_releases() {
            return crate::release::BLENDER_RELEASES_URL.to_string();
        }
        if self.uses_gimp_releases() {
            return crate::release::GIMP_DOWNLOADS_URL.to_string();
        }
        if self.uses_krita_releases() {
            return crate::release::KRITA_DOWNLOADS_URL.to_string();
        }
        if self.uses_vlc_releases() {
            return crate::release::VLC_DOWNLOADS_URL.to_string();
        }
        if self.uses_inkscape_releases() {
            return crate::release::INKSCAPE_DOWNLOADS_URL.to_string();
        }
        if self.uses_kdenlive_releases() {
            return crate::release::KDENLIVE_DOWNLOADS_URL.to_string();
        }
        if self.uses_iterm2_releases() {
            return crate::release::ITERM2_DOWNLOADS_URL.to_string();
        }
        if self.uses_itsycal_releases() {
            return crate::release::ITSYCAL_RELEASES_URL.to_string();
        }
        if self.uses_signal_releases() {
            return crate::release::SIGNAL_DOWNLOADS_URL.to_string();
        }
        if self.uses_element_releases() {
            return crate::release::ELEMENT_RELEASES_URL.to_string();
        }
        if self.uses_firefox_releases() {
            return crate::release::FIREFOX_RELEASES_URL.to_string();
        }
        format!("https://github.com/{}/releases", self.release_repository())
    }

    pub fn repo_url(&self) -> String {
        if self.uses_sourceforge_releases() || self.uses_labplot_releases() || self.uses_wireshark_releases() {
            return self.repo.into();
        }
        if self.uses_blender_releases() {
            return "https://projects.blender.org/blender/blender".to_string();
        }
        if self.uses_gimp_releases() {
            return "https://gitlab.gnome.org/GNOME/gimp".to_string();
        }
        if self.uses_krita_releases() {
            return "https://invent.kde.org/graphics/krita".to_string();
        }
        if self.uses_vlc_releases() {
            return "https://code.videolan.org/videolan/vlc".to_string();
        }
        if self.uses_inkscape_releases() {
            return "https://gitlab.com/inkscape/inkscape".to_string();
        }
        if self.uses_kdenlive_releases() {
            return "https://invent.kde.org/multimedia/kdenlive".to_string();
        }
        format!("https://github.com/{}", self.repo)
    }

    pub fn uses_wireshark_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::WIRESHARK.id, crate::curated::WIRESHARK.repo)
    }

    pub fn uses_sourceforge_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::KID3.id, crate::curated::KID3.repo)
    }

    pub fn uses_labplot_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::LABPLOT.id, crate::curated::LABPLOT.repo)
    }

    pub fn uses_tdf_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::LIBREOFFICE.id, crate::curated::LIBREOFFICE.repo)
    }

    pub fn uses_zotero_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::ZOTERO.id, crate::curated::ZOTERO.repo)
    }

    pub fn uses_blender_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::BLENDER.id, crate::curated::BLENDER.repo)
    }

    pub fn uses_gimp_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::GIMP.id, crate::curated::GIMP.repo)
    }

    pub fn uses_krita_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::KRITA.id, crate::curated::KRITA.repo)
    }

    pub fn uses_vlc_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::VLC.id, crate::curated::VLC.repo)
    }

    pub fn uses_inkscape_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::INKSCAPE.id, crate::curated::INKSCAPE.repo)
    }

    pub fn uses_kdenlive_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::KDENLIVE.id, crate::curated::KDENLIVE.repo)
    }

    pub fn uses_iterm2_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::ITERM2.id, crate::curated::ITERM2.repo)
    }

    pub fn uses_itsycal_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::ITSYCAL.id, crate::curated::ITSYCAL.repo)
    }

    pub fn uses_signal_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::SIGNAL_DESKTOP.id, crate::curated::SIGNAL_DESKTOP.repo)
    }

    pub fn uses_element_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::ELEMENT.id, crate::curated::ELEMENT.repo)
    }

    pub fn uses_firefox_releases(&self) -> bool {
        (self.id, self.repo) == (crate::curated::FIREFOX.id, crate::curated::FIREFOX.repo)
    }

    pub fn release_repository(&self) -> &'static str {
        match (self.id, self.repo) {
            ("godot-engine", "godotengine/godot") => crate::curated::GODOT_RELEASES_REPO,
            ("nextcloud-desktop", "nextcloud/desktop") => crate::curated::NEXTCLOUD_DESKTOP_RELEASES_REPO,
            _ => self.repo,
        }
    }

    /// The package format verified for this macOS application.
    pub fn mac_package_kind(&self) -> crate::PackageKind {
        if let Some(kind) = crate::standard::mac_kind(self.id) {
            kind
        } else if (self.id, self.repo) == (crate::curated::NAPS2.id, crate::curated::NAPS2.repo) {
            crate::PackageKind::MacPkg
        } else if (self.id, self.repo) == (crate::curated::RUFFLE.id, crate::curated::RUFFLE.repo) {
            crate::PackageKind::MacTarGz
        } else if (self.id, self.repo) == (crate::curated::SIGIL.id, crate::curated::SIGIL.repo) {
            crate::PackageKind::MacTarXz
        } else if self.release_repository() == crate::curated::GODOT_RELEASES_REPO
            || self.id == crate::curated::KEYCASTR.id
            || (self.id, self.repo) == (crate::curated::MACCY.id, crate::curated::MACCY.repo)
            || (self.id, self.repo) == (crate::curated::NETNEWSWIRE.id, crate::curated::NETNEWSWIRE.repo)
            || (self.id, self.repo) == (crate::curated::STELLARIUM.id, crate::curated::STELLARIUM.repo)
            || (self.id, self.repo) == (crate::curated::ALT_TAB.id, crate::curated::ALT_TAB.repo)
            || (self.id, self.repo) == (crate::curated::AMETHYST.id, crate::curated::AMETHYST.repo)
            || (self.id, self.repo) == (crate::curated::HIDDEN_BAR.id, crate::curated::HIDDEN_BAR.repo)
            || (self.id, self.repo) == (crate::curated::SWIFTBAR.id, crate::curated::SWIFTBAR.repo)
            || (self.id, self.repo) == (crate::curated::SLOTH.id, crate::curated::SLOTH.repo)
            || self.uses_iterm2_releases()
            || self.uses_itsycal_releases()
            || (self.id, self.repo) == (crate::curated::GITHUB_DESKTOP.id, crate::curated::GITHUB_DESKTOP.repo)
            || (self.id, self.repo) == (crate::curated::LOOP.id, crate::curated::LOOP.repo)
            || (self.id, self.repo) == (crate::curated::DYAD.id, crate::curated::DYAD.repo)
            || (self.id, self.repo) == (crate::curated::HAMMERSPOON.id, crate::curated::HAMMERSPOON.repo)
            || (self.id, self.repo) == (crate::curated::ICE.id, crate::curated::ICE.repo)
        {
            crate::PackageKind::MacZip
        } else {
            crate::PackageKind::Dmg
        }
    }

    /// The app's website: its page on getartcraft.com, or a community app's own site.
    pub fn website(&self) -> String {
        self.site.map_or_else(|| format!("https://getartcraft.com/apps/{}", self.id), str::to_string)
    }

    /// Whether the launcher installs this app from a `kind` package.
    pub fn installs(&self, kind: crate::PackageKind) -> bool {
        match kind {
            crate::PackageKind::Dmg
            | crate::PackageKind::MacZip
            | crate::PackageKind::MacPkg
            | crate::PackageKind::MacTarGz
            | crate::PackageKind::MacTarXz => {
                self.mac_team.is_some() && self.mac_package_kind() == kind
                    || crate::mac_consent::recipe_of(self.id, self.repo).is_some_and(|recipe| recipe.kind == kind)
            }
            _ => true,
        }
    }

    /// Whether this app runs on the given operating system.
    pub fn runs_on(&self, os: crate::Os) -> bool {
        if self.id == "handy" {
            return matches!(os, crate::Os::MacOs | crate::Os::Windows | crate::Os::Linux);
        }
        match os {
            crate::Os::FreeBsd => self.id != "artcraft",
            _ => true,
        }
    }

    /// Bundle ids this app may be installed under, current first.
    pub fn bundle_ids(&self) -> impl Iterator<Item = String> + '_ {
        let packaged = crate::mac_consent::recipe_of(self.id, self.repo).map(|recipe| recipe.bundle_id.to_owned());
        std::iter::once(self.bundle_id())
            .chain(packaged.filter(|id| *id != self.bundle_id()))
            .chain(self.former_bundles.iter().map(ToString::to_string))
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    /// The primary `.app` bundle stem on macOS (`ArtCraft` or `PhotoCraft`).
    pub fn mac_bundle_name(&self) -> &'static str {
        self.mac_bundle_name.unwrap_or(self.name)
    }

    /// Bundle stems a macOS `.app` may carry (`ArtCraft` and `ArtCraft Studio`), release name first.
    pub fn mac_bundle_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        let primary = self.mac_bundle_name();
        let packaged = crate::mac_consent::recipe_of(self.id, self.repo).map(|recipe| recipe.bundle);
        std::iter::once(primary)
            .chain(packaged.filter(move |&n| n != primary && n != self.name))
            .chain(std::iter::once(self.name).filter(move |&n| n != primary))
            .chain(self.former_names.iter().copied().filter(move |&n| n != primary && n != self.name))
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        let found = crate::hosted_catalog::apps().iter().find(|a| a.id == id);
        // Only in a build made for tests: the windows and jobs that look an app up by its id find the
        // example app too, so the tests that go through them need no change in the product (#172).
        #[cfg(any(test, feature = "test-support"))]
        let found = found.or_else(|| (id == EXAMPLE_APP_ID).then_some(&EXAMPLE_APP));
        found
    }
}

const fn app(
    id: &'static str,
    name: &'static str,
    tagline: &'static str,
    [color, ink_light, ink_dark]: [[u8; 3]; 3],
    repo: &'static str,
) -> CraftApp {
    CraftApp {
        id,
        name,
        tagline,
        color,
        ink_light,
        ink_dark,
        repo,
        former_repo: None,
        former_ids: &[],
        former_names: &[],
        mac_bundle_name: None,
        kind: AppKind::Official,
        publisher: "ArtCraft",
        msi_publisher: None,
        bundle: None,
        former_bundles: &[],
        site: None,
        mac_team: Some(ARTCRAFT_TEAM_ID),
    }
}

// The bundled suite, in website display order, then the approved community apps.
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The Apple Developer team that signs every official Craft App and ArtCraft Launcher (Learning
/// Machines LLC): the macOS side of the Windows publisher check.
pub const ARTCRAFT_TEAM_ID: &str = "DJ6XS33FX8";

/// ArtCraft's website.
pub const WEBSITE_URL: &str = "https://getartcraft.com";
/// The GitHub account every official Craft App's repository lives under. The release feed can
/// only move an app within it; a community app installs from its own repo, pinned in [`SUITE`].
pub const GITHUB_OWNER: &str = "storytold";
/// ArtCraft on GitHub: every Craft App's source.
pub const GITHUB_URL: &str = "https://github.com/storytold";
/// ArtCraft's social accounts: (service, URL). Shown as small icons, less prominent than Discord.
pub const SOCIAL: [(&str, &str); 5] = [
    ("X", "https://x.com/get_artcraft"),
    ("Instagram", "https://www.instagram.com/officialartcraftstudios"),
    ("LinkedIn", "https://www.linkedin.com/company/artcraft-ai"),
    ("YouTube", "https://www.youtube.com/@OfficialArtcraftStudios"),
    ("TikTok", "https://www.tiktok.com/@artcraft.studios"),
];

/// The ArtCraft community on Discord.
pub const DISCORD_URL: &str = "https://discord.gg/artcraft";
/// Deep link into the Discord application for the ArtCraft server invite.
pub const DISCORD_APP_URL: &str = "discord://-/invite/artcraft";

/// ArtCraft Launcher itself, described like a Craft App so it can update itself with the same
/// machinery (asset names `artcraft-launcher-<ver>-…`, bundle id `ai.storyteller.artcraft-launcher`,
/// `ArtCraft Launcher.app`). Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = CraftApp {
    publisher: "Promptica",
    msi_publisher: Some("Promptica"),
    bundle: Some("it.promptica.shiftanything"),
    mac_team: None,
    ..app(
        "artcraft-launcher",
        "Sh*ftAnything",
        "Installs and updates the Craft App Suite",
        [[0x0b, 0x0b, 0x0c], [0x0b, 0x0b, 0x0c], [0xf2, 0xf1, 0xee]],
        "lorenzotalamucci0-stack/shiftanything",
    )
};

/// The launcher's own repo, checked so it can say when a newer launcher is out.
pub const LAUNCHER_REPO: &str = "lorenzotalamucci0-stack/shiftanything";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "artcraft-launcher";

/// The example app's id and asset stem ([`EXAMPLE_APP`]).
#[cfg(any(test, feature = "test-support"))]
pub const EXAMPLE_APP_ID: &str = "examplecraft";

/// The app the tests use as an example (#172). An official app's shape, in no catalog and in no
/// list of receipts, recipes or proofs: a release nobody has cycled is always taken for it through
/// the generic rule of [`crate::platform::pick_asset`], on every system. The tests that used a real
/// app for that broke each time the real app got its receipts (#123, #163) or its proof (#149).
/// Not part of [`SUITE`]: `the_example_app_is_in_no_catalog_or_list` (below) keeps it out of every
/// list, and nothing but the tests names it. Compiled only for tests (`cfg(test)`, or the
/// `test-support` feature that the other crates' `[dev-dependencies]` turn on): no shipped binary
/// holds it. In such a build [`CraftApp::by_id`] finds it too.
#[cfg(any(test, feature = "test-support"))]
pub const EXAMPLE_APP: CraftApp = app(
    EXAMPLE_APP_ID,
    "ExampleCraft",
    "The app the tests use as an example",
    [[23, 138, 156], [16, 101, 115], [99, 197, 211]],
    "storytold/examplecraft",
);

/// A Craft App's 128 px icon (PNG), as copied from its repo into `assets/app-icons`: the UI
/// draws it, and the Linux install puts it in the desktop menu.
pub fn app_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::icon(id) {
        return Some(icon);
    }
    Some(match id {
        "neovide" => include_bytes!("../../../assets/app-icons/neovide.png"),
        "openscreen" => include_bytes!("../../../assets/app-icons/openscreen.png"),
        "opencode" => include_bytes!("../../../assets/app-icons/opencode.png"),
        "orca" => include_bytes!("../../../assets/app-icons/orca.png"),
        "dust3d" => include_bytes!("../../../assets/app-icons/dust3d.png"),
        "rawtherapee" => include_bytes!("../../../assets/app-icons/rawtherapee.png"),
        "logseq-db" => include_bytes!("../../../assets/app-icons/logseq-db.png"),
        "mister-download-manager" => include_bytes!("../../../assets/app-icons/mister-download-manager.png"),
        "openpencil" => include_bytes!("../../../assets/app-icons/openpencil.png"),
        "ultimaker-cura" => include_bytes!("../../../assets/app-icons/ultimaker-cura.png"),
        "paseo" => include_bytes!("../../../assets/app-icons/paseo.png"),
        "t3code" => include_bytes!("../../../assets/app-icons/t3code.png"),
        "voice-studio" => include_bytes!("../../../assets/app-icons/voice-studio.png"),
        "pencil2d" => include_bytes!("../../../assets/app-icons/pencil2d.png"),
        "openshot-video-editor" => include_bytes!("../../../assets/app-icons/openshot-video-editor.png"),
        "musescore" => include_bytes!("../../../assets/app-icons/musescore.png"),
        "orca-slicer" => include_bytes!("../../../assets/app-icons/orca-slicer.png"),
        "losslesscut" => include_bytes!("../../../assets/app-icons/losslesscut.png"),
        "zettlr" => include_bytes!("../../../assets/app-icons/zettlr.png"),
        "onlyoffice" => include_bytes!("../../../assets/app-icons/onlyoffice.png"),
        "audacity" => include_bytes!("../../../assets/app-icons/audacity.png"),
        "drawio" => include_bytes!("../../../assets/app-icons/drawio.png"),
        "nextcloud-desktop" => include_bytes!("../../../assets/app-icons/nextcloud-desktop.png"),
        "cryptomator" => include_bytes!("../../../assets/app-icons/cryptomator.png"),
        "joplin" => include_bytes!("../../../assets/app-icons/joplin.png"),
        "notepadnext" => include_bytes!("../../../assets/app-icons/notepadnext.png"),
        "rapidraw" => include_bytes!("../../../assets/app-icons/rapidraw.png"),
        "rustdesk" => include_bytes!("../../../assets/app-icons/rustdesk.png"),
        "activitywatch" => include_bytes!("../../../assets/app-icons/activitywatch.png"),
        "artcraft" => include_bytes!("../../../assets/app-icons/artcraft.png"),
        "photocraft" => include_bytes!("../../../assets/app-icons/photocraft.png"),
        "vectorcraft" => include_bytes!("../../../assets/app-icons/vectorcraft.png"),
        "filmcraft" => include_bytes!("../../../assets/app-icons/filmcraft.png"),
        "lightcraft" => include_bytes!("../../../assets/app-icons/lightcraft.png"),
        "pdfcraft" => include_bytes!("../../../assets/app-icons/pdfcraft.png"),
        "effectcraft" => include_bytes!("../../../assets/app-icons/effectcraft.png"),
        "anicraft" => include_bytes!("../../../assets/app-icons/anicraft.png"),
        "designcraft" => include_bytes!("../../../assets/app-icons/designcraft.png"),
        "wordcraft" => include_bytes!("../../../assets/app-icons/wordcraft.png"),
        "deckcraft" => include_bytes!("../../../assets/app-icons/deckcraft.png"),
        "gridcraft" => include_bytes!("../../../assets/app-icons/gridcraft.png"),
        "texturecraft" => include_bytes!("../../../assets/app-icons/texturecraft.png"),
        "materialcraft" => include_bytes!("../../../assets/app-icons/materialcraft.png"),
        "craft-anything" => include_bytes!("../../../assets/app-icons/craft-anything.png"),
        "solidcraft" => include_bytes!("../../../assets/app-icons/solidcraft.png"),
        "mailcraft" => include_bytes!("../../../assets/app-icons/mailcraft.png"),
        "cadcraft" => include_bytes!("../../../assets/app-icons/cadcraft.png"),
        "soundcraft" => include_bytes!("../../../assets/app-icons/soundcraft.png"),
        "figcraft" => include_bytes!("../../../assets/app-icons/figcraft.png"),
        // A community recipe: the signed catalog's row (and its icon) is never read for it.
        "umi-ocr" => include_bytes!("../../../assets/app-icons/umi-ocr.png"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_its_icon() {
        for app in &SUITE {
            let png = app_icon_png(app.id).unwrap_or_else(|| panic!("no icon for {}", app.id));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} icon isn't a PNG", app.id);
        }
        assert!(app_icon_png("notacraft").is_none());
    }

    /// Every catalog entry must have a distinct lookup key.
    #[test]
    fn suite_has_nineteen_apps_with_unique_ids() {
        assert_eq!(SUITE.len(), 19);
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            // `Craft Anything` is `craft-anything`.
            assert_eq!(a.name.to_lowercase().replace(' ', "-"), a.id);
            match a.kind {
                AppKind::Official => assert_eq!(a.repo, format!("storytold/{}", a.id)),
                AppKind::Community => assert!(!a.repo.starts_with("storytold/"), "{} is community", a.id),
            }
        }
    }

    /// The separate Nightly roster is exactly the apps the checked-in registry
    /// (`craft-nightly-registry/v1`, copied from craft-common-actions) gives Nightly targets to.
    /// A registry change that adds or drops an app then fails this test in review instead of
    /// silently changing which stable updater leaves Nightly copies alone.
    #[test]
    fn the_separate_nightly_roster_is_the_registrys_apps_with_targets() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../native/tests/fixtures/nightly-apps.json");
        let registry: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))).unwrap();
        let apps = registry["apps"].as_object().unwrap_or_else(|| panic!("{path} has no apps table"));
        let mut expected: Vec<(&str, &str)> = apps
            .iter()
            .filter(|(_, entry)| entry["targets"].as_array().is_some_and(|targets| !targets.is_empty()))
            .map(|(id, entry)| (id.as_str(), entry["repository"].as_str().unwrap_or_else(|| panic!("{id} has no repository"))))
            .collect();
        expected.sort_unstable();
        let mut roster: Vec<(&str, &str)> = SEPARATE_NIGHTLY_CHANNELS.to_vec();
        roster.sort_unstable();
        assert_eq!(roster, expected, "the Nightly roster and the registry's targets disagree");
        for (id, repository) in roster {
            let app = CraftApp::by_id(id).unwrap_or_else(|| panic!("{id} is not in the catalog"));
            assert!(app.kind == AppKind::Official && app.repo == repository, "{id} is not the official {repository} app");
            assert!(app.has_separate_nightly_channel(), "{id} is in the roster but not the channel lookup");
        }
    }

    #[test]
    fn locally_uncensored_keeps_its_linux_menu_entry_after_the_mac_bundle_id() {
        let app = crate::curated::LOCALLY_UNCENSORED;
        assert_ne!(app.bundle_id(), "ai.storyteller.locally-uncensored");
        assert_eq!(app.linux_desktop_id(), "ai.storyteller.locally-uncensored");
    }

    #[test]
    fn solidcraft_is_a_community_app_with_its_own_bundle_id() {
        let sc = CraftApp::by_id("solidcraft").unwrap();
        assert_eq!(sc.kind, AppKind::Community);
        assert_eq!(sc.repo, "tangency-labs/solidcraft");
        assert_eq!(sc.bundle_id(), "io.tangencylabs.solidcraft");
        assert_eq!(sc.bundle_ids().collect::<Vec<_>>(), ["io.tangencylabs.solidcraft", "ai.storyteller.solidcraft", "ai.storyteller.solvecraft"]);
        assert_eq!(CraftApp::by_id("gridcraft").unwrap().bundle_id(), "ai.storyteller.gridcraft");
        assert_eq!(CraftApp::by_id("gridcraft").unwrap().kind, AppKind::Official);
        assert_eq!(sc.website(), "https://solidcraft.io");
        assert!(sc.installs(crate::PackageKind::Dmg) && sc.installs(crate::PackageKind::Msi) && sc.installs(crate::PackageKind::Flatpak));
        assert_eq!(sc.mac_team, Some("G5QA5U5X2S"));
        assert_eq!(CraftApp::by_id("gridcraft").unwrap().mac_team, Some(ARTCRAFT_TEAM_ID));
    }

    #[test]
    fn mailcraft_is_a_community_app_not_installed_on_mac() {
        let mc = CraftApp::by_id("mailcraft").unwrap();
        assert_eq!(mc.kind, AppKind::Community);
        assert_eq!((mc.repo, mc.former_repo), ("UCSLabs/mailcraft", Some("UCS-Care-Group/mailcraft")));
        assert_eq!(mc.bundle_id(), "io.github.billsecond.mailcraft");
        assert_eq!(mc.website(), "https://mailcraft.work");
        assert!(!mc.installs(crate::PackageKind::Dmg));
        assert!(mc.installs(crate::PackageKind::Msi) && mc.installs(crate::PackageKind::Flatpak));
    }

    #[test]
    fn texturecraft_is_an_official_app() {
        let app = CraftApp::by_id("texturecraft").unwrap();
        assert_eq!(app.kind, AppKind::Official);
        assert_eq!(app.repo, "storytold/texturecraft");
        assert_eq!(app.bundle_id(), "ai.storyteller.texturecraft");
        assert_eq!(app.website(), "https://getartcraft.com/apps/texturecraft");
        assert_eq!(app.mac_team, Some(ARTCRAFT_TEAM_ID));
    }

    #[test]
    fn materialcraft_is_an_official_app() {
        let app = CraftApp::by_id("materialcraft").unwrap();
        assert_eq!(app.kind, AppKind::Official);
        assert_eq!(app.repo, "storytold/materialcraft");
        assert_eq!(app.bundle_id(), "ai.storyteller.materialcraft");
        assert_eq!(app.website(), "https://getartcraft.com/apps/materialcraft");
        assert_eq!(app.mac_team, Some(ARTCRAFT_TEAM_ID));
    }

    #[test]
    fn anicraft_is_an_official_app() {
        let app = CraftApp::by_id("anicraft").expect("anicraft");
        assert_eq!(
            (app.kind, app.repo, app.bundle_id(), app.mac_team),
            (AppKind::Official, "storytold/anicraft", "ai.storyteller.anicraft".into(), Some(ARTCRAFT_TEAM_ID))
        );
        assert_eq!(app.website(), "https://github.com/storytold/anicraft");
    }

    #[test]
    fn craft_anything_is_an_official_app() {
        let ca = CraftApp::by_id("craft-anything").unwrap();
        assert_eq!(ca.kind, AppKind::Official);
        assert_eq!(ca.repo, "storytold/craft-anything");
        assert_eq!(ca.bundle_id(), "ai.storyteller.craft-anything");
        assert_eq!(ca.website(), "https://getartcraft.com/apps/craft-anything");
        assert_eq!(ca.mac_team, Some(ARTCRAFT_TEAM_ID));
    }

    #[test]
    fn pdfcraft_also_answers_to_printcraft() {
        let pdf = CraftApp::by_id("pdfcraft").unwrap();
        assert_eq!(pdf.stems().collect::<Vec<_>>(), ["pdfcraft", "printcraft"]);
        assert_eq!(pdf.names().collect::<Vec<_>>(), ["PdfCraft", "PrintCraft"]);
        assert_eq!(pdf.website(), "https://getartcraft.com/apps/pdfcraft");
        assert_eq!(CraftApp::by_id("wordcraft").unwrap().website(), "https://getartcraft.com/apps/wordcraft");
    }

    /// Apps can specify custom macOS bundle names and platform support.
    #[test]
    fn mac_bundle_names_and_platform_support() {
        let photo = CraftApp::by_id("photocraft").unwrap();
        assert_eq!(photo.mac_bundle_name(), "PhotoCraft");
        assert_eq!(photo.mac_bundle_names().collect::<Vec<_>>(), ["PhotoCraft"]);
        assert!(photo.runs_on(crate::Os::FreeBsd));
        assert!(photo.runs_on(crate::Os::Linux));
        assert!(photo.runs_on(crate::Os::MacOs));
        assert!(photo.runs_on(crate::Os::Windows));

        let custom = CraftApp {
            former_names: &["ArtCraft"],
            mac_bundle_name: Some("ArtCraft"),
            ..app(
                "artcraft",
                "ArtCraft Studio",
                "AI image and video creation",
                [[47, 123, 245], [26, 91, 196], [127, 176, 255]],
                "storytold/artcraft",
            )
        };
        assert_eq!(custom.mac_bundle_name(), "ArtCraft");
        assert_eq!(custom.mac_bundle_names().collect::<Vec<_>>(), ["ArtCraft", "ArtCraft Studio"]);
        assert!(!custom.runs_on(crate::Os::FreeBsd));
        assert!(custom.runs_on(crate::Os::Linux));
        assert!(custom.runs_on(crate::Os::MacOs));
        assert!(custom.runs_on(crate::Os::Windows));
    }

    /// `EXAMPLE_APP` is in no catalog, no signed list, no page and no table of receipts, recipes or
    /// proofs (#172): the lists a real app enters when it gets a cycle or a proof, which is what
    /// broke the tests that used a real app as their example. The data files are read as text: an
    /// entry always names its id in quotes.
    #[test]
    fn the_example_app_is_in_no_catalog_or_list() {
        let id = EXAMPLE_APP.id;
        assert!(!SUITE.iter().any(|app| app.id == id), "the public catalog");
        assert!(!crate::curated::NATIVE_APPS.iter().any(|app| app.id == id), "the native recipes");
        assert!(
            crate::hosted_catalog::apps().iter().all(|app| app.id != id)
                && !crate::hosted_catalog::apps().iter().any(|app| app.repo == EXAMPLE_APP.repo),
            "the runtime catalog, by id and by repo"
        );
        assert!(crate::details::AppDetails::by_id(id).is_none(), "it has no page");
        assert!(crate::curated::bundled().iter().all(|card| card.id != id), "the signed cards (what the MCP server, search_apps and the pages read)");
        for (name, apps) in [
            ("mac receipts", crate::mac_receipts::APPS),
            ("mac exemptions", crate::mac_receipts::EXEMPT),
            ("linux receipts", crate::linux_receipts::APPS),
            ("linux exemptions", crate::linux_receipts::EXEMPT),
        ] {
            assert!(!apps.iter().any(|(app, _)| *app == id), "{name}");
        }
        assert!(crate::release::windows_msi_recipe(id).is_none(), "the Windows MSI recipes");
        assert!(crate::release::mac_receipt_repo(id).is_none(), "mac disk images with a receipt");
        assert!(crate::release::linux_receipt_repo(id).is_none(), "Linux AppImages with a receipt");
        assert!(crate::release::qualified_mac_dmg_recipe(&[id]).is_none(), "the qualified macOS images");
        assert!(crate::release::qualified_linux_appimage_recipe(&[id]).is_none(), "the qualified Linux AppImages");
        assert!(crate::linux_lot::recipe(&[id]).is_none(), "the Linux lot");
        assert!(crate::linux_lot::recipe_of(id, EXAMPLE_APP.repo).is_none(), "the Linux lot, by repo");
        assert!(!crate::flathub::IDS.contains(&id), "the Flathub routes");
        assert!(!SEPARATE_NIGHTLY_CHANNELS.iter().any(|(app, _)| *app == id), "the Nightly roster");
        assert!(!crate::platform::VERIFIED_SYSTEMS.iter().any(|(app, _)| *app == id), "the verified systems (#149)");
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (what, path) in [
            ("the public catalog file", manifest.join("catalog.toml")),
            ("the signed cards file", manifest.join("curated.json")),
            ("the signed hosted catalog", manifest.join("tests/fixtures/hosted-catalog.toml")),
            ("the verified list", manifest.join("../../apps/shiftanything-tauri-proof/verified-platforms.json")),
            ("the catalog edition", manifest.join("../../apps/shiftanything-tauri-proof/catalog-edition.json")),
            ("the Nightly registry", manifest.join("../native/tests/fixtures/nightly-apps.json")),
        ] {
            let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {}: {error}", what, path.display()));
            assert!(!text.contains(id), "{what} names {id}: {}", path.display());
        }
        let pages = manifest.join("../../apps/shiftanything-tauri-proof/frontend");
        let mut checked = 0;
        let mut folders = vec![pages.clone()];
        while let Some(folder) = folders.pop() {
            let entries = std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
            for entry in entries {
                let path = entry.unwrap_or_else(|error| panic!("{}: {error}", folder.display())).path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                if path.extension().is_none_or(|ext| ext != "js" && ext != "html" && ext != "json") {
                    continue;
                }
                checked += 1;
                let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                assert!(!text.contains(id), "the generated pages name {id}: {}", path.display());
            }
        }
        assert!(checked > 0, "no generated page was read under {}", pages.display());
    }

    /// A release nobody has cycled is taken for `EXAMPLE_APP` through the generic rule on every
    /// system, today and after any real app gets its receipts or its proof: that is what the tests
    /// use it for. Red the day `examplecraft` enters any table in `platform.rs` or `release.rs`.
    #[test]
    fn the_example_app_takes_a_made_up_package_through_the_generic_rule_on_every_system() {
        use crate::platform::{has_package_for, pick_asset, recipe_platform_verified, reviewed_recipe_on};
        let id = EXAMPLE_APP.id;
        assert!(
            EXAMPLE_APP.installs(crate::PackageKind::Dmg)
                && EXAMPLE_APP.installs(crate::PackageKind::Msi)
                && EXAMPLE_APP.installs(crate::PackageKind::AppImage)
        );
        assert!(!EXAMPLE_APP.has_separate_nightly_channel());
        let names = [
            "examplecraft-0.5.0-macos-universal.dmg",
            "examplecraft-0.5.0-windows-x64.msi",
            "examplecraft-0.5.0-windows-x64-portable.zip",
            "examplecraft-0.5.0-linux-x86_64.AppImage",
            "examplecraft-0.5.0-linux-aarch64.AppImage",
            "examplecraft-0.5.0-linux-riscv64.tar.gz",
            "examplecraft-0.5.0-freebsd-x86_64.tar.gz",
            "examplecraft-0.5.0-freebsd-aarch64.tar.gz",
        ];
        let assets = names
            .iter()
            .map(|&name| crate::Asset {
                name: name.to_owned(),
                size: 1 << 20,
                url: format!("https://github.com/{}/releases/download/v0.5.0/{}", EXAMPLE_APP.repo, name),
                sha256: None,
            })
            .collect();
        let release = crate::Release { tag: "v0.5.0".into(), version: crate::version::parse("0.5.0"), assets, ..crate::Release::default() };
        for (os, arch, token) in [
            (crate::Os::MacOs, crate::Arch::Arm64, "macos-universal"),
            (crate::Os::MacOs, crate::Arch::X64, "macos-universal"),
            (crate::Os::Windows, crate::Arch::X64, "windows-x64"),
            (crate::Os::Windows, crate::Arch::Arm64, "windows-x64"),
            (crate::Os::Linux, crate::Arch::X64, "linux-x86_64"),
            (crate::Os::Linux, crate::Arch::Arm64, "linux-aarch64"),
            (crate::Os::Linux, crate::Arch::Riscv64, "linux-riscv64"),
            (crate::Os::FreeBsd, crate::Arch::X64, "freebsd-x86_64"),
            (crate::Os::FreeBsd, crate::Arch::Arm64, "freebsd-aarch64"),
        ] {
            let platform = crate::Platform { os, arch };
            assert!(recipe_platform_verified(&[id], platform), "{platform:?}: the generic recipe is verified on every system");
            assert!(!reviewed_recipe_on(&[id], platform), "{platform:?}: no reviewed recipe, so no receipt is ever asked for");
            let (asset, _) = pick_asset(&release, &[id], platform, platform.download_kinds())
                .unwrap_or_else(|| panic!("{platform:?}: a made-up package is taken"));
            assert!(asset.name.contains(token), "{platform:?}: took {}", asset.name);
            assert!(has_package_for(&EXAMPLE_APP, &release, platform), "{platform:?}");
        }
        assert!(
            crate::platform::offered_on(id, &[id], crate::Platform { os: crate::Os::Linux, arch: crate::Arch::X64 }),
            "its card may offer an install"
        );
        assert!(app_icon_png(id).is_none(), "no icon is kept for it: the launcher never shows it");
    }
}
