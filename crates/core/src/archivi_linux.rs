//! App folders that their publishers ship as a `.tar.gz` and that the launcher installs on Linux
//! x86_64 only.
//!
//! The rule is the one Windows MSIs and Umi-OCR follow (`docs/install-sources.md`, #104): a version
//! is installed only with a receipt for its file (name, size, SHA-256), added in the change that
//! records its install, open, update, reopen and removal on that system. A release without a receipt
//! is never offered; the check offers the newest one that has one. Every recipe declares the layout of
//! its folder (the program that starts it, what the user keeps, the libraries and programs it needs
//! from the system), measured on the real archives (`docs/verification/cicli-linux-archivi`).
//!
//! The archive is a different package from the `bin/<app>` tarball (`PackageKind::TarGz`): it is
//! [`PackageKind::TarGzFolder`], unpacked by the launcher's own `archive_tree`.
//!
//! Nothing here changes the answer for another system or another app: the hooks in
//! [`crate::platform`] look at Linux x86_64 and at the ids below.

use crate::PackageKind;
use crate::pending::{ArchiveLayout, Receipt, SystemLibrary, UserFolder};
use crate::release::{Asset, Release, download_prefix, is_hex64, release_tag_version};

/// A program the app starts from the system, not from its folder, and the Debian/Ubuntu package with it.
pub struct SystemProgram {
    /// File name looked up in `PATH`.
    pub name: &'static str,
    /// Debian and Ubuntu package that installs it.
    pub debian_package: &'static str,
}

/// How much a reviewed archive may unpack to: measured on the receipts' files with a margin, so an
/// archive that is not the reviewed one fails the extraction instead of filling the disk.
pub struct Limits {
    /// Most entries (files, folders, links) the archive may hold.
    pub entries: usize,
    /// Most bytes of file content the archive may unpack to.
    pub bytes: u64,
}

/// A program that has no window: it is "open" when it answers on its own port (#358). The launcher starts it with
/// `args` (every address in them is the loopback one, never `0.0.0.0`) and asks `GET http://127.0.0.1:<port><path>`
/// until the status is one of `status`. The data it writes stays in a folder of the app (`user_folders`).
pub struct Service {
    /// Command-line arguments of the start, used when the user gave none.
    pub args: &'static [&'static str],
    /// Environment variables of the start (the program takes its address or data folder from them), always set.
    pub env: &'static [(&'static str, &'static str)],
    /// TCP port on `127.0.0.1` that answers.
    pub port: u16,
    /// Path (with its query) the check asks for: a health endpoint the program documents, or its start page.
    pub path: &'static str,
    /// The HTTP statuses that mean "answers": 200 for a health page, 302 for a start page that redirects.
    pub status: &'static [u16],
}

impl Service {
    /// What is wrong with the way this service is started, if anything: it must be reachable only from this computer,
    /// on an unprivileged port, and be asked for an absolute path.
    pub fn problem(&self) -> Option<String> {
        let words = self.args.iter().copied().chain(self.env.iter().map(|(_, value)| *value));
        for word in words {
            if let Some(why) = leaves_loopback(word) {
                return Some(why);
            }
        }
        if self.port < 1024 {
            return Some(format!("port {} needs privileges", self.port));
        }
        if !self.path.starts_with('/') || self.status.is_empty() {
            return Some("the check needs an absolute path and a status".into());
        }
        None
    }

    /// The command line of a start: the recipe's arguments first, which always stay, then the user's. The user's
    /// arguments may not touch the address, the port or the data folder in any form, so when in doubt a word is
    /// refused: a lone `--`; any option with a single dash; any option whose name (dashes, case and `_` ignored,
    /// whatever follows `=` ignored) is one the recipe sets or speaks of an address, a host, a port, a socket, a
    /// listener or a URL; any word that holds a `:`; and any address that is not the loopback one.
    pub fn command_line(&self, user: &[String]) -> Result<Vec<String>, String> {
        let flags: Vec<String> = self.args.iter().filter(|arg| arg.starts_with('-')).map(|arg| option_name(arg)).collect();
        for word in user {
            if word == "--" {
                return Err("`--` would turn what the reviewed recipe sets into plain words, so it is refused".into());
            }
            if word.starts_with('-') && !word.starts_with("--") {
                return Err(format!("`{word}` is refused: only long options (`--name`) can be added to a program without a window"));
            }
            if word.starts_with("--") {
                let name = option_name(word);
                if name.len() < 2 || flags.contains(&name) || ADDRESS_WORDS.iter().any(|part| name.contains(part)) {
                    return Err(format!("`{word}` is refused: the reviewed recipe sets the address, the port and the data folder"));
                }
            }
            if word.contains(':') {
                return Err(format!("`{word}` is refused: it could name an address"));
            }
            if let Some(why) = leaves_loopback(word) {
                return Err(why);
            }
        }
        Ok(self.args.iter().map(|arg| (*arg).to_owned()).chain(user.iter().cloned()).collect())
    }
}

/// Parts of an option's name that speak of where a program listens. Any option containing one is refused.
const ADDRESS_WORDS: [&str; 15] =
    ["addr", "bind", "host", "listen", "port", "http", "socket", "interface", "url", "origin", "domain", "server", "serve", "data", "dir"];

/// An option's name for comparison: no dashes, lower case, `_` as `-`, nothing from the `=` on.
fn option_name(word: &str) -> String {
    word.split('=').next().unwrap_or(word).trim_start_matches('-').to_ascii_lowercase().replace('_', "-")
}

/// Why `word` (an argument, or the value of one) would open a program to the network, if it would: an address that is
/// not a loopback one, `:port` and `[::]` forms included.
fn leaves_loopback(word: &str) -> Option<String> {
    let value = word.rsplit_once('=').map_or(word, |(_, value)| value);
    let host = if let Some(rest) = value.strip_prefix('[') {
        rest.split(']').next().unwrap_or(rest)
    } else if value.matches(':').count() == 1 {
        value.split(':').next().unwrap_or("")
    } else {
        value
    };
    let numeric = host.parse::<std::net::IpAddr>().ok();
    let open = match numeric {
        Some(ip) => !ip.is_loopback(),
        None => {
            // `:8080`, `::`, and a bare unspecified host
            (value.starts_with(':') && value[1..].bytes().all(|b| b.is_ascii_digit())) || value.contains("::")
        }
    };
    open.then(|| format!("`{word}` opens the service to the network"))
}

/// The program of an archive, found by the beginning and the end of its name: exactly one regular file at the top of the
/// archive must match both, and it becomes `layout.entry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryFrom {
    /// What its name starts with.
    pub prefix: &'static str,
    /// What its name ends with.
    pub suffix: &'static str,
}

impl EntryFrom {
    /// Whether `name` is a name this describes (`prefix` and `suffix` may not overlap, and the name is longer than both).
    pub fn matches(&self, name: &str) -> bool {
        name.len() >= self.prefix.len() + self.suffix.len() && name.starts_with(self.prefix) && name.ends_with(self.suffix)
    }
}

/// A random key for one installation, made by the launcher the first time the program starts and kept in `file`, a file of
/// one of the recipe's user folders (so an update keeps it, and so does a removal that leaves the data: it goes only when the data does; mode 0o600). The program
/// gets it as the environment variable `env`, never as an argument, and the launcher never writes it to a log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Secret {
    /// Environment variable the program reads it from.
    pub env: &'static str,
    /// Path of the file that keeps it, relative to the app folder, directly inside a user folder.
    pub file: &'static str,
    /// Random bytes in it; the value is their hexadecimal text, twice as long.
    pub bytes: usize,
}

impl Secret {
    /// What is wrong with how this key is declared, if anything.
    pub fn problem(&self, recipe: &ArchiveRecipe) -> Option<String> {
        let file = std::path::Path::new(self.file);
        let plain = file.components().all(|part| matches!(part, std::path::Component::Normal(_))) && file.components().count() >= 2;
        let in_user_folder =
            file.parent().is_some_and(|parent| recipe.layout.user_folders.iter().any(|folder| std::path::Path::new(folder.path) == parent));
        if !plain || !in_user_folder {
            return Some(format!("the file {} is not directly inside one of the user folders", self.file));
        }
        if !(16..=64).contains(&self.bytes) {
            return Some("a key needs 16 to 64 random bytes".into());
        }
        let Some(service) = recipe.service.as_ref() else {
            return Some("a key is for a program started as a service".into());
        };
        if self.env.is_empty() || service.env.iter().any(|(name, _)| *name == self.env) || service.args.iter().any(|arg| arg.contains(self.env)) {
            return Some(format!("{} is also set by the recipe", self.env));
        }
        None
    }
}

/// One reviewed `.tar.gz` app folder.
pub struct ArchiveRecipe {
    /// The catalog id.
    pub id: &'static str,
    /// The only repository whose releases are read for this app.
    pub repo: &'static str,
    /// How the folder is run and what of it is the user's.
    pub layout: ArchiveLayout,
    /// Path of the app's own icon (PNG) inside its folder, used when the catalog has none.
    pub icon: Option<&'static str>,
    /// Menu categories of the entry.
    pub categories: &'static str,
    /// The window class the app declares (`xprop WM_CLASS`).
    pub wm_class: Option<&'static str>,
    /// Programs the app needs from the system besides the libraries of `layout`.
    pub programs: &'static [SystemProgram],
    /// Bounds of the unpacking.
    pub limits: Limits,
    /// The archive has no folder around its files: the files go straight into the app folder.
    pub flat: bool,
    /// Set for a program without a window: how it starts and what counts as "it opens".
    pub service: Option<Service>,
    /// For a program that needs a key of its own, which the launcher makes for each installation (see [`Secret`]).
    pub secrets: &'static [Secret],
    /// For an archive whose program has the version in its file name (`vikunja-v2.8.0-linux-amd64`): which file, at the
    /// top of the archive, is the program. It is installed under `layout.entry`, so the entry stays one fixed name.
    pub entry_from: Option<EntryFrom>,
    /// For a Debian package (`.deb`): the folder of its `data.tar` (for example `usr/share/grafana`) that becomes the app
    /// folder. The package is opened without root, only that folder is unpacked, and nothing of the package is installed in
    /// the system; the app must start from it with no file of the system. A recipe with it is `flat` and every receipt is a `.deb`.
    pub deb_root: Option<&'static str>,
    /// The files that completed the cycle, one per release.
    pub receipts: &'static [Receipt],
}

/// The install identity of Filee: what native detection, the menu entry and the removal bind to.
pub const FILEE: crate::CraftApp = crate::CraftApp {
    id: "filee",
    name: "Filee",
    tagline: "Local drag-and-drop converter for images and other files",
    repo: "KnifeLemon/Filee",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [106, 90, 205],
    ink_light: [62, 50, 140],
    ink_dark: [186, 176, 250],
    kind: crate::catalog::AppKind::Community,
    publisher: "Myeonggu Kim and Filee contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://filee.sh"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Task Explorer.
pub const TASKEXPLORER: crate::CraftApp = crate::CraftApp {
    id: "taskexplorer",
    name: "Task Explorer",
    tagline: "Inspect system processes and how programs reach files and the network",
    repo: "DavidXanatos/TaskExplorer",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [46, 125, 160],
    ink_light: [20, 76, 104],
    ink_dark: [150, 206, 232],
    kind: crate::catalog::AppKind::Community,
    publisher: "David Xanatos",
    msi_publisher: None,
    bundle: None,
    site: Some("https://xanasoft.com/taskexplorer-downloads"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of OpenRefine.
pub const OPENREFINE: crate::CraftApp = crate::CraftApp {
    id: "openrefine",
    name: "OpenRefine",
    tagline: "Clean, transform and reconcile tabular data in a local browser page",
    repo: "OpenRefine/OpenRefine",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [60, 125, 190],
    ink_light: [28, 80, 132],
    ink_dark: [156, 200, 240],
    kind: crate::catalog::AppKind::Community,
    publisher: "OpenRefine contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://openrefine.org/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of textgen.
pub const TEXTGEN: crate::CraftApp = crate::CraftApp {
    id: "textgen",
    name: "textgen",
    tagline: "Chat and analyze images with local models, with controls for the engine and the model settings",
    repo: "oobabooga/textgen",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [214, 120, 52],
    ink_light: [140, 70, 20],
    ink_dark: [248, 190, 140],
    kind: crate::catalog::AppKind::Community,
    publisher: "oobabooga and contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://github.com/oobabooga/textgen"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Cardinal.
pub const CARDINAL: crate::CraftApp = crate::CraftApp {
    id: "cardinal",
    name: "Cardinal",
    tagline: "Patch a virtual modular synthesizer, including in the standalone application",
    repo: "DISTRHO/Cardinal",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [66, 133, 190],
    ink_light: [30, 80, 130],
    ink_dark: [150, 200, 240],
    kind: crate::catalog::AppKind::Community,
    publisher: "DISTRHO",
    msi_publisher: None,
    bundle: None,
    site: Some("https://cardinal.kx.studio/"),
    mac_bundle_name: None,
    mac_team: None,
};

// ARCHIVE-IDENTITIES-END

/// What the archive ships in `user_data/` and in each of its folders: the user adds models, characters, presets, LoRAs,
/// tools and the like next to these, and the app writes `settings.yaml`, `cache/` and `logs/` there. Listed from the
/// two receipts' archives (v4.8 and v4.9 ship the same names); a name of a later release is added here with its receipt.
static TEXTGEN_USER_FOLDERS: [UserFolder; 14] = [
    UserFolder {
        path: "user_data",
        shipped: &[
            "CMD_FLAGS.txt",
            "characters",
            "extensions",
            "grammars",
            "image_models",
            "instruction-templates",
            "loras",
            "mmproj",
            "models",
            "presets",
            "tools",
            "training",
            "users",
        ],
    },
    UserFolder { path: "user_data/characters", shipped: &["Assistant.yaml", "Example.png", "Example.yaml"] },
    UserFolder { path: "user_data/extensions", shipped: &["place-your-extensions-here.txt"] },
    UserFolder {
        path: "user_data/grammars",
        shipped: &[
            "arithmetic.gbnf",
            "c.gbnf",
            "chess.gbnf",
            "json.gbnf",
            "json_w_trailing_space.gbnf",
            "list.gbnf",
            "roleplay.gbnf",
            "simple_arithmetic.gbnf",
        ],
    },
    UserFolder { path: "user_data/image_models", shipped: &["place-your-models-here.txt"] },
    UserFolder {
        path: "user_data/instruction-templates",
        shipped: &["Alpaca.yaml", "ChatML.yaml", "Llama-v3.yaml", "Mistral.yaml", "Open Assistant.yaml", "Vicuna-v1.1.yaml"],
    },
    UserFolder { path: "user_data/loras", shipped: &["place-your-loras-here.txt"] },
    UserFolder { path: "user_data/mmproj", shipped: &["place-your-mmproj-here.txt"] },
    UserFolder { path: "user_data/models", shipped: &["place-your-models-here.txt"] },
    UserFolder { path: "user_data/presets", shipped: &["Creative.yaml", "Deterministic.yaml", "Top-P.yaml"] },
    UserFolder { path: "user_data/tools", shipped: &["calculate.py", "fetch_webpage.py", "get_datetime.py", "roll_dice.py", "web_search.py"] },
    UserFolder { path: "user_data/training", shipped: &["datasets"] },
    UserFolder {
        path: "user_data/training/datasets",
        shipped: &["example_messages.json", "example_sharegpt.json", "example_text.json", "put-trainer-datasets-here.txt"],
    },
    UserFolder { path: "user_data/users", shipped: &["Default.yaml"] },
];

/// The install identity of Memos (a server: it has no window, the recipe's `service` says how it opens).
pub const MEMOS: crate::CraftApp = crate::CraftApp {
    id: "memos",
    name: "Memos",
    tagline: "Self-hosted dashboard for quick notes, search, tags and attachments",
    repo: "usememos/memos",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [84, 140, 100],
    ink_light: [38, 82, 54],
    ink_dark: [170, 226, 188],
    kind: crate::catalog::AppKind::Community,
    publisher: "Memos contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://usememos.com"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Beszel (the hub; a server without a window).
pub const BESZEL: crate::CraftApp = crate::CraftApp {
    id: "beszel",
    name: "Beszel",
    tagline: "Lightweight server and container monitoring dashboard",
    repo: "henrygd/beszel",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [60, 120, 170],
    ink_light: [28, 70, 108],
    ink_dark: [160, 205, 238],
    kind: crate::catalog::AppKind::Community,
    publisher: "henrygd",
    msi_publisher: None,
    bundle: None,
    site: Some("https://beszel.dev"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of ezBookkeeping (a server without a window).
pub const EZBOOKKEEPING: crate::CraftApp = crate::CraftApp {
    id: "ezbookkeeping",
    name: "ezBookkeeping",
    tagline: "Personal dashboard for income, expenses, budgets and reports",
    repo: "mayswind/ezbookkeeping",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [190, 120, 60],
    ink_light: [120, 66, 24],
    ink_dark: [240, 200, 160],
    kind: crate::catalog::AppKind::Community,
    publisher: "mayswind",
    msi_publisher: None,
    bundle: None,
    site: Some("https://ezbookkeeping.mayswind.net"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Backrest (a server without a window).
pub const BACKREST: crate::CraftApp = crate::CraftApp {
    id: "backrest",
    name: "Backrest",
    tagline: "Schedule encrypted backups and restore files through a local dashboard built on restic",
    repo: "garethgeorge/backrest",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [110, 90, 160],
    ink_light: [64, 48, 112],
    ink_dark: [200, 188, 242],
    kind: crate::catalog::AppKind::Community,
    publisher: "Gareth George",
    msi_publisher: None,
    bundle: None,
    site: Some("https://garethgeorge.github.io/backrest/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Certimate (a server without a window, shipped as a `.zip`).
pub const CERTIMATE: crate::CraftApp = crate::CraftApp {
    id: "certimate",
    name: "Certimate",
    tagline: "Manage TLS certificate issuance and renewal with visual ACME workflows",
    repo: "certimate-go/certimate",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [40, 120, 110],
    ink_light: [20, 84, 76],
    ink_dark: [150, 220, 210],
    kind: crate::catalog::AppKind::Community,
    publisher: "Certimate",
    msi_publisher: None,
    bundle: None,
    site: Some("https://docs.certimate.me/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of SFTPGo Community (a server without a window).
pub const SFTPGO: crate::CraftApp = crate::CraftApp {
    id: "sftpgo",
    name: "SFTPGo Community",
    tagline: "File transfer server for SFTP, FTP and WebDAV with a web admin panel",
    repo: "drakkan/sftpgo",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [225, 120, 50],
    ink_light: [130, 64, 16],
    ink_dark: [246, 196, 150],
    kind: crate::catalog::AppKind::Community,
    publisher: "SFTPGo Project",
    msi_publisher: None,
    bundle: None,
    site: Some("https://sftpgo.com/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Velociraptor (a server without a window).
pub const VELOCIRAPTOR: crate::CraftApp = crate::CraftApp {
    id: "velociraptor",
    name: "Velociraptor",
    tagline: "Collect and hunt for forensic evidence on endpoints from a local web console",
    repo: "Velocidex/velociraptor",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [60, 110, 170],
    ink_light: [28, 66, 112],
    ink_dark: [168, 200, 238],
    kind: crate::catalog::AppKind::Community,
    publisher: "Velocidex contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://docs.velociraptor.app"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of WireGuard Portal (a server without a window).
pub const WG_PORTAL: crate::CraftApp = crate::CraftApp {
    id: "wg-portal",
    name: "WireGuard Portal",
    tagline: "Manage WireGuard interfaces, peers and configuration files from a web portal",
    repo: "h44z/wg-portal",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [160, 40, 40],
    ink_light: [110, 24, 24],
    ink_dark: [238, 168, 168],
    kind: crate::catalog::AppKind::Community,
    publisher: "Christoph Haas and contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://wgportal.org/latest/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of SilverBullet Server (a server without a window).
pub const SILVERBULLET: crate::CraftApp = crate::CraftApp {
    id: "silverbullet",
    name: "SilverBullet Server",
    tagline: "Markdown notes and personal knowledge base in the browser, kept as plain files",
    repo: "silverbulletmd/silverbullet",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [70, 70, 120],
    ink_light: [40, 40, 90],
    ink_dark: [180, 180, 238],
    kind: crate::catalog::AppKind::Community,
    publisher: "Zef Hemel and contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://silverbullet.md/server"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Pocket ID (a server without a window).
pub const POCKET_ID: crate::CraftApp = crate::CraftApp {
    id: "pocket-id",
    name: "Pocket ID",
    tagline: "Sign in to your own services with passkeys, as a small OIDC identity provider",
    repo: "pocket-id/pocket-id",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [40, 40, 40],
    ink_light: [30, 30, 30],
    ink_dark: [220, 220, 220],
    kind: crate::catalog::AppKind::Community,
    publisher: "Pocket ID contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://pocket-id.org/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Vikunja (a server without a window).
pub const VIKUNJA: crate::CraftApp = crate::CraftApp {
    id: "vikunja",
    name: "Vikunja",
    tagline: "Task lists, boards and calendars for you or a team, served from your own computer",
    repo: "go-vikunja/vikunja",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [25, 115, 255],
    ink_light: [10, 64, 160],
    ink_dark: [160, 200, 255],
    kind: crate::catalog::AppKind::Community,
    publisher: "Vikunja contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://vikunja.io/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Grafana OSS (a server without a window, from a `.deb` opened without root).
pub const GRAFANA: crate::CraftApp = crate::CraftApp {
    id: "grafana",
    name: "Grafana OSS",
    tagline: "Dashboards for your metrics and logs, served from your own computer",
    repo: "grafana/grafana",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [244, 104, 0],
    ink_light: [150, 60, 0],
    ink_dark: [255, 190, 130],
    kind: crate::catalog::AppKind::Community,
    publisher: "Grafana Labs",
    msi_publisher: None,
    bundle: None,
    site: Some("https://grafana.com/oss/grafana/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Calibre-Web (a server without a window, from a `.deb` opened without root).
pub const CALIBRE_WEB: crate::CraftApp = crate::CraftApp {
    id: "calibre-web",
    name: "Calibre-Web",
    tagline: "Browse and read your Calibre library in a browser, served from your own computer",
    repo: "janeczku/calibre-web",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [60, 130, 90],
    ink_light: [30, 80, 55],
    ink_dark: [170, 225, 195],
    kind: crate::catalog::AppKind::Community,
    publisher: "Calibre-Web contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://github.com/janeczku/calibre-web"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Navidrome (a music server without a window).
pub const NAVIDROME: crate::CraftApp = crate::CraftApp {
    id: "navidrome",
    name: "Navidrome",
    tagline: "Music server with a web player and library",
    repo: "navidrome/navidrome",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [70, 130, 180],
    ink_light: [30, 76, 112],
    ink_dark: [170, 208, 238],
    kind: crate::catalog::AppKind::Community,
    publisher: "Navidrome contributors",
    msi_publisher: None,
    bundle: None,
    site: Some("https://www.navidrome.org"),
    mac_bundle_name: None,
    mac_team: None,
};

/// The install identity of Portainer Community Edition (a dashboard served without a window).
pub const PORTAINER_CE: crate::CraftApp = crate::CraftApp {
    id: "portainer-ce",
    name: "Portainer Community Edition",
    tagline: "Dashboard for administering containers and Docker environments",
    repo: "portainer/portainer",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [19, 163, 203],
    ink_light: [8, 92, 120],
    ink_dark: [150, 220, 240],
    kind: crate::catalog::AppKind::Community,
    publisher: "Portainer.io",
    msi_publisher: None,
    bundle: None,
    site: Some("https://www.portainer.io/"),
    mac_bundle_name: None,
    mac_team: None,
};

/// Apps whose archive completed install, launch, update, launch and removal on Linux x86_64.
pub static RECIPES: &[ArchiveRecipe] = &[
    // Filee keeps its settings, presets, history, logs and downloaded engines in `data/` beside the
    // program because the archive ships the (empty) marker `filee.portable`; nothing else is written
    // inside the folder (`docs/verification/cicli-linux-archivi/filee/scritture.txt`).
    ArchiveRecipe {
        id: "filee",
        repo: "KnifeLemon/Filee",
        layout: ArchiveLayout {
            entry: "Filee",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: Some("filee.png"),
        categories: "Utility;FileTools;",
        wm_class: Some("Filee"),
        programs: &[],
        limits: Limits { entries: 720, bytes: 400_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "v2.4.1",
                name: "Filee-2.4.1-linux-x64.tar.gz",
                size: 132_047_012,
                sha256: "2d4fd69e9227a640befed7fb5b39a00d3bbef2d73d96806d2a37ec47cd4574ea",
            },
            Receipt {
                tag: "v2.5.0",
                name: "Filee-2.5.0-linux-x64.tar.gz",
                size: 146_489_623,
                sha256: "ada7ee9cbb00452d93e58813543f223e53d362f9f6389ab83ad938d2a5264900",
            },
        ],
    },
    // Task Explorer ships its own Qt libraries in `lib/` and keeps its settings in `~/.local/share/Xanasoft/TaskExplorer`,
    // outside the folder (`docs/verification/cicli-linux-archivi/taskexplorer/scritture.txt`). The two releases name
    // their file after the branch they were built from (`main`, then `master`), so the receipts bind each exact name.
    ArchiveRecipe {
        id: "taskexplorer",
        repo: "DavidXanatos/TaskExplorer",
        layout: ArchiveLayout { entry: "TaskExplorer", keep: &[], user_folders: &[], libraries: &NO_LIBRARIES, plain_path_only: false },
        icon: None,
        categories: "System;Monitor;",
        wm_class: Some("TaskExplorer"),
        programs: &[],
        limits: Limits { entries: 100, bytes: 120_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "v2.0.1",
                name: "TaskExplorer-main-linux-x86_64.tar.gz",
                size: 33_871_448,
                sha256: "68b20f34395f2d9723207864c06f21a494dbafa5341066f1f80e96c805802565",
            },
            Receipt {
                tag: "v2.1.0",
                name: "TaskExplorer-master-linux-x86_64.tar.gz",
                size: 33_317_086,
                sha256: "56da2dc1a3609aa773ba888e91110ad0e739df2df5dd854ecc802b494ba71c95",
            },
        ],
    },
    // OpenRefine is a local web server started by the `refine` script: it needs a Java 11+ runtime and `curl` or `wget`
    // (the script checks that its server answers) from the system, and opens the page in the default browser. Its
    // workspace is in `~/.local/share/openrefine`, outside the folder; `refine.ini` (port, memory, host) is the one file in
    // the folder that the user edits. The script `cd`s to its folder without quoting it.
    ArchiveRecipe {
        id: "openrefine",
        repo: "OpenRefine/OpenRefine",
        layout: ArchiveLayout { entry: "refine", keep: &["refine.ini"], user_folders: &[], libraries: &NO_LIBRARIES, plain_path_only: true },
        icon: None,
        categories: "Utility;Office;",
        wm_class: None,
        programs: &[SystemProgram { name: "java", debian_package: "default-jre" }, SystemProgram { name: "curl|wget", debian_package: "curl" }],
        limits: Limits { entries: 1000, bytes: 220_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "3.10.0",
                name: "openrefine-linux-3.10.0.tar.gz",
                size: 148_771_610,
                sha256: "bb6eb316f21f40af90d37731f492d9bbfbfae6f1cd512382e6c51b4e53400173",
            },
            Receipt {
                tag: "3.10.1",
                name: "openrefine-linux-3.10.1.tar.gz",
                size: 148_777_227,
                sha256: "806e38e415fa98c2dee400de575992514557a4e37e82c670b7cd2e34d667c4ba",
            },
        ],
    },
    // textgen is an Electron window around a local Python server, both in the folder (Python and its libraries are in
    // `app/portable_env`, 1,047 links inside it). Everything the user adds or the app writes is under `user_data/`:
    // models, characters, presets, LoRAs, tools, `settings.yaml`, `cache/`, `logs/`. `CMD_FLAGS.txt` ships with comments
    // and is the file the user edits to start the server with their flags: it is kept. Only the CPU file is reviewed:
    // the CUDA, ROCm and Vulkan files are other packages with other needs.
    ArchiveRecipe {
        id: "textgen",
        repo: "oobabooga/textgen",
        layout: ArchiveLayout {
            entry: "textgen",
            keep: &["user_data/CMD_FLAGS.txt"],
            user_folders: &TEXTGEN_USER_FOLDERS,
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: Some("app/css/icon.png"),
        categories: "Utility;",
        wm_class: Some("textgen"),
        programs: &[],
        limits: Limits { entries: 26_000, bytes: 1_150_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "v4.8",
                name: "textgen-portable-4.8-linux-cpu.tar.gz",
                size: 321_536_231,
                sha256: "668a571315bc9c5d5383b6b57e4cb760fd19063ac0c8394a39f0bef817976388",
            },
            Receipt {
                tag: "v4.9",
                name: "textgen-portable-4.9-linux-cpu.tar.gz",
                size: 322_350_266,
                sha256: "b38b2e09c9d7fd4b314aaaf881c92e55d4d6187f1a8324f986fc8b739b48efaa",
            },
        ],
    },
    // Cardinal's archive has no wrapper folder: the plugin bundles (CLAP, LV2, VST2, VST3) sit next to the standalone
    // `CardinalNative` and `CardinalJACK`, 57,000 entries and 3.17 GB once unpacked, no links. The app folder is all of
    // it (`flat`), and the program the launcher starts is `CardinalNative`. Patches and settings are written outside.
    ArchiveRecipe {
        id: "cardinal",
        repo: "DISTRHO/Cardinal",
        layout: ArchiveLayout { entry: "CardinalNative", keep: &[], user_folders: &[], libraries: &NO_LIBRARIES, plain_path_only: false },
        icon: None,
        categories: "AudioVideo;Audio;Midi;",
        wm_class: Some("DISTRHO-Cardinal"),
        programs: &[],
        limits: Limits { entries: 58_000, bytes: 3_300_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "26.01",
                name: "Cardinal-linux-x86_64-26.01.tar.gz",
                size: 1_112_002_961,
                sha256: "7348ca456f416e95550c2d6d378400632ae41c89342b6c5dedea83f0b4b7f439",
            },
            Receipt {
                tag: "26.02",
                name: "Cardinal-linux-x86_64-26.02.tar.gz",
                size: 1_113_893_699,
                sha256: "657df0beeec04184de7359cbd3e173a36eeab78077e1e26da81405632f98ec25",
            },
        ],
    },
    ArchiveRecipe {
        id: "subtitle-edit",
        repo: "SubtitleEdit/subtitleedit",
        layout: ArchiveLayout {
            entry: "SubtitleEdit",
            keep: &[],
            user_folders: &[],
            libraries: &[SystemLibrary { file: "libmpv.so.2", debian_package: "libmpv2" }],
            plain_path_only: false,
        },
        icon: None,
        categories: "AudioVideo;Video;",
        wm_class: Some("SubtitleEdit"),
        programs: &[SystemProgram { name: "ffmpeg", debian_package: "ffmpeg" }],
        limits: Limits { entries: 16, bytes: 180_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: None,
        receipts: &[
            Receipt {
                tag: "v5.3.0",
                name: "SubtitleEdit-Linux-x64.tar.gz",
                size: 61_521_435,
                sha256: "93b487e115560da33c4557c780d387e311d93a6ab6abe000093576ccb9d44889",
            },
            Receipt {
                tag: "v5.4.0",
                name: "SubtitleEdit-Linux-x64.tar.gz",
                size: 64_318_489,
                sha256: "e41ed6cc8b3d8b2ca69fdc6d573320900f0555a1ea5d2767d6ecc47353967548",
            },
        ],
    },
    // Memos is one program (`memos`, a Go server with its web pages inside) that serves on `--port` and keeps a SQLite
    // database in `--data`. The recipe binds it to the loopback address and puts the data in `data/` of its folder, which
    // an update carries and a removal leaves. "Open" is `/healthz` answering 200 (`docs/verification/cicli-linux-linux-e/memos`).
    ArchiveRecipe {
        id: "memos",
        repo: "usememos/memos",
        layout: ArchiveLayout {
            entry: "memos",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Office;Utility;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 8, bytes: 120_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["--addr", "127.0.0.1", "--port", "5230", "--data", "./data"],
            env: &[],
            port: 5230,
            path: "/healthz",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "26.11.2",
                name: "memos_26.11.2_linux_amd64.tar.gz",
                size: 21_417_059,
                sha256: "2ad926ccd237e516f61097316c44f856a0b667f3e0de9b388982f39900c2e7ab",
            },
            Receipt {
                tag: "26.11.3",
                name: "memos_26.11.3_linux_amd64.tar.gz",
                size: 26_098_183,
                sha256: "971f68a2ecd5ab97a42d058deec8b2e91a52eb43de7d3128b16b7b04fa5b5590",
            },
        ],
    },
    // Beszel's hub is one program (a PocketBase server) that keeps its database in `beszel_data/` beside itself.
    ArchiveRecipe {
        id: "beszel",
        repo: "henrygd/beszel",
        layout: ArchiveLayout {
            entry: "beszel",
            keep: &[],
            user_folders: &[UserFolder { path: "beszel_data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "System;Monitor;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 8, bytes: 50_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service { args: &["serve", "--http", "127.0.0.1:8090"], env: &[], port: 8090, path: "/api/health", status: &[200] }),
        receipts: &[
            Receipt {
                tag: "v0.21.1",
                name: "beszel_linux_amd64.tar.gz",
                size: 13_268_504,
                sha256: "70857d0489cf790224167815c82f8807cc28134d27f209b58b1cd36e4082931a",
            },
            Receipt {
                tag: "v0.21.2",
                name: "beszel_linux_amd64.tar.gz",
                size: 13_400_633,
                sha256: "7d0b8d9547e36aa05230763fed3d9b75fb5a72e37b9d813712ba1c0c21fed045",
            },
        ],
    },
    // ezBookkeeping reads its address and port from `EBK_SERVER_HTTP_ADDR` and `EBK_SERVER_HTTP_PORT` (its ini says 0.0.0.0),
    // keeps its SQLite database in `data/`, uploads in `storage/`, and its settings in `conf/ezbookkeeping.ini`.
    ArchiveRecipe {
        id: "ezbookkeeping",
        repo: "mayswind/ezbookkeeping",
        layout: ArchiveLayout {
            entry: "ezbookkeeping",
            keep: &["conf/ezbookkeeping.ini"],
            user_folders: &[UserFolder { path: "data", shipped: &[] }, UserFolder { path: "storage", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Office;Finance;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 300, bytes: 120_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["server", "run"],
            env: &[("EBK_SERVER_HTTP_ADDR", "127.0.0.1"), ("EBK_SERVER_HTTP_PORT", "8080")],
            port: 8080,
            path: "/",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v2.1.1",
                name: "ezbookkeeping-v2.1.1-linux-amd64.tar.gz",
                size: 24_212_813,
                sha256: "3941d6734726a7b2efceb5866d2988398863ac0fa304235883d8a6946d01e39c",
            },
            Receipt {
                tag: "v2.2.0",
                name: "ezbookkeeping-v2.2.0-linux-amd64.tar.gz",
                size: 24_626_599,
                sha256: "fd47536a4a368b784ae9f8506ba99706da8524c78e7f0a88cffa6ff14ea12eb1",
            },
        ],
    },
    // Backrest listens on `-bind-address` (loopback by default), keeps its settings in `-config-file` and its
    // databases and logs in `-data-dir`; both are put in `data/` of its folder. It fetches `restic` on its own.
    ArchiveRecipe {
        id: "backrest",
        repo: "garethgeorge/backrest",
        layout: ArchiveLayout {
            entry: "backrest",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "System;Archiving;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 12, bytes: 40_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["-bind-address", "127.0.0.1:9898", "-config-file", "./data/config.json", "-data-dir", "./data"],
            env: &[],
            port: 9898,
            path: "/",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v1.14.0",
                name: "backrest_Linux_x86_64.tar.gz",
                size: 12_225_066,
                sha256: "948382090771a03efa5ece68bcac3fcc245952ea169d61657e7b1552db518424",
            },
            Receipt {
                tag: "v1.14.1",
                name: "backrest_Linux_x86_64.tar.gz",
                size: 12_224_740,
                sha256: "acc7835a9c55b3d254f0fa285cacbe87ac912cb7e069d0211924838020e6921c",
            },
        ],
    },
    // Certimate is a PocketBase program: `serve --http` sets the loopback address and `--dir` keeps its database in
    // `pb_data/` of its folder. Its archive is a `.zip` with the program at the top.
    ArchiveRecipe {
        id: "certimate",
        repo: "certimate-go/certimate",
        layout: ArchiveLayout {
            entry: "certimate",
            keep: &[],
            user_folders: &[UserFolder { path: "pb_data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Network;Security;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 8, bytes: 140_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["serve", "--http", "127.0.0.1:8090", "--dir", "./pb_data"],
            env: &[],
            port: 8090,
            path: "/api/health",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v0.4.38",
                name: "certimate_v0.4.38_linux_amd64.zip",
                size: 36_510_991,
                sha256: "951a9e9cef99473dc78eea96d5b8ab763c24b3baf47814ea83721a307ed0d1d5",
            },
            Receipt {
                tag: "v0.4.39",
                name: "certimate_v0.4.39_linux_amd64.zip",
                size: 36_509_130,
                sha256: "b24ca22c5df7d30f58b4846e90fe4246f90e1aab9543edc0bbea7e2cc516caf8",
            },
        ],
    },
    // Duplicati's `.zip` for the command line holds `duplicati-server`, the program that serves the dashboard. It is
    // told to listen on the loopback only, to keep its database in `data/` and not to update itself (the launcher
    // updates it). The archive has one folder around its files, named after the version.
    ArchiveRecipe {
        id: "duplicati",
        repo: "duplicati/duplicati",
        layout: ArchiveLayout {
            entry: "duplicati-server",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "System;Archiving;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 1_700, bytes: 230_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["--webservice-interface=loopback", "--webservice-port=8200", "--server-datafolder=./data", "--disable-update-check"],
            env: &[],
            port: 8200,
            path: "/",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v2.4.1.1_stable_2026-11-25",
                name: "duplicati-2.4.1.1_stable_2026-11-25-linux-x64-cli.zip",
                size: 90_018_765,
                sha256: "c5c6a40dd2be05bc49e33a38d15558f3611aff79ec0e1df6bf7837924acae597",
            },
            Receipt {
                tag: "v2.4.1.2_stable_2026-11-30",
                name: "duplicati-2.4.1.2_stable_2026-11-30-linux-x64-cli.zip",
                size: 90_019_470,
                sha256: "5480981a3244af06b3d08aca0694a5099d56c7bd13cd066938302bd0c5097488",
            },
        ],
    },
    // Navidrome is one program (a Go server with its web pages inside) next to a LICENSE and a README. `--address` keeps it on
    // the loopback address, and its database, cache and plugins go to `data/` of its folder (the music folder is
    // `data/music`, which the user creates). "Open" is `/ping` answering 200 (`docs/verification/cicli-linux-linux-f/navidrome`).
    ArchiveRecipe {
        id: "navidrome",
        repo: "navidrome/navidrome",
        layout: ArchiveLayout {
            entry: "navidrome",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "AudioVideo;Audio;Music;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 8, bytes: 120_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &[
                "--address",
                "127.0.0.1",
                "--port",
                "4533",
                "--datafolder",
                "./data",
                "--cachefolder",
                "./data/cache",
                "--musicfolder",
                "./data/music",
                "--nobanner",
            ],
            env: &[],
            port: 4533,
            path: "/ping",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v0.64.2",
                name: "navidrome_0.64.2_linux_amd64.tar.gz",
                size: 24_712_357,
                sha256: "fdd87fd107818667c2c50bc24dc6ce856962c795b3822a91f95c066cfad2c53e",
            },
            Receipt {
                tag: "v0.65.0",
                name: "navidrome_0.65.0_linux_amd64.tar.gz",
                size: 26_428_854,
                sha256: "27a0509daa301c42a8e2b72acbec5152ac549b53f34f882eb48354c68ee7a3e8",
            },
        ],
    },
    // Portainer's archive has one folder around a program (`portainer`) and its `public/` pages. Its three listeners
    // (web `--bind`, HTTPS `--bind-https`, and the edge tunnel `--tunnel-addr`/port 8000) are all put on the loopback address;
    // the database and the keys it makes go to `data/`. "Open" is `/api/system/status` answering 200
    // (`docs/verification/cicli-linux-linux-f/portainer-ce`).
    ArchiveRecipe {
        id: "portainer-ce",
        repo: "portainer/portainer",
        layout: ArchiveLayout {
            entry: "portainer",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "System;Network;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 120, bytes: 220_000_000 },
        flat: false,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["--bind", "127.0.0.1:9000", "--bind-https", "127.0.0.1:9443", "--tunnel-addr", "127.0.0.1", "--data", "./data", "--assets", "./"],
            env: &[],
            port: 9000,
            path: "/api/system/status",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "2.45.3",
                name: "portainer-2.45.3-linux-amd64.tar.gz",
                size: 44_172_112,
                sha256: "ab4ed7d58855f37d94c58d0a4316da5a1c13348269268a64486664a04de3b6a1",
            },
            Receipt {
                tag: "2.45.4",
                name: "portainer-2.45.4-linux-amd64.tar.gz",
                size: 44_210_087,
                sha256: "785524df829f847f55126baab67bf554dbf3413efd29ea7a643c4f57a655c1dc",
            },
        ],
    },
    // SFTPGo ships its program with its web pages (`static/`, `templates/`, `openapi/`) at the top of the archive, with no
    // folder around them. `--config-dir ./data` puts the database and the host keys it makes in `data/`; the pages are found from
    // there (`../static`). The web admin and the SFTP listener are put on the loopback address; every other listener is off by
    // default. "Open" is `/healthz` answering 200 (`docs/verification/cicli-linux-linux-g/sftpgo`). The archive is a `.tar.xz`.
    ArchiveRecipe {
        id: "sftpgo",
        repo: "drakkan/sftpgo",
        layout: ArchiveLayout {
            entry: "sftpgo",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Network;FileTransfer;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 400, bytes: 200_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["serve", "--config-dir", "./data"],
            env: &[
                ("SFTPGO_HTTPD__BINDINGS__0__ADDRESS", "127.0.0.1"),
                ("SFTPGO_HTTPD__BINDINGS__0__PORT", "8080"),
                ("SFTPGO_HTTPD__STATIC_FILES_PATH", "../static"),
                ("SFTPGO_HTTPD__TEMPLATES_PATH", "../templates"),
                ("SFTPGO_HTTPD__OPENAPI_PATH", "../openapi"),
                ("SFTPGO_SMTP__TEMPLATES_PATH", "../templates"),
                ("SFTPGO_SFTPD__BINDINGS__0__ADDRESS", "127.0.0.1"),
                ("SFTPGO_SFTPD__BINDINGS__0__PORT", "2022"),
            ],
            port: 8080,
            path: "/healthz",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v2.7.5",
                name: "sftpgo_v2.7.5_linux_x86_64.tar.xz",
                size: 14_974_788,
                sha256: "6bfecb99d17e0dc53c3b019100e3577d0e591876b3c593847ee4ab3b25952ffa",
            },
            Receipt {
                tag: "v2.7.6",
                name: "sftpgo_v2.7.6_linux_x86_64.tar.xz",
                size: 16_285_680,
                sha256: "71f5c9ae3284fc20bb606b2cf396db49645f9bdf4dba770cd76d6fd4720d5cb4",
            },
        ],
    },
    // Velociraptor is one program in a `.gz` (the file inside is the program). `gui` is its single-computer mode: it keeps
    // its datastore in `data/`, brings up the console on `127.0.0.1:8889` (HTTPS) and its monitoring page on `127.0.0.1:8003`;
    // `--noclient` leaves out the endpoint agent and `--nobrowser` the browser. "Open" is the monitoring page answering
    // 200 (`/metrics`), because the console itself speaks HTTPS only. In this mode the console needs no password: whoever
    // can reach 127.0.0.1 is its administrator (`docs/verification/cicli-linux-linux-g/velociraptor`).
    ArchiveRecipe {
        id: "velociraptor",
        repo: "Velocidex/velociraptor",
        layout: ArchiveLayout {
            entry: "velociraptor",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "System;Security;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 1, bytes: 160_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["gui", "--datastore", "./data", "--nobrowser", "--noclient", "--nobanner"],
            env: &[],
            port: 8003,
            path: "/metrics",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v0.77.3",
                name: "velociraptor-v0.77.3-linux-amd64.gz",
                size: 30_350_671,
                sha256: "c2c4eb585f16b622cd57de04995a7a13c076ee455bc2a828fd9243cec2ccfed8",
            },
            Receipt {
                tag: "v0.77.4",
                name: "velociraptor-v0.77.4-linux-amd64.gz",
                size: 30_819_627,
                sha256: "890c1b8458276909cfbbfb2edad2e0b9c31672b95532e41516c39d2537925157",
            },
        ],
    },
    // WireGuard Portal is one program with no extension. It keeps its database in `data/` of its folder. Its web page and
    // its metrics page are both put on the loopback address. "Open" is `/api/v0/config/settings` answering 200
    // (`docs/verification/cicli-linux-linux-g/wg-portal`). It manages WireGuard interfaces only when it runs with the
    // rights to (the launcher starts it as the user), so here it is the portal and its database.
    ArchiveRecipe {
        id: "wg-portal",
        repo: "h44z/wg-portal",
        layout: ArchiveLayout {
            entry: "wg-portal",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Network;Security;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 1, bytes: 120_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &[],
            env: &[
                ("WG_PORTAL_WEB_LISTENING_ADDRESS", "127.0.0.1:8888"),
                ("WG_PORTAL_WEB_EXTERNAL_URL", "http://127.0.0.1:8888"),
                ("WG_PORTAL_STATISTICS_LISTENING_ADDRESS", "127.0.0.1:8787"),
            ],
            port: 8888,
            path: "/api/v0/config/settings",
            status: &[200],
        }),
        receipts: &[
            Receipt {
                tag: "v2.3.0",
                name: "wg-portal_linux_amd64",
                size: 43_237_538,
                sha256: "241b6d9bd90c95dd6c9f29aec91c517023883a4086858c9c107527684ae09f61",
            },
            Receipt {
                tag: "v2.3.1",
                name: "wg-portal_linux_amd64",
                size: 43_237_538,
                sha256: "f7399f7d7bd84169509c0fa5b3826687a01c284f0d3a5ad0877bdd6f43f14e51",
            },
        ],
    },
    // SilverBullet's `.zip` holds one program. It serves the folder it is given (`space/`, the user's notes) on the loopback
    // address. The first visit (an empty folder) is its setup page, which redirects (307); once the folder holds notes the
    // server asks for a login (401). Either answer is "open" (`docs/verification/cicli-linux-linux-g/silverbullet`).
    ArchiveRecipe {
        id: "silverbullet",
        repo: "silverbulletmd/silverbullet",
        layout: ArchiveLayout {
            entry: "silverbullet",
            keep: &[],
            user_folders: &[UserFolder { path: "space", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Office;TextEditor;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 1, bytes: 120_000_000 },
        flat: true,
        secrets: &[],
        entry_from: None,
        deb_root: None,
        service: Some(Service {
            args: &["--hostname", "127.0.0.1", "--port", "3000", "./space"],
            env: &[],
            port: 3000,
            path: "/",
            status: &[200, 302, 303, 307, 401],
        }),
        receipts: &[
            Receipt {
                tag: "3.0.0",
                name: "silverbullet-server-linux-x86_64.zip",
                size: 21_047_921,
                sha256: "8fd5f051a735be9bef2705fe5d4a743b654f0e9b4c970843f0798508d0e9510e",
            },
            Receipt {
                tag: "3.0.1",
                name: "silverbullet-server-linux-x86_64.zip",
                size: 21_077_446,
                sha256: "daf4455383dbb90176c0abc7d70095b15dc88e71cf411cd29f0bcc56a7f08f14",
            },
        ],
    },
    // Pocket ID is one program with no extension. It needs a key of its own (`ENCRYPTION_KEY`) that the launcher makes for each
    // installation, keeps in `data/.encryption-key` (mode 0o600) and gives it through the environment. The sign-in domain
    // (WebAuthn) must be a name, not an IP address, so the address is `localhost` while the program listens on `127.0.0.1`
    // only. "Open" is `/healthz` answering 204 (`docs/verification/cicli-linux-linux-g/pocket-id`).
    ArchiveRecipe {
        id: "pocket-id",
        repo: "pocket-id/pocket-id",
        layout: ArchiveLayout {
            entry: "pocket-id",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Network;Security;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 1, bytes: 160_000_000 },
        flat: true,
        service: Some(Service {
            args: &[],
            env: &[("HOST", "127.0.0.1"), ("PORT", "1411"), ("APP_URL", "http://localhost:1411"), ("ANALYTICS_DISABLED", "true")],
            port: 1411,
            path: "/healthz",
            status: &[200, 204],
        }),
        secrets: &[Secret { env: "ENCRYPTION_KEY", file: "data/.encryption-key", bytes: 32 }],
        entry_from: None,
        deb_root: None,
        receipts: &[
            Receipt {
                tag: "v2.19.2",
                name: "pocket-id_linux_amd64",
                size: 80_273_568,
                sha256: "85881ea87d78710c34f127b2d849d27dd7e69963723d9e590f66de26e87fc4fb",
            },
            Receipt {
                tag: "v2.19.3",
                name: "pocket-id_linux_amd64",
                size: 80_273_568,
                sha256: "9c70adaaa4e4490c8b4db882de724f8a0672573ca50ba59d5250d3b40ab72a6b",
            },
        ],
    },
    // Vikunja's `.zip` holds the program with the version in its file name (`vikunja-v2.8.0-linux-amd64`), a checksum file, a
    // sample configuration and the licence: the program is installed as `vikunja`. Its address, database and files go to
    // `data/` of the folder (its own default would be `~/.local/share/vikunja`); the key that signs sessions is made by the
    // launcher for each installation. "Open" is `/health` answering 200 (`docs/verification/cicli-linux-linux-g/vikunja`).
    ArchiveRecipe {
        id: "vikunja",
        repo: "go-vikunja/vikunja",
        layout: ArchiveLayout {
            entry: "vikunja",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Office;ProjectManagement;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 10, bytes: 200_000_000 },
        flat: true,
        service: Some(Service {
            args: &[],
            env: &[
                ("VIKUNJA_SERVICE_ROOTPATH", "."),
                ("VIKUNJA_SERVICE_INTERFACE", "127.0.0.1:3456"),
                ("VIKUNJA_SERVICE_PUBLICURL", "http://127.0.0.1:3456/"),
                ("VIKUNJA_DATABASE_TYPE", "sqlite"),
                ("VIKUNJA_DATABASE_PATH", "./data/vikunja.db"),
                ("VIKUNJA_FILES_BASEPATH", "./data/files"),
                ("VIKUNJA_METRICS_ENABLED", "false"),
            ],
            port: 3456,
            path: "/health",
            status: &[200],
        }),
        secrets: &[Secret { env: "VIKUNJA_SERVICE_SECRET", file: "data/.secret", bytes: 32 }],
        entry_from: Some(EntryFrom { prefix: "vikunja-v", suffix: "-linux-amd64" }),
        deb_root: None,
        receipts: &[
            Receipt {
                tag: "v2.7.1",
                name: "vikunja-v2.7.1-linux-amd64-full.zip",
                size: 49_223_446,
                sha256: "2d0b64a477341977958067a42a32655b74f5e72e6eb02f57942faa19d9ee76ad",
            },
            Receipt {
                tag: "v2.8.0",
                name: "vikunja-v2.8.0-linux-amd64-full.zip",
                size: 48_797_521,
                sha256: "0b6ba2934bd432eefaa4209b0f96d20b7f7cd7f7be0269dd79071979c4363423",
            },
        ],
    },
    // Grafana's `.deb` is opened without root: only `usr/share/grafana` of it (the program, `conf/`, `public/`, the bundled plugins)
    // becomes the app folder, and nothing of `/etc`, `/usr/sbin` or its systemd unit is used. The program is started from
    // `bin/`, finds its home folder from there, and keeps its database, logs and plugins in `data/` (paths in `GF_PATHS_*` are
    // relative to that home). It listens on `127.0.0.1:3000` only, sends no usage report and installs no plugin from the network.
    // "Open" is `/api/health` answering 200 (`docs/verification/cicli-linux-linux-h/grafana`).
    ArchiveRecipe {
        id: "grafana",
        repo: "grafana/grafana",
        layout: ArchiveLayout {
            entry: "bin/grafana",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Development;Monitor;",
        wm_class: None,
        programs: &[SystemProgram { name: "xz", debian_package: "xz-utils" }],
        limits: Limits { entries: 15_000, bytes: 2_000_000_000 },
        flat: true,
        service: Some(Service {
            args: &["server"],
            env: &[
                ("GF_SERVER_HTTP_ADDR", "127.0.0.1"),
                ("GF_SERVER_HTTP_PORT", "3000"),
                ("GF_PATHS_DATA", "data"),
                ("GF_PATHS_LOGS", "data/log"),
                ("GF_PATHS_PLUGINS", "data/plugins"),
                ("GF_PLUGINS_PREINSTALL_DISABLED", "true"),
                ("GF_ANALYTICS_REPORTING_ENABLED", "false"),
                ("GF_ANALYTICS_CHECK_FOR_UPDATES", "false"),
                ("GF_ANALYTICS_CHECK_FOR_PLUGIN_UPDATES", "false"),
            ],
            port: 3000,
            path: "/api/health",
            status: &[200],
        }),
        secrets: &[],
        entry_from: None,
        deb_root: Some("usr/share/grafana"),
        receipts: &[
            Receipt {
                tag: "v13.3.2",
                name: "grafana_13.3.2_44555861735_linux_amd64.deb",
                size: 401_742_676,
                sha256: "ab62d8122404cc7510778d4f1c8cd7e8414b95f781a7a3d13f89f07ebb9382a6",
            },
            Receipt {
                tag: "v13.4.0",
                name: "grafana_13.4.0_47910217634_linux_amd64.deb",
                size: 410_781_540,
                sha256: "9166bed5a2579e2f03d21b346b39aca4a5ea9ff622427f47f2442b6d751d887d",
            },
        ],
    },
    // Calibre-Web's `.deb` holds one PyInstaller folder in `/opt/calibre-web` and needs only libc and zlib: it is opened without
    // root and that folder becomes the app folder. Its settings database, its log and its Google Drive database go to `data/`,
    // and it listens on `127.0.0.1:8083` only. "Open" is the start page answering 302 or 200
    // (`docs/verification/cicli-linux-linux-h/calibre-web`).
    ArchiveRecipe {
        id: "calibre-web",
        repo: "janeczku/calibre-web",
        layout: ArchiveLayout {
            entry: "calibreweb",
            keep: &[],
            user_folders: &[UserFolder { path: "data", shipped: &[] }],
            libraries: &NO_LIBRARIES,
            plain_path_only: false,
        },
        icon: None,
        categories: "Office;Literature;",
        wm_class: None,
        programs: &[SystemProgram { name: "zstd", debian_package: "zstd" }],
        limits: Limits { entries: 10_000, bytes: 700_000_000 },
        flat: true,
        service: Some(Service {
            args: &["-p", "data/app.db", "-g", "data/gdrive.db", "-o", "data/calibre-web.log", "-i", "127.0.0.1"],
            env: &[("CALIBRE_PORT", "8083")],
            port: 8083,
            path: "/",
            status: &[200, 302],
        }),
        secrets: &[],
        entry_from: None,
        deb_root: Some("opt/calibre-web"),
        receipts: &[
            Receipt {
                tag: "0.6.26",
                name: "calibre-web_0.6.26_amd64.deb",
                size: 75_644_040,
                sha256: "cd33fc8eabef455ba649daaabbd3e5411683adab9ac39e8ed605447d1b5efc42",
            },
            Receipt {
                tag: "0.6.27",
                name: "calibre-web_0.6.27_amd64.deb",
                size: 73_113_812,
                sha256: "4c586f53bca0584f9f76b808cbead70350d1813274b425be6ba480d4668efe93",
            },
        ],
    },
    // ARCHIVE-RECIPES-END
];

const NO_LIBRARIES: [SystemLibrary; 0] = [];

/// The recipe of the first of `stems` that has one.
pub fn recipe(stems: &[&str]) -> Option<&'static ArchiveRecipe> {
    RECIPES.iter().find(|recipe| stems.contains(&recipe.id))
}

/// The recipe of an app, only when its repository is the reviewed one.
pub fn recipe_of(id: &str, repo: &str) -> Option<&'static ArchiveRecipe> {
    RECIPES.iter().find(|recipe| recipe.id == id && recipe.repo == repo)
}

/// How the app opens when it is a program without a window; `None` for every other app.
pub fn service_of(id: &str, repo: &str) -> Option<&'static Service> {
    recipe_of(id, repo).and_then(|recipe| recipe.service.as_ref())
}

/// The layout of the app `id`, for the installer's shared archive code.
pub fn layout(id: &str) -> Option<&'static ArchiveLayout> {
    RECIPES.iter().find(|recipe| recipe.id == id).map(|recipe| &recipe.layout)
}

/// Whether `asset` is the reviewed `.tar.gz` of `release`: the exact release, file name, URL, size
/// and SHA-256 of one receipt. A digest that GitHub reports for the file must be the receipt's.
pub fn asset_matches(recipe: &ArchiveRecipe, release: &Release, asset: &Asset) -> bool {
    let Some(version) = release.version.as_ref() else {
        return false;
    };
    let Some(receipt) = recipe.receipts.iter().find(|receipt| receipt.tag == release.tag) else {
        return false;
    };
    !release.prerelease
        && version.pre.is_empty()
        && (version.build.is_empty() || keeps_publisher_revision(recipe.repo))
        && release_tag_version(recipe.repo, &release.tag).as_ref() == Some(version)
        && asset.name == receipt.name
        && asset.url == format!("{}{}/{}", download_prefix(recipe.repo), release.tag, receipt.name)
        && asset.size == receipt.size
        && is_hex64(receipt.sha256)
        && asset.sha256.as_deref() == Some(receipt.sha256)
}

/// Duplicati's stable versions carry a fourth, update-significant number that the version rules keep as the build part
/// (`2.4.1.2` is 2.4.1 with revision 2): it is the stable number, not a pre-release marker.
fn keeps_publisher_revision(repo: &str) -> bool {
    repo == crate::curated::DUPLICATI.repo
}

/// Gives each asset of `repo`'s release `tag` that has a receipt the receipt's SHA-256 when the
/// publisher's own list gave none. A digest that is already there stays, so a different one makes
/// the asset fail [`asset_matches`] instead of being overwritten.
pub fn add_digests(repo: &str, tag: &str, assets: &mut [Asset]) {
    let Some(recipe) = RECIPES.iter().find(|recipe| recipe.repo == repo) else {
        return;
    };
    for asset in assets {
        if asset.sha256.is_none()
            && let Some(receipt) = recipe.receipts.iter().find(|receipt| receipt.tag == tag && receipt.name == asset.name)
        {
            asset.sha256 = Some(receipt.sha256.to_string());
        }
    }
}

/// The kind of package every recipe here installs.
pub const KIND: PackageKind = PackageKind::TarGzFolder;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Arch, Os, Platform};

    fn release_of(recipe: &ArchiveRecipe, receipt: &Receipt) -> (Release, Asset) {
        let asset = Asset {
            name: receipt.name.into(),
            size: receipt.size,
            url: format!("{}{}/{}", download_prefix(recipe.repo), receipt.tag, receipt.name),
            sha256: Some(receipt.sha256.into()),
        };
        let release = Release {
            tag: receipt.tag.into(),
            version: release_tag_version(recipe.repo, receipt.tag),
            assets: vec![asset.clone()],
            ..Release::default()
        };
        (release, asset)
    }

    fn catalog(id: &str) -> &'static crate::curated::App {
        crate::curated::apps().iter().find(|app| app.id == id).unwrap_or_else(|| panic!("{id} is not in the catalog"))
    }

    #[test]
    fn every_recipe_is_a_catalogued_app_of_its_own_repository_with_two_distinct_stable_receipts() {
        let mut ids = std::collections::BTreeSet::new();
        for recipe in RECIPES {
            assert!(ids.insert(recipe.id), "{} twice", recipe.id);
            let app = catalog(recipe.id);
            assert_eq!(app.repo, format!("https://github.com/{}", recipe.repo), "{}", recipe.id);
            assert!(app.stars.as_ref().is_some_and(|stars| stars.count > 1_000), "{} needs more than 1000 stars", recipe.id);
            assert!(recipe.receipts.len() >= 2, "{} needs the two releases of its cycle", recipe.id);
            let tags: std::collections::BTreeSet<_> = recipe.receipts.iter().map(|receipt| receipt.tag).collect();
            let sums: std::collections::BTreeSet<_> = recipe.receipts.iter().map(|receipt| receipt.sha256).collect();
            assert_eq!((tags.len(), sums.len()), (recipe.receipts.len(), recipe.receipts.len()), "{}", recipe.id);
            for receipt in recipe.receipts {
                assert!(is_hex64(receipt.sha256) && receipt.sha256 == receipt.sha256.to_ascii_lowercase(), "{}", receipt.name);
                // An archive (`.tar.gz`, `.tar.xz`, `.zip`), a `.gz` of one program, or one program with no extension at all.
                let known = [".tar.gz", ".tar.xz", ".zip", ".gz", ".deb"].iter().any(|suffix| receipt.name.ends_with(suffix));
                assert!((known || !receipt.name.contains('.')) && receipt.size > 1_000_000, "{}", receipt.name);
                let version = release_tag_version(recipe.repo, receipt.tag).unwrap_or_else(|| panic!("{} is not a version tag", receipt.tag));
                assert!(
                    version.pre.is_empty() && (version.build.is_empty() || keeps_publisher_revision(recipe.repo)),
                    "{} is not a stable release",
                    receipt.tag
                );
            }
        }
    }

    #[test]
    fn a_layout_stays_inside_its_folder_and_names_its_entry() {
        for recipe in RECIPES {
            let layout = &recipe.layout;
            let inside =
                |path: &str| !path.is_empty() && std::path::Path::new(path).components().all(|part| matches!(part, std::path::Component::Normal(_)));
            assert!(inside(layout.entry) && !layout.entry.contains('/'), "{}", recipe.id);
            assert!(layout.keep.iter().all(|path| inside(path)), "{}", recipe.id);
            assert!(
                layout.user_folders.iter().all(|folder| inside(folder.path) && folder.shipped.iter().all(|name| inside(name) && !name.contains('/'))),
                "{}",
                recipe.id
            );
            assert!(recipe.icon.is_none_or(inside), "{}", recipe.id);
            assert!(recipe.limits.entries > 0 && recipe.limits.bytes > 0, "{}", recipe.id);
            // A kept file is one file: no `keep` path is also the path of a user folder (a folder in `keep` is skipped
            // without a word by the installer, which would lose the user's data).
            for kept in layout.keep {
                assert!(!layout.user_folders.iter().any(|folder| folder.path == *kept), "{} keeps the folder {kept}", recipe.id);
            }
        }
    }

    #[test]
    fn a_service_is_never_opened_to_the_network_and_keeps_its_data_in_the_folder() {
        for recipe in RECIPES {
            if let Some(service) = &recipe.service {
                assert_eq!(service.problem(), None, "{}", recipe.id);
                assert!(
                    !recipe.layout.user_folders.is_empty() || !recipe.layout.keep.is_empty(),
                    "{} writes data that must survive an update",
                    recipe.id
                );
            }
        }
        let open = |args: &'static [&'static str], env: &'static [(&'static str, &'static str)], port| {
            Service { args, env, port, path: "/", status: &[200] }.problem()
        };
        assert_eq!(open(&["--addr", "127.0.0.1"], &[("X_PORT", "127.0.0.1:9898")], 9898), None);
        assert!(open(&["--addr=0.0.0.0"], &[], 9898).is_some());
        assert!(open(&["--listen", ":8080"], &[], 8080).is_some());
        assert!(open(&[], &[("BIND", "[::]:80")], 8080).is_some());
        assert!(open(&[], &[], 80).is_some());
    }

    #[test]
    fn a_key_is_declared_inside_a_user_folder_and_never_on_the_command_line() {
        for recipe in RECIPES {
            for secret in recipe.secrets {
                assert_eq!(secret.problem(recipe), None, "{}", recipe.id);
            }
            if let Some(from) = recipe.entry_from {
                assert!(recipe.flat, "{}: a renamed program is at the top of a flat archive", recipe.id);
                for receipt in recipe.receipts {
                    // The name a release's file has inside is not the receipt's; what matters is that the rule is not empty.
                    assert!(!from.prefix.is_empty() && !from.suffix.is_empty(), "{} {}", recipe.id, receipt.name);
                }
            }
        }
        let recipe = RECIPES.iter().find(|recipe| recipe.service.is_some() && !recipe.layout.user_folders.is_empty()).unwrap();
        let folder = recipe.layout.user_folders[0].path;
        let file: &'static str = Box::leak(format!("{folder}/key").into_boxed_str());
        let ok = Secret { env: "SHIFT_PROOF_KEY", file, bytes: 32 };
        assert_eq!(ok.problem(recipe), None);
        let escaping: &'static str = Box::leak(format!("{folder}/../key").into_boxed_str());
        for bad in [
            Secret { file: "key", ..ok },
            Secret { file: escaping, ..ok },
            Secret { file: "/etc/key", ..ok },
            Secret { file: "elsewhere/key", ..ok },
            Secret { bytes: 8, ..ok },
            Secret { bytes: 4096, ..ok },
            Secret { env: "", ..ok },
        ] {
            assert!(bad.problem(recipe).is_some(), "{bad:?}");
        }
    }

    #[test]
    fn a_package_recipe_names_a_folder_of_the_package_and_every_receipt_is_a_package() {
        for recipe in RECIPES {
            let is_deb = |receipt: &Receipt| receipt.name.ends_with(".deb");
            match recipe.deb_root {
                Some(root) => {
                    let path = std::path::Path::new(root);
                    assert!(
                        !root.is_empty() && path.components().all(|part| matches!(part, std::path::Component::Normal(_))),
                        "{}: the folder of the package stays inside it",
                        recipe.id
                    );
                    assert!(recipe.flat && recipe.entry_from.is_none(), "{}: a package's folder becomes the app folder as it is", recipe.id);
                    assert!(recipe.receipts.iter().all(is_deb), "{}: every receipt is a package", recipe.id);
                    assert!(recipe.service.is_some(), "{}: a package is only for programs without a window, whose start the recipe sets", recipe.id);
                }
                None => assert!(!recipe.receipts.iter().any(is_deb), "{}: a package needs the folder to open", recipe.id),
            }
        }
    }

    #[test]
    fn the_name_of_a_program_with_the_version_in_it_is_matched_by_its_two_ends() {
        let from = EntryFrom { prefix: "vikunja-v", suffix: "-linux-amd64" };
        assert!(from.matches("vikunja-v2.8.0-linux-amd64"));
        assert!(!from.matches("vikunja-v2.8.0-linux-amd64.sha256"));
        assert!(!from.matches("config.yml.sample"));
        assert!(!from.matches("vikunja-v-linux-amd6"));
        let overlap = EntryFrom { prefix: "ab", suffix: "bc" };
        assert!(!overlap.matches("abc"), "the two ends can't share a letter");
    }

    #[test]
    fn the_recipes_arguments_always_stay_and_come_before_the_users() {
        let service = Service { args: &["--addr", "127.0.0.1", "--data", "./data"], env: &[], port: 5230, path: "/", status: &[200] };
        let line = |user: &[&str]| service.command_line(&user.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>());
        assert_eq!(line(&["--log-level", "debug"]).unwrap(), ["--addr", "127.0.0.1", "--data", "./data", "--log-level", "debug"]);
        assert_eq!(line(&[]).unwrap(), ["--addr", "127.0.0.1", "--data", "./data"]);
        // a lone `--` would make the recipe's own flags that follow it plain words
        assert!(line(&["--"]).is_err());
        assert!(line(&["--log-level", "debug", "--", "--addr"]).is_err());
        // the user can't change what the recipe sets, in either spelling
        assert!(line(&["--addr", "0.0.0.0"]).is_err());
        assert!(line(&["--data=/etc"]).is_err());
        assert!(line(&["--data", "/etc"]).is_err());
        // nor open the service through a flag the recipe doesn't know: every spelling of an address option is refused
        for refused in [
            &["--listen", "0.0.0.0:8080"][..],
            &["--listen=:8080"],
            &["--listen", "127.0.0.1:9000"],
            &["--bind", "192.168.1.5"],
            &["--bind", "[::]:80"],
            &["--bind-address=HOSTNAME:9898"],
            &["--bind-address", "HOSTNAME"],
            &["--bind_address=example.com"],
            &["--BIND-ADDRESS=example.com"],
            &["-bind-address=HOSTNAME:9898"],
            &["-bind-address", "HOSTNAME:9898"],
            &["-b", "example.com"],
            &["-p8080"],
            &["--host=example.com"],
            &["--hostname", "example.com"],
            &["--http", "example.com:80"],
            &["--http-port=80"],
            &["--port", "80"],
            &["--socket=/tmp/s"],
            &["--url=http://example.com"],
            &["--Addr=example.com"],
            &["HOSTNAME:9898"],
            &["--log-level", "debug", "[::1]:9000"],
        ] {
            assert!(line(refused).is_err(), "{refused:?} must be refused");
        }
        assert!(line(&["--log-level=debug", "--quiet"]).is_ok());
    }

    #[test]
    fn only_the_exact_reviewed_files_pass_the_asset_gate() {
        for recipe in RECIPES {
            for receipt in recipe.receipts {
                let (release, asset) = release_of(recipe, receipt);
                assert!(asset_matches(recipe, &release, &asset), "{} should pass", receipt.name);
                let tampered = [
                    Asset { size: asset.size + 1, ..asset.clone() },
                    Asset { sha256: Some("0".repeat(64)), ..asset.clone() },
                    Asset { sha256: None, ..asset.clone() },
                    Asset { name: format!("other-{}", asset.name), ..asset.clone() },
                    Asset { url: asset.url.replace(recipe.repo, "someone-else/fork"), ..asset.clone() },
                ];
                for bad in tampered {
                    assert!(!asset_matches(recipe, &release, &bad), "{bad:?} must fail");
                }
                assert!(!asset_matches(recipe, &Release { prerelease: true, ..release.clone() }, &asset));
                assert!(!asset_matches(recipe, &Release { tag: format!("{}-rc1", release.tag), ..release.clone() }, &asset));
                assert!(!asset_matches(recipe, &Release { version: None, ..release.clone() }, &asset));
            }
            // A release whose file is right but whose tag has no receipt is refused.
            let (mut unknown, asset) = release_of(recipe, &recipe.receipts[1]);
            unknown.tag = "v0.0.1".into();
            unknown.version = release_tag_version(recipe.repo, "v0.0.1");
            assert!(!asset_matches(recipe, &unknown, &asset));
        }
    }

    #[test]
    fn a_digest_from_the_publisher_stays_and_a_missing_one_comes_from_the_receipt() {
        for recipe in RECIPES {
            let receipt = &recipe.receipts[0];
            let name = receipt.name.to_string();
            let asset =
                |sha256: Option<&str>| Asset { name: name.clone(), size: receipt.size, url: String::new(), sha256: sha256.map(str::to_string) };
            let mut assets = [asset(None), asset(Some(&"a".repeat(64)))];
            add_digests(recipe.repo, receipt.tag, &mut assets);
            assert_eq!(assets[0].sha256.as_deref(), Some(receipt.sha256));
            assert_eq!(assets[1].sha256.as_deref(), Some("a".repeat(64).as_str()), "a different digest is never overwritten");
            let mut other_tag = [asset(None)];
            add_digests(recipe.repo, "v0.0.1", &mut other_tag);
            assert_eq!(other_tag[0].sha256, None);
            let mut other_repo = [asset(None)];
            add_digests("someone-else/fork", receipt.tag, &mut other_repo);
            assert_eq!(other_repo[0].sha256, None);
        }
    }

    #[test]
    fn the_archives_install_on_linux_x64_and_nowhere_else() {
        use crate::platform::pick_asset;
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let all = [PackageKind::AppImage, PackageKind::TarGz, PackageKind::TarXz, KIND];
        for recipe in RECIPES {
            for receipt in recipe.receipts {
                let (release, asset) = release_of(recipe, receipt);
                let picked = pick_asset(&release, &[recipe.id], linux, &all).map(|(picked, kind)| (picked.name.clone(), kind));
                assert_eq!(picked, Some((asset.name.clone(), KIND)), "{}", receipt.name);
                // The app folder is its own kind: asking only for the old tarballs finds nothing.
                assert!(pick_asset(&release, &[recipe.id], linux, &[PackageKind::AppImage, PackageKind::TarGz, PackageKind::TarXz]).is_none());
                // A file of another size is not the reviewed one.
                let mut changed = release.clone();
                changed.assets[0].size -= 1;
                assert!(pick_asset(&changed, &[recipe.id], linux, &all).is_none());
                for platform in [
                    Platform { os: Os::Linux, arch: Arch::Arm64 },
                    Platform { os: Os::Windows, arch: Arch::X64 },
                    Platform { os: Os::MacOs, arch: Arch::Arm64 },
                    Platform { os: Os::MacOs, arch: Arch::X64 },
                    Platform { os: Os::FreeBsd, arch: Arch::X64 },
                ] {
                    assert!(pick_asset(&release, &[recipe.id], platform, &all).is_none(), "{} on {platform:?}", recipe.id);
                }
            }
            assert!(crate::platform::reviewed_recipe_on(&[recipe.id], linux));
            // Duplicati's own Windows MSI is a separate route that the recipe neither adds nor removes.
            assert!(recipe.id == "duplicati" || !crate::platform::reviewed_recipe_on(&[recipe.id], Platform { os: Os::Windows, arch: Arch::X64 }));
        }
    }

    #[test]
    fn the_manifest_lists_exactly_the_apps_that_have_a_recipe_here() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        let linux: Vec<&str> = manifest["linux"]["x64"].as_array().unwrap().iter().filter_map(|id| id.as_str()).collect();
        for recipe in RECIPES {
            assert!(linux.contains(&recipe.id), "{} has a recipe and a cycle but is not in the Linux manifest", recipe.id);
        }
    }

    #[test]
    fn cardinal_tags_read_as_year_and_month_and_order_by_date() {
        let version = |tag: &str| release_tag_version("DISTRHO/Cardinal", tag);
        assert!(version("26.01") < version("26.02") && version("26.02") < version("27.01"));
        assert!(version("26.01").is_some());
        for tag in ["26.2", "v26.02", "26.02.1", "2026.02", "26.0a", "26", ""] {
            assert_eq!(version(tag), None, "{tag}");
        }
    }

    #[test]
    fn no_other_app_gets_an_archive_recipe() {
        assert!(recipe(&["umi-ocr"]).is_none());
        assert!(recipe_of("filee", "someone-else/fork").is_none());
        assert!(layout("nothing").is_none());
    }
}
