//! Packages of other publishers (a Debian package or an AppImage) that the launcher installs on Linux
//! x86_64 only.
//!
//! The rule is the one Windows MSIs follow (`docs/install-sources.md`): a version is installed on a
//! system only with a receipt for its package there (file name, size, SHA-256), added in the change
//! that records its cycle on that system. A release without a receipt is never offered; the check
//! offers the newest one that has one. Nothing here changes the answer for another system: the
//! hooks in [`crate::platform`] look at Linux x86_64 and leave every other platform to the rules it
//! had before.

use crate::PackageKind;
use crate::release::{Asset, Release, download_prefix, is_hex64, release_tag_version};

/// What the launcher needs to know about one app's package that its release name does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LotRecipe {
    /// The catalog id.
    pub id: &'static str,
    /// The only repository whose releases are read for this app.
    pub repo: &'static str,
    /// [`PackageKind::Deb`] or [`PackageKind::AppImage`].
    pub kind: PackageKind,
    /// For a `.deb`, the `Package:` field: what `dpkg-query` lists once it is installed. Empty for an AppImage.
    pub package: &'static str,
    /// For a `.deb`, the program the package puts in `/usr/bin`, which the launcher starts. Empty for an AppImage.
    pub executable: &'static str,
}

impl LotRecipe {
    /// The file extension of the package this recipe installs.
    pub fn suffix(&self) -> &'static str {
        match self.kind {
            PackageKind::AppImage => ".AppImage",
            PackageKind::LinuxExecutable => "",
            _ => ".deb",
        }
    }
}

/// Apps that completed install, launch, update and removal from their official package on Linux x86_64.
pub const RECIPES: &[LotRecipe] = &[
    LotRecipe {
        id: "clash-verge-rev",
        repo: "clash-verge-rev/clash-verge-rev",
        kind: PackageKind::Deb,
        package: "clash-verge",
        executable: "clash-verge",
    },
    LotRecipe { id: "deepchat", repo: "ThinkInAIXYZ/deepchat", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "codenomad", repo: "NeuralNomadsAI/CodeNomad", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "vibe-transcribe", repo: "thewh1teagle/vibe", kind: PackageKind::Deb, package: "vibe", executable: "vibe" },
    LotRecipe { id: "pdfsam-basic", repo: "torakiki/pdfsam", kind: PackageKind::Deb, package: "pdfsam-basic", executable: "pdfsam" },
    LotRecipe { id: "chainner", repo: "chaiNNer-org/chaiNNer", kind: PackageKind::Deb, package: "chainner", executable: "chainner" },
    LotRecipe {
        id: "rescuezilla",
        repo: "rescuezilla/rescuezilla",
        kind: PackageKind::Deb,
        package: "rescuezilla",
        executable: "/usr/sbin/rescuezilla",
    },
    LotRecipe {
        id: "rocketchat",
        repo: "RocketChat/Rocket.Chat.Electron",
        kind: PackageKind::Deb,
        package: "rocketchat",
        executable: "/opt/Rocket.Chat/rocketchat-desktop",
    },
    LotRecipe { id: "opendeck", repo: "nekename/OpenDeck", kind: PackageKind::Deb, package: "opendeck", executable: "opendeck" },
    LotRecipe { id: "solomd", repo: "zhitongblog/solomd", kind: PackageKind::Deb, package: "solo-md", executable: "SoloMD" },
    LotRecipe { id: "zeal", repo: "zealdocs/zeal", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe {
        id: "sonic-visualiser",
        repo: "sonic-visualiser/sonic-visualiser",
        kind: PackageKind::Deb,
        package: "sonic-visualiser",
        executable: "sonic-visualiser",
    },
    LotRecipe { id: "ganttproject", repo: "bardsoftware/ganttproject", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "esearch", repo: "xushengfeng/eSearch", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "doop", repo: "doop-design/doop", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "koboldcpp", repo: "LostRuins/koboldcpp", kind: PackageKind::LinuxExecutable, package: "", executable: "" },
    LotRecipe { id: "lrcget", repo: "tranxuanthang/lrcget", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "readany", repo: "codedogQBY/ReadAny", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "clypra", repo: "AIEraDev/Clypra", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "mimi", repo: "yuxino/Mimi", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "hula", repo: "HuLaSpark/HuLa", kind: PackageKind::Deb, package: "hu-la", executable: "hula" },
    LotRecipe {
        id: "mattermost",
        repo: "mattermost/desktop",
        kind: PackageKind::Deb,
        package: "mattermost-desktop",
        executable: "/opt/Mattermost/com.Mattermost.Desktop",
    },
    LotRecipe { id: "kensaku", repo: "yjid/kensaku", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "dashbeam", repo: "tonyantony300/dashbeam", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "lap", repo: "julyx10/lap", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "capptivo", repo: "SECHAK-AG/capptivo", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "blinko", repo: "blinkospace/blinko", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "frpc-desktop", repo: "luckjiawei/frpc-desktop", kind: PackageKind::Deb, package: "frpc-desktop", executable: "frpc-desktop" },
    LotRecipe { id: "ueli", repo: "oliverschwendener/ueli", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "wasabi-wallet", repo: "WalletWasabi/WalletWasabi", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "koharu", repo: "koharu-rs/koharu", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "beekeeper-studio", repo: "beekeeper-studio/beekeeper-studio", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "anythingllm", repo: "Mintplex-Labs/anything-llm", kind: PackageKind::AppImage, package: "", executable: "" },
    // LOT-APPS-END
];

/// The recipe of the first of `stems` that has one.
pub fn recipe(stems: &[&str]) -> Option<&'static LotRecipe> {
    RECIPES.iter().find(|recipe| stems.contains(&recipe.id))
}

/// The recipe of an app, only when its repository is the reviewed one.
pub fn recipe_of(id: &str, repo: &str) -> Option<&'static LotRecipe> {
    RECIPES.iter().find(|recipe| recipe.id == id && recipe.repo == repo)
}

/// The program the launcher starts for an app installed from a Debian package: the recipe's, else `id`.
pub fn executable(id: &str) -> &str {
    RECIPES.iter().find(|recipe| recipe.id == id && !recipe.executable.is_empty()).map_or(id, |recipe| recipe.executable)
}

/// `(app id, tag, file name, bytes, SHA-256)` of every package that has completed its cycle. The hash is
/// that of the file the launcher downloaded, measured with `sha256sum` on a separate download too.
const RECEIPTS: &[(&str, &str, &str, u64, &str)] = &[
    ("clash-verge-rev", "v2.5.9", "Clash.Verge_2.5.9_amd64.deb", 103_358_910, "f1466d934ead64d46b64351e6789f1823b24a794f834965a2c3a97bfdc667261"),
    ("clash-verge-rev", "v2.5.10", "Clash.Verge_2.5.10_amd64.deb", 103_408_266, "add8564811ba4d2305da443288d23a26c5ed19674b676a0bb58b99ec4f7d13cf"),
    ("deepchat", "v1.1.3", "DeepChat-1.1.3-linux-x86_64.AppImage", 408_276_328, "67b9065aecd8c9d4f88fc85dd2f78f47c8d67f1c86c52077cd0280b476ef9d86"),
    ("deepchat", "v1.1.4", "DeepChat-1.1.4-linux-x86_64.AppImage", 401_749_554, "d09d9818d3f4bd4a7e347555a4223dc9b912e210b7fa27be1dfcb12e338e5721"),
    (
        "codenomad",
        "v1.1.0",
        "CodeNomad-Tauri-linux-x64-1.1.0.AppImage",
        186_120_696,
        "cc5d82dbd45b4987857db043e276bd986ae040d78d85750f618f8b4b58943ca3",
    ),
    (
        "codenomad",
        "v1.2.0",
        "CodeNomad-Tauri-linux-x64-1.2.0.AppImage",
        229_386_744,
        "385a06be4035eceffc37a5584c3ec118a88702d11f63a8a27de9663f21572d08",
    ),
    ("vibe-transcribe", "v3.3.5", "vibe_3.3.5_amd64.deb", 35_838_562, "37a39256b0bb17b0dcbb13370e43f7f5f03242e32e4b7a2ab516535842c87c79"),
    ("vibe-transcribe", "v3.3.8", "vibe_3.3.8_amd64.deb", 35_774_670, "1c0b4042874241cf98de2918d3e131d4df7ea44e4619ef6a7945a2a7a9dea0be"),
    ("pdfsam-basic", "v6.0.10", "pdfsam-basic_6.0.10-1_amd64.deb", 99_564_780, "484106b1b87f7d0747c2f6486cdbb6776d9f99a186cf712aa98f0b48d5e2ba85"),
    ("pdfsam-basic", "v6.0.11", "pdfsam-basic_6.0.11-1_amd64.deb", 99_754_854, "31260d8bdf0812843386522d647e08e322cc59a5ff1ca0481e67f2c5ef0e1ce7"),
    ("chainner", "v0.26.0", "chaiNNer_0.26.0-x64-linux-debian.deb", 105_398_956, "8815617cba23c7a89c34e2a9faa2d5906d12c6ceffb36afbe6f8aeeeb67b4d44"),
    ("chainner", "v0.26.1", "chaiNNer_0.26.1-x64-linux-debian.deb", 105_493_614, "1acfa45ca27a38be85c1c3599a5e947693a190264e279c861f5eeeff0486a315"),
    ("rescuezilla", "2.6.1", "rescuezilla_2.6.1-1_all.deb", 544_874, "add3a4cd132581588a08aa189f2ad925231ad2ec051a829ea681971b55608664"),
    ("rescuezilla", "2.6.2", "rescuezilla_2.6.2-1_all.deb", 571_846, "5a97b79660f644662f6a16080743ec1f5e3ae80aa8a6a602377aa22982c1842b"),
    ("rocketchat", "4.19.3", "rocketchat-4.19.3-linux-amd64.deb", 98_373_952, "4600bb0c88b7e86811e99b258cff81628086626609403b0f7bbe06556549007d"),
    ("rocketchat", "4.19.4", "rocketchat-4.19.4-linux-amd64.deb", 98_392_656, "de18eb1cdc3d674fd9e4e6bec3ecf6b15333f91c859c1fd61f13ca4283fb239c"),
    ("opendeck", "v2.14.2", "opendeck_2.14.2_amd64.deb", 39_682_718, "0ba2edda22c6f69d1b57bbd291676b9c3e1614cb654929ad20795379adc72406"),
    ("opendeck", "v2.14.3", "opendeck_2.14.3_amd64.deb", 39_526_008, "436036424d39ced7351057520c564669e8dc1af6d01c72fa1763c7b21a528d7c"),
    ("solomd", "v5.4.6", "SoloMD_5.4.6_amd64.deb", 17_418_730, "0dc95ae9cb00e84123e8a5b949b4382a0c7d06e0ecdabbad0f37788d0ce5d260"),
    ("solomd", "v5.4.7", "SoloMD_5.4.7_amd64.deb", 17_447_216, "f8fdde199cd7178760a263a403f9642fd7865c26f8f031348787142392bc8ea7"),
    ("zeal", "v0.9.1", "Zeal-0.9.1-x86_64.AppImage", 135_678_456, "25de0c73f9e45b6a3b50406f80c1b6580fe7f941381ea75e6739a51636ecb746"),
    ("zeal", "v0.9.2", "Zeal-0.9.2-x86_64.AppImage", 134_593_016, "fd622cfc209b5bb9a6cd71892ad0ab129fd9889a3e90f539599a81e1e2afe452"),
    ("sonic-visualiser", "sv_v5.2", "sonic-visualiser_5.2_amd64.deb", 4_978_208, "ef75acaefa5021fd7d0d249ba0d368d8d1c253f6ce86a5b7c3185a8902d0da72"),
    (
        "sonic-visualiser",
        "sv_v5.2.1",
        "sonic-visualiser_5.2.1_amd64.deb",
        4_975_082,
        "32d08e89a5fdb869a602bb942abfbbf8eaacc5bc7060f86dc08bb0dfcb395bdf",
    ),
    (
        "ganttproject",
        "ganttproject-3.3.3330",
        "ganttproject-3.3.3330.AppImage",
        184_543_736,
        "313050ed8224c9b9d04433d35872cb2ebf867de16d0e732ba863578a642f8872",
    ),
    (
        "ganttproject",
        "ganttproject-3.4.3400",
        "ganttproject-3.4.3400.AppImage",
        170_699_256,
        "2f63b46ef6bf76772fed19b3e05cff4ef695b2abcbe4dfd6124ec4d084a496fd",
    ),
    ("esearch", "15.7.1", "eSearch-15.7.1-linux-x64.AppImage", 380_012_185, "553e5ddb746bdf57a199e7fdee79acb4bdda1d6c832eb3be87538e678c7e59fb"),
    ("esearch", "15.8.0", "eSearch-15.8.0-linux-x64.AppImage", 381_275_079, "6309f5e927aa27e4e45b17f30cb6b5541f4512f4d98eaf24b78a7313fd45855f"),
    ("doop", "desktop-v0.15.1", "doop_0.15.1_amd64.AppImage", 84_290_040, "c64e6d8537eb83263e139337536002988fb803a93ab0eb60b2a0d9062c1bad14"),
    ("doop", "desktop-v0.15.2", "doop_0.15.2_amd64.AppImage", 84_302_328, "cd11bafd0ae85df23299cce3d4d33bb4cca3c834523d38d87e4ff659be51e6db"),
    ("koboldcpp", "v1.125.1", "koboldcpp-linux-x64-nocuda", 110_715_296, "bac6758da1a72e04175bf619d32cc09c33b1891b8dd224fd6b8afbc182801397"),
    ("koboldcpp", "v1.126.2", "koboldcpp-linux-x64-nocuda", 109_352_008, "cbb0007d7b96ae6dc030af947601cf30f3ac1128f1c08eea9f6f96e80b1ea269"),
    ("lrcget", "2.2.1", "lrcget_2.2.1_amd64.AppImage", 148_118_008, "57664c9268fe49c0352b68c379269b78d2a091f1a0991fb845ee9681465623a1"),
    ("lrcget", "2.2.2", "lrcget_2.2.2_amd64.AppImage", 148_130_296, "3424720c2166789e27805a51dbe231567c64c87c309160c31d5931db98222452"),
    ("readany", "v1.3.6", "ReadAny_1.3.6_amd64.AppImage", 100_186_616, "286126f2b3af07218973c00575dc388cc379340e9681c197735432b41cb02640"),
    ("readany", "v1.3.7", "ReadAny_1.3.7_amd64.AppImage", 101_374_456, "d3067cfb57f106f31f460794d7c2f5d8f10b90c9b25b33cb3a96b01f7a29218a"),
    ("clypra", "v1.9.0", "Clypra_1.9.0_amd64.AppImage", 176_597_496, "09747280e43881e375b4e21d82fd5f19f8ab61ae7bd383f33ed3c50695c636a2"),
    ("clypra", "v1.9.1", "Clypra_1.9.1_amd64.AppImage", 176_581_112, "f29fa995bfb02c252408be706e657a0da319636feac24bd699b8fb28c08609be"),
    ("mimi", "v1.7.15", "mimi_1.7.15_amd64.AppImage", 85_412_344, "1e2ad473149eae1ef7d27826e916a9148a6165ade74fa1889b60542367cb9d5a"),
    ("mimi", "v1.7.16", "mimi_1.7.16_amd64.AppImage", 85_883_384, "03912bb191ea12b5642b7c78c2ab61ae40f14e782b9bfb13f5959c0f95a3fea1"),
    ("hula", "v3.0.8", "HuLa_3.0.8_amd64.deb", 38_436_438, "63b7b373c4d95eb9acdd328bbe72dbe9d922ee291123d0e028b11aec35e991d2"),
    ("hula", "v3.0.9", "HuLa_3.0.9_amd64.deb", 38_428_628, "9bdba188de092a542204f8449c6b387ae5f5ad639af551f705191e4231db4235"),
    ("mattermost", "v6.4.0", "mattermost-desktop_6.4.0-1_amd64.deb", 106_859_748, "8724b25e13563bc6d952e125ded2a65d809818199627ebb5ef4b1daf83ab5b80"),
    ("mattermost", "v6.4.1", "mattermost-desktop_6.4.1-1_amd64.deb", 107_154_220, "8a9e572de5db10f613732babe3fb7974006989f07cea1fb6170b30840fdf35ba"),
    ("kensaku", "v1.0.19", "kensaku_1.0.19_amd64.AppImage", 103_860_728, "c0fdc8097298c038f760d5e547cedc54a8b8d34bd607378090d9186294f9354d"),
    ("kensaku", "v1.0.20", "kensaku_1.0.20_amd64.AppImage", 103_856_632, "221dfc4d774de17e13604f39018b3a2c00e83bc52a68a9a464fa31a9a29f77a5"),
    ("dashbeam", "v0.7.2", "DashBeam_0.7.2_amd64.AppImage", 96_737_784, "7ee12db9cabd04dfffc05e1661317579ddbd8f04da12df9cc738dba1102726ea"),
    ("dashbeam", "v0.7.3", "DashBeam_0.7.3_amd64.AppImage", 97_417_720, "a09c849f072ace203f648afc5cef529d0da85fa546bf4d359932528ca894d0a9"),
    ("lap", "v0.4.0", "Lap_0.4.0_amd64.AppImage", 288_688_632, "c7879816008413ab323ea09db1e6dd7b0691ffea5f50dd2bde4e02d82771fec5"),
    ("lap", "v0.4.1", "Lap_0.4.1_amd64.AppImage", 288_700_920, "8da6ab7df45992b299778468401216120210d739691b442c47db11557ca9f97c"),
    ("capptivo", "v1.0.3", "Capptivo_1.0.3_amd64.AppImage", 191_093_240, "3e9e39f9cc6854b189de2e092c10529eec2aac3596a9934d5dcfb7ddb184b21e"),
    ("capptivo", "v1.0.4", "Capptivo_1.0.4_amd64.AppImage", 169_228_792, "5a94d6f6fa0e739b8141f088028641a05fef862500b583b0717f66c704ea0d86"),
    ("blinko", "1.8.8", "Blinko_1.8.8_amd64.AppImage", 100_865_216, "8ef6a38ee3c07a2c603d1194a1239f6abbb39fd2ea337ce99b380e34504e9f94"),
    ("blinko", "1.8.9", "Blinko_1.8.9_amd64.AppImage", 101_377_216, "f1f48d0c6442bf9566f6cee4b2e053f0ed5205b4b15ed1dffc72d8583161c86e"),
    ("frpc-desktop", "v2.0.2", "Frpc-Desktop_2.0.2_amd64.deb", 9_006_454, "3566ef546085d73ddfb07364d5bbcea0c0663dbab84c354f9e0c08e56012f128"),
    ("frpc-desktop", "v2.0.3", "Frpc-Desktop_2.0.3_amd64.deb", 9_040_896, "3f325edacdc191f9b22c9838705547d95cd0b9154fd8df4c94137a417506a93a"),
    ("ueli", "v9.29.1", "Ueli-9.29.1.AppImage", 217_256_937, "73ce7ad59b3d6c2af79e0752496c2802bb1fde8aa6370f9717b5b09485dfaabe"),
    ("ueli", "v9.29.2", "Ueli-9.29.2.AppImage", 219_115_309, "6105bedc20ac9f5352f760f3691d538be574590fd0f627628899bb7b818194f2"),
    ("wasabi-wallet", "v2.8.4", "Wasabi-2.8.4.AppImage", 80_587_256, "cc0046ff9298d7f1adbbe227f54fb115101a7f0c0ccfb1482ffa73797b9df322"),
    ("wasabi-wallet", "v2.8.5", "Wasabi-2.8.5.AppImage", 80_583_160, "a74cc1dc5d45eac44875dd3b954c75844b17b76e0877d1d491154d6657c81824"),
    ("koharu", "0.116.3", "Koharu_0.116.3_amd64.AppImage", 202_131_960, "92b2094bf60071e4c6cc3d2986f4991eeeb7c30fa5fc7e1ae00ad97eeff2ec5c"),
    ("koharu", "0.117.0", "Koharu_0.117.0_amd64.AppImage", 202_193_400, "fc2f73e80bfe0964207bf3b8e60a89e0e29872358d00fd01905f73ef40a54e80"),
    (
        "beekeeper-studio",
        "v6.3.4",
        "Beekeeper-Studio-6.3.4.AppImage",
        364_281_357,
        "1d98d91da631a1ac40c097351c941c70491487955530fd36a3d562b1ebe865bc",
    ),
    (
        "beekeeper-studio",
        "v6.3.5",
        "Beekeeper-Studio-6.3.5.AppImage",
        364_281_356,
        "89ddb6e274e04432a33341e7db0e5e81cecef4a387cffd9f32c4a44e6c3c4985",
    ),
    ("anythingllm", "v1.19.0", "AnythingLLMDesktop.AppImage", 905_441_828, "8b407abafa281e5f2b58af04399011784894a5a0414fb58eb32062dad6cc8ef2"),
    ("anythingllm", "v1.20.0", "AnythingLLMDesktop.AppImage", 951_055_817, "bf101b602c590eae0a96e96c3fac609763565f4ad39f860434ed50ce2480daad"),
    // LOT-RECEIPTS-END
];

/// The receipts of `repo`'s release `tag`, as the assets they describe.
pub fn receipts<'a>(repo: &'a str, tag: &'a str) -> impl Iterator<Item = Asset> + 'a {
    RECEIPTS.iter().filter_map(move |&(id, receipt_tag, name, size, sha256)| {
        let recipe = recipe_of(id, repo)?;
        (receipt_tag == tag).then(|| Asset {
            name: name.into(),
            size,
            url: format!("{}{tag}/{name}", download_prefix(recipe.repo)),
            sha256: Some(sha256.into()),
        })
    })
}

/// The (repository, tag) of every receipt whose app has a recipe.
pub fn receipt_tags() -> impl Iterator<Item = (&'static str, &'static str)> {
    RECEIPTS.iter().filter_map(|&(id, tag, ..)| RECIPES.iter().find(|recipe| recipe.id == id).map(|recipe| (recipe.repo, tag)))
}

/// Every receipt of the app `id`, oldest listed first, as the assets they describe.
pub fn receipts_of(id: &str) -> impl Iterator<Item = ReceiptOf> + '_ {
    RECEIPTS.iter().filter(move |receipt| receipt.0 == id).map(|&(_, tag, name, size, sha256)| ReceiptOf {
        tag: tag.into(),
        name: name.into(),
        size,
        sha256: sha256.into(),
    })
}

/// One receipt, read by tests of the callers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptOf {
    pub tag: String,
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

/// Gives each asset of `repo`'s release `tag` that has a receipt the receipt's SHA-256, whatever GitHub said.
pub fn add_digests(repo: &str, tag: &str, assets: &mut [Asset]) {
    for asset in assets {
        if let Some(receipt) = receipts(repo, tag).find(|receipt| receipt.name == asset.name) {
            asset.sha256 = receipt.sha256;
        }
    }
}

/// Whether `asset` is the reviewed package of `recipe` in `release`: a stable release of the recipe's own
/// repository whose tag says its version, and a file whose name, URL, size and SHA-256 are the receipt's.
pub fn asset_matches(recipe: &LotRecipe, release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty())
        && release_tag_version(recipe.repo, &release.tag) == release.version
        && asset.name.ends_with(recipe.suffix())
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && receipts(recipe.repo, &release.tag).any(|receipt| &receipt == asset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_receipt_is_well_formed_and_belongs_to_a_recipe() {
        assert!(!RECEIPTS.is_empty());
        for &(id, tag, name, size, sha256) in RECEIPTS {
            let recipe = RECIPES.iter().find(|recipe| recipe.id == id).unwrap_or_else(|| panic!("{id} has no recipe"));
            assert!(name.ends_with(recipe.suffix()) && !name.contains('/'), "{name}");
            assert!(size > 0 && is_hex64(sha256) && sha256 == sha256.to_ascii_lowercase(), "{name}");
            assert!(release_tag_version(recipe.repo, tag).is_some(), "{tag}");
            assert_eq!(receipts(recipe.repo, tag).filter(|asset| asset.name == name).count(), 1, "{name} listed twice for {tag}");
        }
        for recipe in RECIPES {
            assert!(RECEIPTS.iter().filter(|receipt| receipt.0 == recipe.id).count() >= 2, "{} needs two receipts for its cycle", recipe.id);
        }
    }

    /// Each app offers, on Linux x86_64 only, the `.deb` whose name, size and SHA-256 are in its receipt,
    /// from a stable release of its own repository; nothing else, and no other system's answer moves.
    #[test]
    fn linux_x64_offers_only_the_package_with_a_receipt() {
        use crate::platform::{pick_asset, recipe_platform_verified};
        use crate::release::parse_github_release;
        use crate::{Arch, Os, Platform};

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for recipe in RECIPES {
            assert!(recipe_platform_verified(&[recipe.id], linux));
            let tags: Vec<&str> = RECEIPTS.iter().filter(|receipt| receipt.0 == recipe.id).map(|receipt| receipt.1).collect();
            let pick = |release: &Release, platform: Platform, kinds: &[PackageKind]| {
                pick_asset(release, &[recipe.id], platform, kinds).map(|(asset, kind)| (asset.clone(), kind))
            };
            for tag in &tags {
                let expected = receipts(recipe.repo, tag).next().unwrap();
                let api = |name: &str, size: u64, prerelease: bool| {
                    serde_json::json!({"tag_name": tag, "prerelease": prerelease, "assets": [{
                        "name": name, "size": size, "browser_download_url": format!("{}{tag}/{name}", download_prefix(recipe.repo)),
                    }]})
                    .to_string()
                };
                let release = parse_github_release(&api(&expected.name, expected.size, false), recipe.repo).unwrap();
                assert_eq!(pick(&release, linux, &[recipe.kind]), Some((expected.clone(), recipe.kind)), "{tag}");
                // Only when the system can install a Debian package.
                let wrong = if recipe.kind == PackageKind::Deb { PackageKind::AppImage } else { PackageKind::Deb };
                assert_eq!(pick(&release, linux, &[wrong, PackageKind::TarGz]), None, "{tag}");
                // The same file for another system, or another processor, is never offered by this recipe.
                for other in [
                    Platform { arch: Arch::Arm64, ..linux },
                    Platform { os: Os::Windows, arch: Arch::X64 },
                    Platform { os: Os::MacOs, arch: Arch::Arm64 },
                ] {
                    assert_eq!(pick(&release, other, &[recipe.kind]), None, "{tag} on {other:?}");
                }
                // A file of another size, another hash or another name is not the reviewed one.
                let other_size = parse_github_release(&api(&expected.name, expected.size + 1, false), recipe.repo).unwrap();
                assert_eq!(pick(&other_size, linux, &[recipe.kind]), None, "{tag}");
                let mut other_hash = release.clone();
                other_hash.assets[0].sha256 = Some("a".repeat(64));
                assert_eq!(pick(&other_hash, linux, &[recipe.kind]), None, "{tag}");
                let mut other_name = release.clone();
                other_name.assets[0].name = format!("x-{}", expected.name);
                assert_eq!(pick(&other_name, linux, &[recipe.kind]), None, "{tag}");
                let mut other_url = release.clone();
                other_url.assets[0].url = other_url.assets[0].url.replace(recipe.repo, "elsewhere/repository");
                assert_eq!(pick(&other_url, linux, &[recipe.kind]), None, "{tag}");
                // A pre-release is never offered, receipt or not.
                let mut prerelease = release.clone();
                prerelease.prerelease = true;
                assert_eq!(pick(&prerelease, linux, &[recipe.kind]), None, "{tag}");
            }
            // A release nobody has run through the cycle has no receipt, so it is not offered.
            let next = parse_github_release(
                &serde_json::json!({"tag_name": "v999.0.0", "assets": [{
                    "name": format!("next{}", recipe.suffix()), "size": 10, "browser_download_url": format!("{}v999.0.0/next{}", download_prefix(recipe.repo), recipe.suffix()),
                    "digest": format!("sha256:{}", "b".repeat(64)),
                }]})
                .to_string(),
                recipe.repo,
            )
            .unwrap();
            assert_eq!(pick(&next, linux, &[recipe.kind]), None);
        }
    }

    /// The check for an older release with a package asks for a lot app only on Linux x86_64: on Linux arm64 it keeps the answer
    /// it had before the lot (no).
    #[test]
    fn only_linux_x64_looks_for_an_older_release_of_a_lot_app() {
        use crate::platform::reviewed_recipe_on;
        use crate::{Arch, Os, Platform};

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for recipe in RECIPES {
            assert!(reviewed_recipe_on(&[recipe.id], linux), "{}", recipe.id);
            assert!(!reviewed_recipe_on(&[recipe.id], Platform { arch: Arch::Arm64, ..linux }), "{}", recipe.id);
        }
    }

    /// The Debian package name is what detection looks for, and the program is what opening starts.
    #[test]
    fn the_package_and_program_come_from_the_recipe() {
        for recipe in RECIPES {
            assert_eq!(recipe_of(recipe.id, recipe.repo), Some(recipe));
            assert_eq!(recipe_of(recipe.id, "elsewhere/repository"), None);
            assert_eq!(executable(recipe.id), if recipe.executable.is_empty() { recipe.id } else { recipe.executable });
        }
        assert_eq!(executable("photocraft"), "photocraft");
    }
}
