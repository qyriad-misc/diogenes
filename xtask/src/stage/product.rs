//! What Diogenes consists of once it is installed: the one table that `stage` installs
//! from, and later `package`, the Flatpak build and the Nix package (0009 D7.3).

use std::path::PathBuf;

use archiver_definition::ARCHIVER;
use diogenes_buildkit::closure::{ForbiddenLibrary, LinkedLibraryRule};
use diogenes_ui_model::Platform;

use crate::closure::LINUX_GUI_LIBRARIES;

/// The whole product, on every platform that has rows.
#[derive(Debug)]
pub struct Product {
    pub binaries: &'static [ProductBinary],
    pub data_files: &'static [ProductDataFile],
}

/// One executable, built by one Cargo invocation of its own (0009 D7.2).
#[derive(Debug, Clone, Copy)]
pub struct ProductBinary {
    pub platforms: &'static [Platform],
    /// Also the name of its Cargo bin target (0009 D4.2).
    pub cargo_package: &'static str,
    pub cargo_features: &'static [&'static str],
    pub installed_as: InstalledPath,
    pub may_load: LinkedLibraryRule,
    /// The roadmap package that writes it, while there is only a stub that exits with an
    /// error. Such a one is not staged: an app that finds a worker expects it to work.
    pub not_written_yet: Option<&'static str>,
}

/// One installed file that is not an executable.
#[derive(Debug, Clone, Copy)]
pub struct ProductDataFile {
    pub platforms: &'static [Platform],
    pub source: ProductDataSource,
    pub installed_in: InstallDirKind,
}

#[derive(Debug, Clone, Copy)]
pub enum ProductDataSource {
    /// A generated file under `plans/`, named from there.
    PlanArtifact(&'static str),
    /// What `glib-compile-schemas` makes of the schemas among the plan artifacts. GLib reads this file alone.
    CompiledGSettingsSchemas,
    /// A picture under `assets/icons/`, named from there. It is installed under the app's
    /// id, by which both toolkits ask the icon theme for it.
    AppIcon(&'static str, AppIconStyle),
    /// A file the product will have and nothing makes yet.
    NotMadeYet { what: &'static str, roadmap_package: &'static str },
}

/// Which of an app's two pictures (docs/research/app-icon-placeholder.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppIconStyle {
    FullColour,
    /// One colour, which the toolkit replaces with that of the text beside it.
    Symbolic,
}

impl AppIconStyle {
    /// The name a theme looks up, with the ending of the only kind of file there is.
    pub fn file_name(self) -> String {
        let app_id = ARCHIVER.identity.id;
        match self {
            Self::FullColour => format!("{app_id}.svg"),
            Self::Symbolic => format!("{app_id}-symbolic.svg"),
        }
    }
}

/// Where an executable goes, and what it is called there.
#[derive(Debug, Clone, Copy)]
pub enum InstalledPath {
    Bin(&'static str),
    Libexec(&'static str),
}

/// The directories an install tree has, by what is in them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallDirKind {
    Applications,
    DbusServices,
    GSettingsSchemas,
    /// The Icon Theme Specification's place for an app's own icon: `hicolor`, which every
    /// theme falls back to.
    ScalableAppIcons,
    /// Not in that specification; the `hicolor` theme's own index has it.
    SymbolicAppIcons,
    /// Where KXmlGui looks for the file that a window names by itself (0004 D1.3).
    KxmlguiRc,
    /// Where KDebugSettings looks for the logs that there are.
    LoggingCategories,
    Metainfo,
}

impl InstallDirKind {
    /// Under the prefix. KDE's are the defaults of ECM's `KDEInstallDirs6`; the two
    /// platforms agree on all that both have.
    pub fn directory(self) -> PathBuf {
        match self {
            Self::Applications => "share/applications".into(),
            Self::DbusServices => "share/dbus-1/services".into(),
            Self::GSettingsSchemas => "share/glib-2.0/schemas".into(),
            Self::ScalableAppIcons => "share/icons/hicolor/scalable/apps".into(),
            Self::SymbolicAppIcons => "share/icons/hicolor/symbolic/apps".into(),
            Self::KxmlguiRc => PathBuf::from("share/kxmlgui5").join(ARCHIVER.component),
            Self::LoggingCategories => "share/qlogging-categories6".into(),
            Self::Metainfo => "share/metainfo".into(),
        }
    }
}

impl InstalledPath {
    /// Under the prefix (0009 D7.6: ECM's `LIBDIR/libexec` on KDE, `libexec` on GNOME).
    pub fn under_prefix(self, platform: Platform) -> PathBuf {
        match self {
            Self::Bin(name) => PathBuf::from("bin").join(name),
            Self::Libexec(name) if platform == Platform::Kde => PathBuf::from("lib/libexec").join(name),
            Self::Libexec(name) => PathBuf::from("libexec").join(name),
        }
    }
}

/// Where the app looks for its worker, from the directory it is in itself (0009 D7.6). The
/// app is compiled with it: see `JobWorkerLocation` in `crates/diogenes-job-host/src/config.rs`.
pub fn from_app_to_worker(platform: Platform) -> PathBuf {
    let directory_of = |file: InstalledPath| file.under_prefix(platform).parent().expect("it is in a directory").to_owned();
    let up: PathBuf = directory_of(InstalledPath::Bin("diogenes")).components().map(|_| "..").collect();
    up.join(directory_of(InstalledPath::Libexec("diogenes-job")))
}

const GNOME: &[Platform] = &[Platform::Gnome];
const KDE: &[Platform] = &[Platform::Kde];
const LINUX: &[Platform] = &[Platform::Kde, Platform::Gnome];

const NO_OTHER_PLATFORM: &str = "KDE and GNOME are separate products with separate closures (0009 D1.3)";
const ONLY_OPENED: &str = "it is opened at run time where it exists, and may not be needed to start (0007 D7)";
const NO_QT_QUICK: &str = "there is no QML and no Qt Quick in the KDE closure (0004 D1.1)";

const OPENED_BACKENDS: &[ForbiddenLibrary] = &[
    ForbiddenLibrary { name: "libarchive.so", because: ONLY_OPENED, comes_through: "diogenes-backend-libarchive" },
    ForbiddenLibrary { name: "libgnome-autoar", because: ONLY_OPENED, comes_through: "diogenes-backend-gnome-autoar" },
];

pub static ARCHIVER_PRODUCT: Product = Product {
    binaries: &[
        ProductBinary {
            platforms: GNOME,
            cargo_package: "archiver-gnome",
            cargo_features: &[],
            installed_as: InstalledPath::Bin("diogenes"),
            may_load: LinkedLibraryRule {
                links: &["libgtk-4.so", "libadwaita-1.so"],
                never_loads: &[
                    ForbiddenLibrary { name: "libQt6", because: NO_OTHER_PLATFORM, comes_through: "diogenes-kde-qt6c-sys" },
                    ForbiddenLibrary { name: "libKF6", because: NO_OTHER_PLATFORM, comes_through: "diogenes-kde-qt6c-sys" },
                ],
                never_links: OPENED_BACKENDS,
            },
            not_written_yet: None,
        },
        ProductBinary {
            platforms: KDE,
            cargo_package: "archiver-kde",
            cargo_features: &[],
            installed_as: InstalledPath::Bin("diogenes"),
            may_load: LinkedLibraryRule {
                links: &["libQt6Widgets.so", "libKF6XmlGui.so"],
                never_loads: &[
                    ForbiddenLibrary { name: "libgtk-", because: NO_OTHER_PLATFORM, comes_through: "gtk4-sys" },
                    ForbiddenLibrary { name: "libadwaita-", because: NO_OTHER_PLATFORM, comes_through: "libadwaita-sys" },
                    ForbiddenLibrary { name: "libQt6Quick", because: NO_QT_QUICK, comes_through: "diogenes-kde-qt6c-sys" },
                    ForbiddenLibrary { name: "libQt6Qml", because: NO_QT_QUICK, comes_through: "diogenes-kde-qt6c-sys" },
                ],
                never_links: OPENED_BACKENDS,
            },
            not_written_yet: None,
        },
        ProductBinary {
            platforms: GNOME,
            cargo_package: "diogenes-job",
            cargo_features: &[],
            installed_as: InstalledPath::Libexec("diogenes-job"),
            may_load: LinkedLibraryRule { links: &[], never_loads: LINUX_GUI_LIBRARIES, never_links: OPENED_BACKENDS },
            not_written_yet: None,
        },
        ProductBinary {
            platforms: KDE,
            cargo_package: "diogenes-job",
            cargo_features: &["kde-kio-archive"],
            installed_as: InstalledPath::Libexec("diogenes-job"),
            // Roadmap package M6.F, which writes the backend that needs it, adds
            // `libQt6Core.so` to what it `links`.
            may_load: LinkedLibraryRule { links: &[], never_loads: LINUX_GUI_LIBRARIES, never_links: OPENED_BACKENDS },
            not_written_yet: None,
        },
    ],

    data_files: &[
        ProductDataFile { platforms: KDE, source: ProductDataSource::PlanArtifact("kde/diogenesui.rc"), installed_in: InstallDirKind::KxmlguiRc },
        ProductDataFile { platforms: KDE, source: ProductDataSource::PlanArtifact("kde/diogenes.categories"), installed_in: InstallDirKind::LoggingCategories },
        not_made_yet(LINUX, "the .desktop file", InstallDirKind::Applications, "M4.H"),
        not_made_yet(LINUX, "the D-Bus activation file", InstallDirKind::DbusServices, "M4.H"),
        not_made_yet(LINUX, "the AppStream metainfo", InstallDirKind::Metainfo, "M4.H"),
        // The source as well: whoever installs another app's schema beside it compiles the directory anew.
        ProductDataFile { platforms: GNOME, source: ProductDataSource::PlanArtifact("gnome/me.qyriad.Diogenes.gschema.xml"), installed_in: InstallDirKind::GSettingsSchemas },
        ProductDataFile { platforms: GNOME, source: ProductDataSource::CompiledGSettingsSchemas, installed_in: InstallDirKind::GSettingsSchemas },
        // Placeholders all three (0019 D8).
        app_icon(GNOME, "gnome/app.svg", AppIconStyle::FullColour),
        app_icon(KDE, "kde/app.svg", AppIconStyle::FullColour),
        app_icon(LINUX, "gnome/app-symbolic.svg", AppIconStyle::Symbolic),
    ],
};

const fn app_icon(platforms: &'static [Platform], picture: &'static str, style: AppIconStyle) -> ProductDataFile {
    let installed_in = match style {
        AppIconStyle::FullColour => InstallDirKind::ScalableAppIcons,
        AppIconStyle::Symbolic => InstallDirKind::SymbolicAppIcons,
    };
    ProductDataFile { platforms, source: ProductDataSource::AppIcon(picture, style), installed_in }
}

const fn not_made_yet(platforms: &'static [Platform], what: &'static str, installed_in: InstallDirKind, roadmap_package: &'static str) -> ProductDataFile {
    ProductDataFile { platforms, source: ProductDataSource::NotMadeYet { what, roadmap_package }, installed_in }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_kxmlgui_is_where_a_window_named_by_the_plan_finds_it() {
        let rc = ARCHIVER_PRODUCT.data_files.iter().find(|file| file.installed_in == InstallDirKind::KxmlguiRc).expect("KDE has one");
        let ProductDataSource::PlanArtifact(source) = rc.source else { panic!("{rc:?}") };
        let installed = rc.installed_in.directory().join(std::path::Path::new(source).file_name().unwrap());
        // 0004 D1.3: `share/kxmlgui5/<component>/<component>ui.rc`.
        assert_eq!(installed, std::path::Path::new("share/kxmlgui5/diogenes/diogenesui.rc"));
    }

    #[test]
    fn the_settings_schema_is_the_one_that_is_checked_in() {
        let schema = ARCHIVER_PRODUCT.data_files.iter().find(|file| file.installed_in == InstallDirKind::GSettingsSchemas).expect("GNOME has one");
        let ProductDataSource::PlanArtifact(source) = schema.source else { panic!("{schema:?}") };
        assert_eq!(source, format!("gnome/{}", diogenes_idiom_gnome::gnome_gsettings_schema_file(&ARCHIVER)));
        assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans").join(source).is_file());
    }

    #[test]
    fn each_linux_platform_has_both_icons_where_a_theme_is_asked_for_the_app_s_id() {
        for platform in LINUX {
            let icons: Vec<_> = ARCHIVER_PRODUCT
                .data_files
                .iter()
                .filter(|file| file.platforms.contains(platform))
                .filter_map(|file| match file.source {
                    ProductDataSource::AppIcon(picture, style) => {
                        let checked_in = crate::stage::repository_root().join("assets/icons").join(picture);
                        assert!(checked_in.is_file(), "{} is not there", checked_in.display());
                        Some(file.installed_in.directory().join(style.file_name()))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                icons,
                [
                    PathBuf::from("share/icons/hicolor/scalable/apps/me.qyriad.Diogenes.svg"),
                    PathBuf::from("share/icons/hicolor/symbolic/apps/me.qyriad.Diogenes-symbolic.svg"),
                ],
                "{platform:?}"
            );
        }
    }

    #[test]
    fn the_app_looks_for_its_worker_where_it_is_installed() {
        for (platform, way) in [(Platform::Gnome, "../libexec"), (Platform::Kde, "../lib/libexec")] {
            assert_eq!(from_app_to_worker(platform), std::path::Path::new(way), "{platform:?}");
            let installed: Vec<_> = ARCHIVER_PRODUCT
                .binaries
                .iter()
                .filter(|binary| binary.platforms.contains(&platform) && binary.cargo_package == "diogenes-job" && binary.not_written_yet.is_none())
                .map(|binary| std::path::Path::new("bin").join("..").join(binary.installed_as.under_prefix(platform)))
                .collect();
            assert_eq!(installed, [std::path::Path::new("bin").join(way).join("diogenes-job")], "{platform:?}");
        }
    }

    #[test]
    fn each_linux_platform_has_one_program_a_user_runs() {
        for platform in LINUX {
            let programs: Vec<_> = ARCHIVER_PRODUCT
                .binaries
                .iter()
                .filter(|binary| binary.platforms.contains(platform) && binary.installed_as.under_prefix(*platform) == *"bin/diogenes")
                .collect();
            assert_eq!(programs.len(), 1, "{platform:?}: {programs:?}");
        }
    }
}
