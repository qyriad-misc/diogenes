//! The table of build steps: what each needs of the host, and what becomes of a build
//! where the host cannot (0009 D6).

use diogenes_ui_model::Platform;
use serde::{Deserialize, Serialize};

use crate::{BuildDeliverableKind, BuildHostOs, BuildTargetDescription};

/// Closed; the executor in `xtask` matches it exhaustively, so a step cannot exist without
/// a row or a row without an executor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildStepId {
    CheckPlans,
    FetchInputs,
    CompileProductBinary,
    CheckLinkedClosure,
    StageTree,
    CompileIntentsSwift,
    ProcessIntentsMetadata,
    CompileAssetCatalog,
    AssembleAppBundle,
    Codesign,
    Notarise,
    AssembleDiskImage,
    StageWindowsAppRuntime,
    PackIdentityPackage,
    SignIdentityPackage,
    CompileGSettingsSchemas,
    CompileTranslations,
    AssembleFlatpak,
    VerifyByRunning,
}

/// One row of [`BUILD_STEPS`].
#[derive(Debug, Clone, Copy)]
pub enum BuildStepRow {
    Declared(BuildStepDeclaration),
    NotYetResolved(BuildStepNotYetResolved),
}

/// What a step needs, once somebody has worked it out.
#[derive(Debug, Clone, Copy)]
pub struct BuildStepDeclaration {
    pub id: BuildStepId,
    pub applies_to: BuildStepScope,
    pub host: BuildHostRequirement,
    /// True for `FetchInputs` only (0009 D6.3).
    pub needs_network: bool,
    pub when_host_cannot: BuildStepAbsence,
}

/// A step that is ruled, belongs to these targets, and has no answer yet.
#[derive(Debug, Clone, Copy)]
pub struct BuildStepNotYetResolved {
    pub id: BuildStepId,
    pub applies_to: BuildStepScope,
    /// The package of `docs/roadmap.md` that gives the answer.
    pub roadmap_package: &'static str,
}

impl BuildStepRow {
    pub fn id(&self) -> BuildStepId {
        match self {
            Self::Declared(row) => row.id,
            Self::NotYetResolved(row) => row.id,
        }
    }

    pub fn applies_to(&self) -> BuildStepScope {
        match self {
            Self::Declared(row) => row.applies_to,
            Self::NotYetResolved(row) => row.applies_to,
        }
    }
}

/// Which targets a step belongs to: platforms × deliverable kinds.
#[derive(Debug, Clone, Copy)]
pub struct BuildStepScope {
    pub platforms: &'static [Platform],
    /// `None`: whatever is delivered, and also for the staged tree alone.
    pub deliverables: Option<&'static [BuildDeliverableKind]>,
}

impl BuildStepScope {
    pub fn contains(&self, target: &BuildTargetDescription) -> bool {
        self.platforms.contains(&target.platform)
            && self.deliverables.is_none_or(|kinds| kinds.iter().any(|kind| target.deliverables.contains(kind)))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum BuildHostRequirement {
    AnyHost,
    Only { hosts: BuildHostSet, because: &'static str, cites: &'static str },
}

#[derive(Debug, Clone, Copy)]
pub struct BuildHostSet(pub &'static [BuildHostOs]);

#[derive(Debug, Clone, Copy)]
pub enum BuildStepAbsence {
    Fatal { remedy: &'static str },
    Degrades { loses: BuildCapability },
    /// The whole build must run inside a Linux environment (0009 D10).
    Delegates,
}

/// What a build may lack and still be a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BuildCapability {
    Shortcuts,
    LiquidGlassIconBuiltHere,
    ReleaseSignature,
    Notarised,
    SignedIdentityPackage,
    VerifiedByRunning,
}

const LINUX_PLATFORMS: &[Platform] = &[Platform::Kde, Platform::Gnome];
const BOTH_LINUX_PLATFORMS: BuildStepScope = BuildStepScope { platforms: LINUX_PLATFORMS, deliverables: None };
const MACOS: BuildStepScope = BuildStepScope { platforms: &[Platform::Macos], deliverables: None };
const WINDOWS: BuildStepScope = BuildStepScope { platforms: &[Platform::Windows], deliverables: None };

/// GTK, Qt and the Nix store exist on Linux; so a Linux target is built there or in a
/// Linux environment that another host carries.
const INSIDE_LINUX: BuildHostRequirement = BuildHostRequirement::Only {
    hosts: BuildHostSet(&[BuildHostOs::Linux]),
    because: "what it is compiled against, and what runs it, exists only inside a Linux environment",
    cites: "0009 D10",
};

const fn inside_linux(id: BuildStepId) -> BuildStepRow {
    BuildStepRow::Declared(BuildStepDeclaration {
        id,
        applies_to: BOTH_LINUX_PLATFORMS,
        host: INSIDE_LINUX,
        needs_network: false,
        when_host_cannot: BuildStepAbsence::Delegates,
    })
}

const fn not_yet(id: BuildStepId, applies_to: BuildStepScope, roadmap_package: &'static str) -> BuildStepRow {
    BuildStepRow::NotYetResolved(BuildStepNotYetResolved { id, applies_to, roadmap_package })
}

/// Every step, in the order in which a build takes them.
///
/// The declared rows are what the two Linux targets of the dev shell go through. A
/// platform with no declared row is one for which [`resolve_build`](crate::resolve_build)
/// gives no answer yet.
pub static BUILD_STEPS: &[BuildStepRow] = &[
    BuildStepRow::Declared(BuildStepDeclaration {
        id: BuildStepId::CheckPlans,
        applies_to: BuildStepScope { platforms: Platform::ALL, deliverables: None },
        host: BuildHostRequirement::AnyHost,
        needs_network: false,
        when_host_cannot: BuildStepAbsence::Fatal { remedy: "nothing: any host can" },
    }),
    // Of what is delivered here, only the Nix package fetches nothing: Nix has the closure already.
    not_yet(
        BuildStepId::FetchInputs,
        BuildStepScope {
            platforms: Platform::ALL,
            deliverables: Some(&[
                BuildDeliverableKind::InstallTree,
                BuildDeliverableKind::Flatpak,
                BuildDeliverableKind::AppBundle,
                BuildDeliverableKind::DiskImage,
                BuildDeliverableKind::AppDirectory,
                BuildDeliverableKind::IdentityPackage,
            ]),
        },
        "M9.B",
    ),
    not_yet(BuildStepId::CompileIntentsSwift, MACOS, "M9.H"),
    inside_linux(BuildStepId::CompileProductBinary),
    inside_linux(BuildStepId::CheckLinkedClosure),
    not_yet(BuildStepId::ProcessIntentsMetadata, MACOS, "M9.H"),
    not_yet(BuildStepId::CompileAssetCatalog, MACOS, "M9.H"),
    // GLib reads a compiled schema and no other. Its compiler is GLib's own, and is where GLib's headers are.
    BuildStepRow::Declared(BuildStepDeclaration {
        id: BuildStepId::CompileGSettingsSchemas,
        applies_to: BuildStepScope { platforms: &[Platform::Gnome], deliverables: None },
        host: INSIDE_LINUX,
        needs_network: false,
        when_host_cannot: BuildStepAbsence::Delegates,
    }),
    not_yet(BuildStepId::CompileTranslations, BOTH_LINUX_PLATFORMS, "M9.A"),
    inside_linux(BuildStepId::StageTree),
    not_yet(BuildStepId::StageWindowsAppRuntime, WINDOWS, "M9.G"),
    not_yet(BuildStepId::AssembleAppBundle, MACOS, "M9.H"),
    not_yet(BuildStepId::Codesign, MACOS, "M9.H"),
    not_yet(BuildStepId::Notarise, MACOS, "M9.H"),
    not_yet(BuildStepId::AssembleDiskImage, MACOS, "M9.H"),
    not_yet(BuildStepId::PackIdentityPackage, WINDOWS, "M9.G"),
    not_yet(BuildStepId::SignIdentityPackage, WINDOWS, "M9.G"),
    not_yet(BuildStepId::AssembleFlatpak, BuildStepScope { platforms: LINUX_PLATFORMS, deliverables: Some(&[BuildDeliverableKind::Flatpak]) }, "M9.E"),
    inside_linux(BuildStepId::VerifyByRunning),
];
