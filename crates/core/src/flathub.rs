//! Reviewed Flathub identity and target scope for the launcher.
use crate::{Arch, Os, Platform, curated::App};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Default, Deserialize)]
struct CatalogRoutes {
    #[serde(default)]
    catalogo: BTreeMap<String, CatalogRoute>,
}

#[derive(Deserialize)]
struct CatalogRoute {
    flatpak: String,
    repo: String,
}

static CATALOG: LazyLock<CatalogRoutes> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../tools/flathub_verificati.json")).unwrap_or_default());

/// Routes reviewed by the catalog tool and shipped with this version of the launcher.
pub fn catalog_ids() -> impl Iterator<Item = &'static str> {
    CATALOG.catalogo.keys().map(String::as_str)
}

pub fn catalog_flatpak_id(app: &App) -> Option<&'static str> {
    catalog_identity(&CATALOG, app)
}

fn catalog_identity<'a>(routes: &'a CatalogRoutes, app: &App) -> Option<&'a str> {
    let route = routes.catalogo.get(&app.id)?;
    let id = &route.flatpak;
    if app.remote || app.delivery != "desktop" || app.repo.trim_end_matches('/') != route.repo.trim_end_matches('/') {
        return None;
    }
    app.distribution
        .iter()
        .any(|channel| {
            channel.platform == "linux"
                && channel.manager == "flatpak"
                && channel.id == *id
                && channel.source == format!("https://flathub.org/apps/{id}")
        })
        .then_some(id.as_str())
}

pub fn catalog_commit(app: &str, flatpak_id: &str) -> Option<String> {
    crate::auto_check::catalog_flathub_commit(app, flatpak_id)
}

pub const RECIPES: [(&str, &str); 226] = [
    ("kopia", "io.kopia.KopiaUI"),
    ("parabolic", "org.nickvision.tubeconverter"),
    ("siyuan", "org.b3log.siyuan"),
    ("olive", "org.olivevideoeditor.Olive"),
    ("raspberry-pi-imager", "org.raspberrypi.rpi-imager"),
    ("jasp", "org.jaspstats.JASP"),
    ("gnome-calculator", "org.gnome.Calculator"),
    ("gnome-text-editor", "org.gnome.TextEditor"),
    ("loupe", "org.gnome.Loupe"),
    ("papers", "org.gnome.Papers"),
    ("krita", "org.kde.krita"),
    ("obs", "com.obsproject.Studio"),
    ("celluloid", "io.github.celluloid_player.Celluloid"),
    ("gimp", "org.gimp.GIMP"),
    ("inks", "org.inkscape.Inkscape"),
    ("kdenlive", "org.kde.kdenlive"),
    ("pika-backup", "org.gnome.World.PikaBackup"),
    ("tenacity", "org.tenacityaudio.Tenacity"),
    ("peazip", "io.github.peazip.PeaZip"),
    ("pinta", "com.github.PintaProject.Pinta"),
    ("keepassxc", "org.keepassxc.KeePassXC"),
    ("xournal", "com.github.xournalpp.xournalpp"),
    ("libreoffice", "org.libreoffice.LibreOffice"),
    ("pdfarranger", "com.github.jeromerobert.pdfarranger"),
    ("okular", "org.kde.okular"),
    ("flameshot", "org.flameshot.Flameshot"),
    ("handbrake", "fr.handbrake.ghb"),
    ("shotcut", "org.shotcut.Shotcut"),
    ("free", "org.freecad.FreeCAD"),
    ("d-j-dup-backups", "org.gnome.DejaDup"),
    ("rnote", "com.github.flxzt.rnote"),
    ("mixxx-dj-software", "org.mixxx.Mixxx"),
    ("cherrytree", "net.giuspen.cherrytree"),
    ("foliate", "com.github.johnfactotum.Foliate"),
    ("pdf4qt", "io.github.JakubMelka.Pdf4qt"),
    ("gnome-calendar", "org.gnome.Calendar"),
    ("qownnotes", "org.qownnotes.QOwnNotes"),
    ("qview", "com.interversehq.qView"),
    ("czkawka", "com.github.qarmin.czkawka"),
    ("drawpile", "net.drawpile.drawpile"),
    ("kid3", "org.kde.kid3"),
    ("super-productivity", "com.super_productivity.SuperProductivity"),
    ("kate", "org.kde.kate"),
    ("ark", "org.kde.ark"),
    ("filelight", "org.kde.filelight"),
    ("glaxnimate", "org.kde.glaxnimate"),
    ("evolution", "org.gnome.Evolution"),
    ("freac", "org.freac.freac"),
    ("gcompris", "org.kde.gcompris"),
    ("simple-scan", "org.gnome.SimpleScan"),
    ("gnome-clocks", "org.gnome.clocks"),
    ("apostrophe", "org.gnome.gitlab.somas.Apostrophe"),
    ("librepcb", "org.librepcb.LibrePCB"),
    ("subtitlecomposer", "org.kde.subtitlecomposer"),
    ("qalculate", "io.github.Qalculate"),
    ("shotwell", "org.gnome.Shotwell"),
    ("remmina", "org.remmina.Remmina"),
    ("labplot", "org.kde.labplot"),
    ("upscayl", "org.upscayl.Upscayl"),
    ("db-browser-for-sqlite", "org.sqlitebrowser.sqlitebrowser"),
    ("showtime", "org.gnome.Showtime"),
    ("ruffle", "rs.ruffle.Ruffle"),
    ("tux-paint", "org.tuxpaint.Tuxpaint"),
    ("dolphin", "org.kde.dolphin"),
    ("synfig-studio", "org.synfig.SynfigStudio"),
    ("kicad", "org.kicad.KiCad"),
    ("strawberry-music-player", "org.strawberrymusicplayer.strawberry"),
    ("builder", "org.gnome.Builder"),
    ("digikam", "org.kde.digikam"),
    ("icon-library", "org.gnome.design.IconLibrary"),
    ("trilium", "org.triliumnotes.Trilium"),
    ("friction", "graphics.friction.Friction"),
    ("vokoscreenng", "com.github.vkohaupt.vokoscreenNG"),
    ("firefox", "org.mozilla.firefox"),
    ("vscodium", "com.vscodium.codium"),
    ("librecad", "org.librecad.librecad"),
    ("gnucash", "org.gnucash.GnuCash"),
    ("rssguard", "io.github.martinrotter.rssguard"),
    ("nomacs", "org.nomacs.ImageLounge"),
    ("seamly", "io.seamly.seamly2d"),
    ("flatseal", "com.github.tchx84.Flatseal"),
    ("anki", "net.ankiweb.Anki"),
    ("evince", "org.gnome.Evince"),
    ("qgis", "org.qgis.qgis"),
    ("gnome-maps", "org.gnome.Maps"),
    ("logseq", "com.logseq.Logseq"),
    ("leocad", "org.leocad.LeoCAD"),
    ("appflowy", "io.appflowy.AppFlowy"),
    ("zen", "app.zen_browser.zen"),
    ("openra", "net.openra.OpenRA"),
    ("openscad", "org.openscad.OpenSCAD"),
    ("stellarium", "org.stellarium.Stellarium"),
    ("qbittorrent", "org.qbittorrent.qBittorrent"),
    ("copyq", "com.github.hluk.copyq"),
    ("floorp", "one.ablaze.floorp"),
    ("prusaslicer", "com.prusa3d.PrusaSlicer"),
    ("bottles", "com.usebottles.bottles"),
    ("mumble", "info.mumble.Mumble"),
    ("headlamp", "io.kinvolk.Headlamp"),
    ("blockbench", "net.blockbench.Blockbench"),
    ("kando", "menu.kando.Kando"),
    ("ente-auth", "io.ente.auth"),
    ("virt-manager", "org.virt_manager.virt-manager"),
    ("nicotine", "org.nicotine_plus.Nicotine"),
    ("flowblade", "io.github.jliljebl.Flowblade"),
    ("godot-engine", "org.godotengine.Godot"),
    ("gpt4all", "io.gpt4all.gpt4all"),
    ("dbeaver-ce", "io.dbeaver.DBeaverCommunity"),
    ("jan", "ai.jan.Jan"),
    ("lapce", "dev.lapce.lapce"),
    ("scummvm", "org.scummvm.ScummVM"),
    ("dosbox-staging", "io.github.dosbox-staging"),
    ("video-downloader", "com.github.unrud.VideoDownloader"),
    ("pixelorama", "com.orama_interactive.Pixelorama"),
    ("zotero", "org.zotero.Zotero"),
    ("color-palette", "org.gnome.design.Palette"),
    ("video-trimmer", "org.gnome.gitlab.YaLTeR.VideoTrimmer"),
    ("gnome-connections", "org.gnome.Connections"),
    ("gnome-contacts", "org.gnome.Contacts"),
    ("onionshare", "org.onionshare.OnionShare"),
    ("tokodon", "org.kde.tokodon"),
    ("neochat", "org.kde.neochat"),
    ("workbench", "re.sonny.Workbench"),
    ("jami", "net.jami.Jami"),
    ("furnace", "org.tildearrow.furnace"),
    ("gromit", "net.christianbeier.Gromit-MPX"),
    ("koko", "org.kde.koko"),
    ("jitsi-meet", "org.jitsi.jitsi-meet"),
    ("musicbrainz-picard", "org.musicbrainz.Picard"),
    ("kstars", "org.kde.kstars"),
    ("freetube", "io.freetubeapp.FreeTube"),
    ("sigil", "com.sigil_ebook.Sigil"),
    ("dosbox-x", "com.dosbox_x.DOSBox-X"),
    ("jellyfin-desktop", "org.jellyfin.JellyfinDesktop"),
    ("cloudcompare", "org.cloudcompare.CloudCompare"),
    ("ungoogled-chromium", "io.github.ungoogled_software.ungoogled_chromium"),
    ("kooha", "io.github.seadve.Kooha"),
    ("vorta", "com.borgbase.Vorta"),
    ("fragments", "de.haeckerfelix.Fragments"),
    ("darktable", "org.darktable.Darktable"),
    ("element", "im.riot.Riot"),
    ("saber", "com.adilhanney.saber"),
    ("live-captions", "net.sapples.LiveCaptions"),
    ("nuclear", "com.nuclearplayer.Nuclear"),
    ("ksnip", "org.ksnip.ksnip"),
    ("normcap", "com.github.dynobo.normcap"),
    ("moonlight", "com.moonlight_stream.Moonlight"),
    ("transmission", "com.transmissionbt.Transmission"),
    ("libresprite", "com.github.libresprite.LibreSprite"),
    ("mesh-lab", "net.meshlab.MeshLab"),
    ("lmms", "io.lmms.LMMS"),
    ("surge-xt", "org.surge_synth_team.surge-xt"),
    ("snapshot", "org.gnome.Snapshot"),
    ("fractal", "org.gnome.Fractal"),
    ("kontact", "org.kde.kontact"),
    ("mission-center", "io.missioncenter.MissionCenter"),
    ("gnome-boxes", "org.gnome.Boxes"),
    ("gnome-sound-recorder", "org.gnome.SoundRecorder"),
    ("librewolf", "io.gitlab.librewolf-community"),
    ("secrets", "org.gnome.World.Secrets"),
    ("bazaar", "io.github.kolunmi.Bazaar"),
    ("kbackup", "org.kde.kbackup"),
    ("gnu-octave", "org.octave.Octave"),
    ("money-manager-ex", "org.moneymanagerex.MMEX"),
    ("openboard", "ch.openboard.OpenBoard"),
    ("solvespace", "com.solvespace.SolveSpace"),
    ("pitivi", "org.pitivi.Pitivi"),
    ("actual", "com.actualbudget.actual"),
    ("natron", "fr.natron.Natron"),
    ("hydrus", "io.github.hydrusnetwork.hydrus"),
    ("mpv", "io.mpv.Mpv"),
    ("openttd", "org.openttd.OpenTTD"),
    ("zed", "dev.zed.Zed"),
    ("zim", "org.zim_wiki.Zim"),
    ("hydrogen", "org.hydrogenmusic.Hydrogen"),
    ("goxel", "io.github.guillaumechereau.Goxel"),
    ("calibre", "com.calibre_ebook.calibre"),
    ("famistudio", "org.famistudio.FamiStudio"),
    ("ardour", "org.ardour.Ardour"),
    ("easyeffects", "com.github.wwmm.easyeffects"),
    ("simplex-chat", "chat.simplex.simplex"),
    ("sonobus", "net.sonobus.SonoBus"),
    ("carla", "studio.kx.carla"),
    ("bleachbit", "org.bleachbit.BleachBit"),
    ("deskflow", "org.deskflow.deskflow"),
    ("opentoonz", "io.github.OpenToonz"),
    ("audacious", "org.atheme.audacious"),
    ("freeplane", "org.freeplane.App"),
    ("fontforge", "org.fontforge.FontForge"),
    ("material-maker", "io.github.RodZill4.Material-Maker"),
    ("geany", "org.geany.Geany"),
    ("scribus", "net.scribus.Scribus"),
    ("frescobaldi", "org.frescobaldi.Frescobaldi"),
    ("rhythmbox", "org.gnome.Rhythmbox3"),
    ("frog", "com.github.tenderowl.frog"),
    ("qtractor", "org.rncbc.qtractor"),
    ("passwords-and-keys", "org.gnome.seahorse.Application"),
    ("bespoke-synth", "com.bespokesynth.BespokeSynth"),
    ("zulip", "org.zulip.Zulip"),
    ("vlc", "org.videolan.VLC"),
    ("blender", "org.blender.Blender"),
    ("mullvad-browser", "net.mullvad.MullvadBrowser"),
    ("alpaca", "com.jeffser.Alpaca"),
    ("jamovi", "org.jamovi.jamovi"),
    ("lazpaint", "io.github.bgrabitmap.LazPaint"),
    ("mandelbulber", "com.github.buddhi1980.mandelbulber2"),
    ("scilab", "org.scilab.Scilab"),
    ("sweethome3d", "com.sweethome3d.Sweethome3d"),
    ("file-roller", "org.gnome.FileRoller"),
    ("abiword", "com.abisource.AbiWord"),
    ("drawing", "com.github.maoschanz.drawing"),
    ("filezilla", "org.filezillaproject.Filezilla"),
    ("geary", "org.gnome.Geary"),
    ("homebank", "fr.free.Homebank"),
    ("liferea", "net.sourceforge.liferea"),
    ("warehouse", "io.github.flattool.Warehouse"),
    ("wxmaxima", "io.github.wxmaxima_developers.wxMaxima"),
    ("bruno", "com.usebruno.Bruno"),
    ("cutter", "re.rizin.cutter"),
    ("trayscale", "dev.deedles.Trayscale"),
    ("opentabletdriver", "net.opentabletdriver.OpenTabletDriver"),
    ("angryip", "org.angryip.ipscan"),
    ("wireshark", "org.wireshark.Wireshark"),
    ("openrgb", "org.openrgb.OpenRGB"),
    ("yubico-authenticator", "com.yubico.yubioath"),
    ("speech-note", "net.mkiol.SpeechNote"),
];

pub const IDS: [&str; RECIPES.len()] = {
    let mut ids = [""; RECIPES.len()];
    let mut index = 0;
    while index < RECIPES.len() {
        ids[index] = RECIPES[index].0;
        index += 1;
    }
    ids
};

pub fn supported(id: &str, platform: Platform) -> bool {
    platform.os == Os::Linux
        && platform.arch == Arch::X64
        && (IDS.contains(&id)
            || (CATALOG.catalogo.contains_key(id)
                && crate::curated::bundled().iter().find(|app| app.id == id).and_then(catalog_flatpak_id).is_some()))
}

pub fn approved_catalog_identity(app: &App) -> bool {
    if app.remote {
        return false;
    }
    let upstream = match app.id.as_str() {
        "kopia" => "https://github.com/kopia/kopia",
        "parabolic" => "https://github.com/NickvisionApps/Parabolic",
        "gnome-calculator" => "https://gitlab.gnome.org/GNOME/gnome-calculator",
        "gnome-text-editor" => "https://gitlab.gnome.org/GNOME/gnome-text-editor",
        "loupe" => "https://gitlab.gnome.org/GNOME/loupe",
        "papers" => "https://gitlab.gnome.org/GNOME/papers",
        "krita" => "https://invent.kde.org/graphics/krita",
        "obs" => "https://github.com/obsproject/obs-studio",
        "celluloid" => "https://github.com/celluloid-player/celluloid",
        "gimp" => "https://gitlab.gnome.org/GNOME/gimp",
        "inks" => "https://gitlab.com/inkscape/inkscape",
        "kdenlive" => "https://invent.kde.org/multimedia/kdenlive",
        "pika-backup" => "https://gitlab.gnome.org/World/pika-backup",
        "tenacity" => "https://codeberg.org/tenacityteam/tenacity",
        "peazip" => "https://github.com/peazip/PeaZip",
        "pinta" => "https://github.com/PintaProject/Pinta",
        "keepassxc" => "https://github.com/keepassxreboot/keepassxc",
        "xournal" => "https://github.com/xournalpp/xournalpp",
        "libreoffice" => "https://git.libreoffice.org/core",
        "pdfarranger" => "https://github.com/pdfarranger/pdfarranger",
        "okular" => "https://invent.kde.org/graphics/okular",
        "flameshot" => "https://github.com/flameshot-org/flameshot",
        "handbrake" => "https://github.com/HandBrake/HandBrake",
        "shotcut" => "https://github.com/mltframework/shotcut",
        "free" => "https://github.com/FreeCAD/FreeCAD",
        "d-j-dup-backups" => "https://gitlab.gnome.org/World/deja-dup",
        "rnote" => "https://github.com/flxzt/rnote",
        "mixxx-dj-software" => "https://github.com/mixxxdj/mixxx",
        "cherrytree" => "https://github.com/giuspen/cherrytree",
        "foliate" => "https://github.com/johnfactotum/foliate",
        "pdf4qt" => "https://github.com/JakubMelka/PDF4QT",
        "gnome-calendar" => "https://gitlab.gnome.org/GNOME/gnome-calendar",
        "qownnotes" => "https://github.com/pbek/QOwnNotes",
        "qview" => "https://github.com/jurplel/qView",
        "czkawka" => "https://github.com/qarmin/czkawka",
        "drawpile" => "https://github.com/drawpile/Drawpile",
        "kid3" => "https://invent.kde.org/multimedia/kid3",
        "super-productivity" => "https://github.com/super-productivity/super-productivity",
        "kate" => "https://invent.kde.org/utilities/kate",
        "ark" => "https://invent.kde.org/utilities/ark",
        "filelight" => "https://invent.kde.org/utilities/filelight",
        "glaxnimate" => "https://invent.kde.org/graphics/glaxnimate",
        "evolution" => "https://gitlab.gnome.org/GNOME/evolution",
        "freac" => "https://github.com/enzo1982/freac",
        "gcompris" => "https://invent.kde.org/education/gcompris",
        "simple-scan" => "https://gitlab.gnome.org/GNOME/simple-scan",
        "gnome-clocks" => "https://gitlab.gnome.org/GNOME/gnome-clocks",
        "apostrophe" => "https://gitlab.gnome.org/World/apostrophe",
        "librepcb" => "https://github.com/LibrePCB/LibrePCB",
        "subtitlecomposer" => "https://invent.kde.org/multimedia/subtitlecomposer",
        "qalculate" => "https://github.com/Qalculate/qalculate-gtk",
        "shotwell" => "https://gitlab.gnome.org/GNOME/shotwell",
        "remmina" => "https://gitlab.com/Remmina/Remmina",
        "labplot" => "https://invent.kde.org/education/labplot",
        "upscayl" => "https://github.com/upscayl/upscayl",
        "db-browser-for-sqlite" => "https://github.com/sqlitebrowser/sqlitebrowser",
        "showtime" => "https://gitlab.gnome.org/GNOME/showtime",
        "ruffle" => "https://github.com/ruffle-rs/ruffle",
        "tux-paint" => "https://sourceforge.net/p/tuxpaint/tuxpaint/ci/master/tree",
        "dolphin" => "https://invent.kde.org/system/dolphin",
        "synfig-studio" => "https://github.com/synfig/synfig",
        "kicad" => "https://gitlab.com/kicad/code/kicad",
        "strawberry-music-player" => "https://github.com/strawberrymusicplayer/strawberry",
        "builder" => "https://gitlab.gnome.org/GNOME/gnome-builder",
        "digikam" => "https://invent.kde.org/graphics/digikam",
        "icon-library" => "https://gitlab.gnome.org/World/design/icon-library",
        "trilium" => "https://github.com/TriliumNext/Trilium",
        "friction" => "https://github.com/friction2d/friction",
        "vokoscreenng" => "https://github.com/vkohaupt/vokoscreenNG",
        "firefox" => "https://github.com/mozilla-firefox/firefox",
        "vscodium" => "https://github.com/VSCodium/vscodium",
        "librecad" => "https://github.com/LibreCAD/LibreCAD",
        "gnucash" => "https://github.com/Gnucash/gnucash",
        "rssguard" => "https://github.com/martinrotter/rssguard",
        "nomacs" => "https://github.com/nomacs/nomacs",
        "seamly" => "https://github.com/FashionFreedom/Seamly2D",
        "flatseal" => "https://github.com/tchx84/Flatseal",
        "anki" => "https://github.com/ankitects/anki",
        "evince" => "https://gitlab.gnome.org/GNOME/evince",
        "qgis" => "https://github.com/qgis/QGIS",
        "gnome-maps" => "https://gitlab.gnome.org/GNOME/gnome-maps",
        "logseq" => "https://github.com/logseq/logseq",
        "leocad" => "https://github.com/leozide/leocad",
        "appflowy" => "https://github.com/AppFlowy-IO/AppFlowy",
        "zen" => "https://github.com/zen-browser/desktop",
        "openttd" => "https://github.com/OpenTTD/OpenTTD",
        "zed" => "https://github.com/zed-industries/zed",
        "zim" => "https://github.com/zim-desktop-wiki/zim-desktop-wiki",
        "hydrogen" => "https://github.com/hydrogen-music/hydrogen",
        "goxel" => "https://github.com/guillaumechereau/goxel",
        "openra" => "https://github.com/OpenRA/OpenRA",
        "openscad" => "https://github.com/openscad/openscad",
        "stellarium" => "https://github.com/Stellarium/stellarium",
        "qbittorrent" => "https://github.com/qbittorrent/qBittorrent",
        "copyq" => "https://github.com/hluk/CopyQ",
        "floorp" => "https://github.com/Floorp-Projects/Floorp",
        "prusaslicer" => "https://github.com/prusa3d/PrusaSlicer",
        "bottles" => "https://github.com/bottlesdevs/Bottles",
        "mumble" => "https://github.com/mumble-voip/mumble",
        "headlamp" => "https://github.com/kubernetes-sigs/headlamp",
        "blockbench" => "https://github.com/JannisX11/blockbench",
        "kando" => "https://github.com/kando-menu/kando",
        "ente-auth" => "https://github.com/ente/ente",
        "virt-manager" => "https://github.com/virt-manager/virt-manager",
        "nicotine" => "https://github.com/nicotine-plus/nicotine-plus",
        "flowblade" => "https://github.com/jliljebl/flowblade",
        "godot-engine" => "https://github.com/godotengine/godot",
        "gpt4all" => "https://github.com/nomic-ai/gpt4all",
        "dbeaver-ce" => "https://github.com/dbeaver/dbeaver",
        "jan" => "https://github.com/janhq/jan",
        "lapce" => "https://github.com/lapce/lapce",
        "scummvm" => "https://github.com/scummvm/scummvm",
        "dosbox-staging" => "https://github.com/dosbox-staging/dosbox-staging",
        "video-downloader" => "https://github.com/Unrud/video-downloader",
        "pixelorama" => "https://github.com/Orama-Interactive/Pixelorama",
        "zotero" => "https://github.com/zotero/zotero",
        "color-palette" => "https://gitlab.gnome.org/World/design/palette",
        "video-trimmer" => "https://gitlab.gnome.org/YaLTeR/video-trimmer",
        "gnome-connections" => "https://gitlab.gnome.org/GNOME/connections",
        "gnome-contacts" => "https://gitlab.gnome.org/GNOME/gnome-contacts",
        "onionshare" => "https://github.com/onionshare/onionshare",
        "tokodon" => "https://invent.kde.org/network/tokodon",
        "neochat" => "https://invent.kde.org/network/neochat",
        "workbench" => "https://workbench.sonny.re/source",
        "jami" => "https://git.jami.net/savoirfairelinux/jami-project",
        "furnace" => "https://github.com/tildearrow/furnace",
        "gromit" => "https://github.com/bk138/gromit-mpx",
        "koko" => "https://invent.kde.org/graphics/koko",
        "jitsi-meet" => "https://github.com/jitsi/jitsi-meet-electron",
        "musicbrainz-picard" => "https://github.com/metabrainz/picard",
        "kstars" => "https://invent.kde.org/education/kstars",
        "freetube" => "https://github.com/FreeTubeApp/FreeTube",
        "sigil" => "https://github.com/Sigil-Ebook/Sigil",
        "scribus" => "https://wiki.scribus.net/canvas/Checking_out_SVN",
        "frescobaldi" => "https://github.com/frescobaldi/frescobaldi",
        "rhythmbox" => "https://gitlab.gnome.org/GNOME/rhythmbox",
        "frog" => "https://github.com/TenderOwl/Frog",
        "blender" => "https://projects.blender.org/blender/blender",
        "mullvad-browser" => "https://github.com/mullvad/mullvad-browser",
        "alpaca" => "https://github.com/Jeffser/Alpaca",
        "jamovi" => "https://github.com/jamovi/jamovi",
        "lazpaint" => "https://github.com/bgrabitmap/lazpaint",
        "mandelbulber" => "https://github.com/buddhi1980/mandelbulber2",
        "scilab" => "https://gitlab.com/scilab/scilab",
        "sweethome3d" => "https://sourceforge.net/p/sweethome3d/code/HEAD/tree",
        "file-roller" => "https://gitlab.gnome.org/GNOME/file-roller",
        "abiword" => "https://gitlab.gnome.org/World/AbiWord",
        "drawing" => "https://github.com/maoschanz/drawing",
        "filezilla" => "https://svn.filezilla-project.org/svn/FileZilla3/trunk",
        "geary" => "https://gitlab.gnome.org/GNOME/geary",
        "homebank" => "https://launchpad.net/homebank",
        "liferea" => "https://github.com/lwindolf/liferea",
        "warehouse" => "https://github.com/flattool/warehouse",
        "wxmaxima" => "https://github.com/wxMaxima-developers/wxmaxima",
        "dosbox-x" => "https://github.com/joncampbell123/dosbox-x",
        "jellyfin-desktop" => "https://github.com/jellyfin/jellyfin-desktop",
        "cloudcompare" => "https://github.com/CloudCompare/CloudCompare",
        "ungoogled-chromium" => "https://github.com/ungoogled-software/ungoogled-chromium",
        "kooha" => "https://github.com/SeaDve/Kooha",
        "vorta" => "https://github.com/borgbase/vorta",
        "fragments" => "https://gitlab.gnome.org/World/Fragments",
        "darktable" => "https://github.com/darktable-org/darktable",
        "element" => "https://github.com/element-hq/element-web",
        "saber" => "https://github.com/saber-notes/saber",
        "live-captions" => "https://github.com/abb128/LiveCaptions",
        "nuclear" => "https://github.com/nukeop/nuclear",
        "ksnip" => "https://github.com/ksnip/ksnip",
        "normcap" => "https://github.com/dynobo/normcap",
        "moonlight" => "https://github.com/moonlight-stream/moonlight-qt",
        "transmission" => "https://github.com/transmission/transmission",
        "libresprite" => "https://github.com/LibreSprite/LibreSprite",
        "mesh-lab" => "https://github.com/cnr-isti-vclab/meshlab",
        "lmms" => "https://github.com/LMMS/lmms",
        "surge-xt" => "https://github.com/surge-synthesizer/surge",
        "snapshot" => "https://gitlab.gnome.org/GNOME/snapshot",
        "fractal" => "https://gitlab.gnome.org/World/fractal",
        "kontact" => "https://invent.kde.org/pim/kontact",
        "mission-center" => "https://gitlab.com/mission-center-devs/mission-center",
        "gnome-boxes" => "https://gitlab.gnome.org/GNOME/gnome-boxes",
        "gnome-sound-recorder" => "https://gitlab.gnome.org/World/vocalis",
        "librewolf" => "https://librewolf.dev/librewolf",
        "secrets" => "https://gitlab.gnome.org/World/secrets",
        "bazaar" => "https://gitlab.gnome.org/World/bazaar",
        "kbackup" => "https://invent.kde.org/utilities/kbackup",
        "gnu-octave" => "https://hg.savannah.gnu.org/hgweb/octave",
        "money-manager-ex" => "https://github.com/moneymanagerex/moneymanagerex",
        "openboard" => "https://github.com/OpenBoard-org/OpenBoard",
        "solvespace" => "https://github.com/solvespace/solvespace",
        "pitivi" => "https://gitlab.gnome.org/GNOME/pitivi",
        "actual" => "https://github.com/actualbudget/actual",
        "natron" => "https://github.com/NatronGitHub/Natron",
        "hydrus" => "https://github.com/hydrusnetwork/hydrus",
        "mpv" => "https://github.com/mpv-player/mpv",
        "calibre" => "https://github.com/kovidgoyal/calibre",
        "famistudio" => "https://github.com/BleuBleu/FamiStudio",
        "ardour" => "https://github.com/Ardour/ardour",
        "easyeffects" => "https://github.com/wwmm/easyeffects",
        "olive" => "https://github.com/olive-editor/olive",
        "raspberry-pi-imager" => "https://github.com/raspberrypi/rpi-imager",
        "jasp" => "https://github.com/jasp-stats/jasp-desktop",
        "siyuan" => "https://github.com/siyuan-note/siyuan",
        "simplex-chat" => "https://github.com/simplex-chat/simplex-chat",
        "sonobus" => "https://github.com/sonosaurus/sonobus",
        "carla" => "https://github.com/falkTX/Carla",
        "bleachbit" => "https://github.com/bleachbit/bleachbit",
        "deskflow" => "https://github.com/deskflow/deskflow",
        "opentoonz" => "https://github.com/opentoonz/opentoonz",
        "audacious" => "https://github.com/audacious-media-player/audacious",
        "freeplane" => "https://github.com/freeplane/freeplane",
        "fontforge" => "https://github.com/fontforge/fontforge",
        "material-maker" => "https://github.com/RodZill4/material-maker",
        "geany" => "https://github.com/geany/geany",
        "qtractor" => "https://github.com/rncbc/qtractor",
        "passwords-and-keys" => "https://gitlab.gnome.org/GNOME/seahorse",
        "bespoke-synth" => "https://github.com/BespokeSynth/BespokeSynth",
        "zulip" => "https://github.com/zulip/zulip-desktop",
        "vlc" => "https://code.videolan.org/videolan/vlc",
        "bruno" => "https://github.com/usebruno/bruno",
        "cutter" => "https://github.com/rizinorg/cutter",
        "trayscale" => "https://github.com/DeedleFake/trayscale",
        "opentabletdriver" => "https://github.com/OpenTabletDriver/OpenTabletDriver",
        "angryip" => "https://github.com/angryip/ipscan",
        "wireshark" => "https://gitlab.com/wireshark/wireshark",
        "openrgb" => "https://gitlab.com/CalcProgrammer1/OpenRGB",
        "yubico-authenticator" => "https://github.com/Yubico/yubioath-flutter",
        "speech-note" => "https://github.com/mkiol/dsnote",
        _ => return false,
    };
    RECIPES.iter().any(|(id, flatpak_id)| {
        app.id == *id
            && app.repo.trim_end_matches('/') == upstream
            && app.distribution.iter().any(|channel| {
                channel.platform == "linux"
                    && channel.manager == "flatpak"
                    && channel.id == *flatpak_id
                    && channel.source == format!("https://flathub.org/apps/{flatpak_id}")
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_route_requires_the_recorded_project_and_exact_flathub_channel() {
        let app = crate::curated::bundled().iter().find(|app| app.id == "papers").unwrap();
        let id = "org.gnome.Papers".to_owned();
        let mut routes = CatalogRoutes { catalogo: BTreeMap::from([(app.id.clone(), CatalogRoute { flatpak: id.clone(), repo: app.repo.clone() })]) };
        assert_eq!(catalog_identity(&routes, app), Some(id.as_str()));
        routes.catalogo.get_mut(&app.id).unwrap().repo = "https://github.com/unrelated/papers".into();
        assert_eq!(catalog_identity(&routes, app), None);
    }

    #[test]
    fn reviewed_flatpak_ids_match_canonical_curated_channels_only_on_linux_x64() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..linux };
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for id in IDS {
            let app = crate::curated::apps().iter().find(|app| app.id == id).unwrap();
            assert!(approved_catalog_identity(app), "{id} catalog identity");
            assert!(supported(id, linux), "{id} Linux x64");
            assert!(!supported(id, arm), "{id} Linux arm64");
            assert!(!supported(id, mac), "{id} macOS");
        }
        for id in catalog_ids() {
            let app = crate::curated::bundled().iter().find(|app| app.id == id).unwrap();
            assert!(catalog_flatpak_id(app).is_some(), "{id} catalog identity");
            assert!(supported(id, linux), "{id} Linux x64");
            assert!(!supported(id, arm), "{id} Linux arm64");
            assert!(!supported(id, mac), "{id} macOS");
        }
        assert!(supported("sioyek", linux));
        assert!(!supported("not-a-catalog-app", linux));
    }

    #[test]
    fn catalog_identity_rejects_a_repo_that_is_not_the_author_project() {
        // La scheda vera di speech-note passa; la stessa scheda con il repo
        // puntato altrove no: senza il confronto del repo, una scheda che dichiara
        // il canale giusto basterebbe a superare il cancello.
        let catalog: Vec<serde_json::Value> = serde_json::from_str(include_str!("../curated.json")).unwrap();
        let card = catalog.iter().find(|card| card["id"] == "speech-note").unwrap().clone();
        let app: App = serde_json::from_value(card.clone()).unwrap();
        assert!(approved_catalog_identity(&app));
        let mut wrong_repo = card;
        wrong_repo["repo"] = serde_json::Value::from("https://github.com/qualcun-altro/dsnote");
        let app: App = serde_json::from_value(wrong_repo).unwrap();
        assert!(!approved_catalog_identity(&app));
    }
}
