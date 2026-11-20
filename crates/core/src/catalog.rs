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
    /// Older names its release assets may carry (PdfCraft shipped as PrintCraft until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (PdfCraft's MSI said PrintCraft until 0.2.1).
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
    /// Older bundle ids its Flatpak shipped under (SolidCraft was `ai.storyteller.solidcraft`).
    pub former_bundles: &'static [&'static str],
    /// Its website, when it isn't a page on getartcraft.com (a community app has its own).
    pub site: Option<&'static str>,
    /// The Apple Developer team whose Developer ID signature its macOS build must carry. `None`
    /// while those builds carry no signature the launcher can check: it then opens a copy that's
    /// there and links to the releases, but installs nothing.
    pub mac_team: Option<&'static str>,
}

impl CraftApp {
    /// `ai.storyteller.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        self.bundle.map_or_else(|| format!("ai.storyteller.{}", self.id), str::to_string)
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's website: its page on getartcraft.com, or a community app's own site.
    pub fn website(&self) -> String {
        self.site.map_or_else(|| format!("https://icasys.mx/?app={}", self.id), str::to_string)
    }

    /// Whether the launcher installs this app from a `kind` package.
    pub fn installs(&self, kind: crate::PackageKind) -> bool {
        kind != crate::PackageKind::Dmg || self.mac_team.is_some()
    }

    /// Whether this app runs on the given operating system.
    pub fn runs_on(&self, os: crate::Os) -> bool {
        match os {
            crate::Os::FreeBsd => self.id != "artcraft",
            _ => true,
        }
    }

    /// Bundle ids this app may be installed under, current first.
    pub fn bundle_ids(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.bundle_id()).chain(self.former_bundles.iter().map(|b| b.to_string()))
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
        std::iter::once(primary)
            .chain(std::iter::once(self.name).filter(move |&n| n != primary))
            .chain(self.former_names.iter().copied().filter(move |&n| n != primary && n != self.name))
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        crate::hosted_catalog::apps().iter().find(|a| a.id == id)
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
        former_ids: &[],
        former_names: &[],
        mac_bundle_name: None,
        kind: AppKind::Official,
        publisher: "ICASYS",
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

/// ICASYS's website (icasys-brand/apps.json `site`).
pub const WEBSITE_URL: &str = "https://icasys.mx";
/// The GitHub account of every ICASYS edition's repository (the forks; icasys-brand/apps.json `owner`). The release
/// feed, if one is configured (feed::FEED_URL), can only move an app within it.
pub const GITHUB_OWNER: &str = "arodrigosote";
/// ICASYS on GitHub: the source of every edition.
pub const GITHUB_URL: &str = "https://github.com/arodrigosote";
/// Social accounts shown as small icons: none for ICASYS (its website is the one link).
pub const SOCIAL: [(&str, &str); 0] = [];

/// ICASYS has no Discord: what were the community links lead to its website.
pub const DISCORD_URL: &str = "https://icasys.mx";
/// See [`DISCORD_URL`].
pub const DISCORD_APP_URL: &str = "https://icasys.mx";

/// ICASYS Lanzador itself (icasys-brand/apps.json), described like an app so it can say when a newer Lanzador is out:
/// asset names `icasys-lanzador-<ver>-…`, MSI publisher ICASYS. It never replaces itself (self_update::current is
/// `None`): the newer release is offered as a link. Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = CraftApp {
    former_ids: &["icasys-lanzador"],
    mac_bundle_name: Some("ICASYS Lanzador"),
    msi_publisher: Some("ICASYS"),
    site: Some("https://icasys.mx"),
    mac_team: None,
    ..app(
        "artcraft-launcher",
        "ICASYS Lanzador",
        "Installs and updates the ICASYS apps",
        [[0x01, 0x4b, 0xa0], [0x01, 0x4b, 0xa0], [0x78, 0xaa, 0xf0]],
        "arodrigosote/craft-launcher",
    )
};

/// The launcher's own repo, checked so it can say when a newer launcher is out.
pub const LAUNCHER_REPO: &str = "arodrigosote/craft-launcher";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "artcraft-launcher";

/// A Craft App's 128 px icon (PNG), as copied from its repo into `assets/app-icons`: the UI
/// draws it, and the Linux install puts it in the desktop menu.
pub fn app_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::icon(id) {
        return Some(icon);
    }
    Some(match id {
        "photocraft" => include_bytes!("../../../assets/app-icons/photocraft.png"),
        "lightcraft" => include_bytes!("../../../assets/app-icons/lightcraft.png"),
        "filmcraft" => include_bytes!("../../../assets/app-icons/filmcraft.png"),
        "wordcraft" => include_bytes!("../../../assets/app-icons/wordcraft.png"),
        "gridcraft" => include_bytes!("../../../assets/app-icons/gridcraft.png"),
        "pdfcraft" => include_bytes!("../../../assets/app-icons/pdfcraft.png"),
        "vectorcraft" => include_bytes!("../../../assets/app-icons/vectorcraft.png"),
        "deckcraft" => include_bytes!("../../../assets/app-icons/deckcraft.png"),
        "cadcraft" => include_bytes!("../../../assets/app-icons/cadcraft.png"),
        "soundcraft" => include_bytes!("../../../assets/app-icons/soundcraft.png"),
        "effectcraft" => include_bytes!("../../../assets/app-icons/effectcraft.png"),
        "anicraft" => include_bytes!("../../../assets/app-icons/anicraft.png"),
        "figcraft" => include_bytes!("../../../assets/app-icons/figcraft.png"),
        "designcraft" => include_bytes!("../../../assets/app-icons/designcraft.png"),
        "materialcraft" => include_bytes!("../../../assets/app-icons/materialcraft.png"),
        "texturecraft" => include_bytes!("../../../assets/app-icons/texturecraft.png"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// icasys-brand/apps.json: (id, ICASYS name, fork, ICASYS asset stem) of every edition, in catalog order.
    const ICASYS: [(&str, &str, &str, &str); 16] = [
        ("photocraft", "ICASYS Foto", "arodrigosote/photocraft", "icasys-foto"),
        ("lightcraft", "ICASYS Revelado", "arodrigosote/lightcraft", "icasys-revelado"),
        ("filmcraft", "ICASYS Video", "arodrigosote/filmcraft", "icasys-video"),
        ("wordcraft", "ICASYS Documentos", "arodrigosote/wordcraft", "icasys-documentos"),
        ("gridcraft", "ICASYS Hojas", "arodrigosote/gridcraft", "icasys-hojas"),
        ("pdfcraft", "ICASYS PDF", "arodrigosote/pdfcraft", "icasys-pdf"),
        ("vectorcraft", "ICASYS Vectores", "arodrigosote/vectorcraft", "icasys-vectores"),
        ("deckcraft", "ICASYS Presentaciones", "arodrigosote/deckcraft", "icasys-presentaciones"),
        ("cadcraft", "ICASYS CAD", "arodrigosote/cadcraft", "icasys-cad"),
        ("soundcraft", "ICASYS Audio", "arodrigosote/soundcraft", "icasys-audio"),
        ("effectcraft", "ICASYS Efectos", "arodrigosote/effectcraft", "icasys-efectos"),
        ("anicraft", "ICASYS Animación", "arodrigosote/anicraft", "icasys-animacion"),
        ("figcraft", "ICASYS Interfaces", "arodrigosote/figcraft", "icasys-interfaces"),
        ("designcraft", "ICASYS Maquetación", "arodrigosote/designcraft", "icasys-maquetacion"),
        ("materialcraft", "ICASYS Materiales", "arodrigosote/materialcraft", "icasys-materiales"),
        ("texturecraft", "ICASYS Texturas", "arodrigosote/texturecraft", "icasys-texturas"),
    ];

    #[test]
    fn every_app_has_its_icon() {
        for app in &SUITE {
            let png = app_icon_png(app.id).unwrap_or_else(|| panic!("no icon for {}", app.id));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} icon isn't a PNG", app.id);
        }
        assert!(app_icon_png("notacraft").is_none());
        assert!(app_icon_png("artcraft").is_none());
    }

    /// The catalog is the ICASYS editions, from the ICASYS forks, under their ICASYS names and asset stems.
    #[test]
    fn the_catalog_is_the_icasys_editions() {
        assert_eq!(SUITE.len(), ICASYS.len());
        for (a, (id, name, repo, stem)) in SUITE.iter().zip(ICASYS) {
            assert_eq!((a.id, a.name, a.repo), (id, name, repo));
            assert_eq!(a.stems().collect::<Vec<_>>(), [id, stem]);
            assert_eq!(a.names().collect::<Vec<_>>(), [name], "an upstream install is never taken for the ICASYS edition");
            assert_eq!((a.kind, a.publisher, a.msi_publisher), (AppKind::Official, "ICASYS", Some("ICASYS")));
            assert_eq!(a.mac_bundle_names().collect::<Vec<_>>(), [name]);
            assert_eq!(a.bundle_id(), format!("ai.storyteller.{id}"));
            assert_eq!(a.website(), WEBSITE_URL);
            assert!(a.repo.starts_with(&format!("{GITHUB_OWNER}/")));
            // macOS: no Developer ID team yet, so an installed copy is opened and nothing is installed.
            assert_eq!(a.mac_team, None);
            assert!(!a.installs(crate::PackageKind::Dmg));
            assert!(a.installs(crate::PackageKind::Msi) && a.installs(crate::PackageKind::Deb));
            assert_eq!(CraftApp::by_id(id), Some(a));
        }
        for gone in ["artcraft", "craft-anything", "solidcraft", "mailcraft", LAUNCHER_ID] {
            assert!(CraftApp::by_id(gone).is_none(), "{gone}");
        }
    }

    #[test]
    fn the_launcher_is_icasys_lanzador() {
        assert_eq!((LAUNCHER.id, LAUNCHER.name, LAUNCHER.repo), (LAUNCHER_ID, "ICASYS Lanzador", LAUNCHER_REPO));
        assert_eq!(LAUNCHER_REPO, "arodrigosote/craft-launcher");
        assert_eq!(LAUNCHER.stems().collect::<Vec<_>>(), [LAUNCHER_ID, "icasys-lanzador"]);
        assert_eq!((LAUNCHER.publisher, LAUNCHER.msi_publisher, LAUNCHER.mac_team), ("ICASYS", Some("ICASYS"), None));
    }

    #[test]
    fn links_lead_to_icasys() {
        assert_eq!(GITHUB_URL, format!("https://github.com/{GITHUB_OWNER}"));
        assert!(SOCIAL.is_empty());
        for url in [WEBSITE_URL, GITHUB_URL, DISCORD_URL, DISCORD_APP_URL] {
            assert!(crate::release::safe_web_link(url), "{url}");
            assert!(!url.contains("artcraft") && !url.contains("storytold") && !url.contains("discord"), "{url}");
        }
    }
}
