//! The four platforms, resolved: the one place in this command that names them
//! one by one. Everything after this treats them alike.

use std::fmt;

use archiver_definition::ARCHIVER;
use archiver_idiom::{GNOME_OVERRIDES, KDE_OVERRIDES, MACOS_OVERRIDES, WINDOWS_OVERRIDES};
use diogenes_idiom_gnome::{GnomeIdiomRules, GnomeOverrideChange, emit_gnome_gsettings_schema, gnome_conformance, gnome_gsettings_schema_file, resolve_gnome};
use diogenes_idiom_kde::{KdeIdiomRules, KdeOverrideChange, emit_kde_logging_categories, emit_kde_xmlgui_rc, kde_conformance, resolve_kde};
use diogenes_idiom_macos::{MacosIdiomRules, MacosOverrideChange, macos_conformance, resolve_macos};
use diogenes_idiom_windows::{WindowsIdiomRules, WindowsOverrideChange, resolve_windows, windows_conformance};
use diogenes_plan::gnome::GnomePlan;
use diogenes_plan::kde::KdePlan;
use diogenes_plan::{IdiomDiagnostic, PlanSealedArtifact};
use diogenes_ui_model::{DeclaredRef, Platform};

use super::source;
use super::tree::PlanValue;

/// What the definition comes to on one platform, and everything this command
/// says or writes about it is made from.
#[derive(Debug)]
pub struct ResolvedPlatform {
    pub platform: Platform,
    /// As in prose: "KDE Plasma".
    pub name: &'static str,
    /// As typed, and as its directory under `plans/`: "kde".
    pub key: &'static str,
    /// The `static` in its `plan.rs`, and that one's type.
    pub static_name: &'static str,
    pub type_name: &'static str,

    /// The plan as the expression that makes it, and as a tree.
    pub written: syn::Expr,
    pub tree: PlanValue,

    pub diagnostics: Vec<IdiomDiagnostic>,
    pub conformance: Vec<ConformanceFailure>,
    pub rules: Vec<PlatformRule>,
    pub overrides: Vec<PlatformOverride>,
    pub artifacts: Vec<PlannedArtifact>,
}

/// A property that every plan has to have and this one has not (0001 D3.6).
#[derive(Debug)]
pub struct ConformanceFailure {
    /// "C2", or the platform's own.
    pub property: &'static str,
    pub problem: String,
}

/// A row of the platform's tables.
#[derive(Debug)]
pub struct PlatformRule {
    pub id: &'static str,
    /// What the platform does, in one sentence.
    pub states: &'static str,
    pub cites: &'static str,
    pub is_sourced: bool,
}

/// An override the app has written for the platform.
#[derive(Debug)]
pub struct PlatformOverride {
    pub subject: DeclaredRef,
    pub supersedes: &'static str,
    pub reason: &'static str,
    /// Whether it replaces a piece of the plan with a hand-written one (0001 D5,
    /// layer 3) or changes one thing about it (layer 2).
    pub is_authored: bool,
}

/// A static artifact that has an emitter. The others' emitters say which roadmap
/// package they wait for, and a package that writes one adds a row where its
/// platform is resolved below.
pub enum PlannedArtifact {
    /// KXMLGUI's file: the one whose text depends on the checked-in one, because
    /// its version lives there alone (0001 D6.4; 0018 item 3).
    KdeXmlGuiRc { file: String, emit: Box<dyn Fn(u32) -> PlanSealedArtifact> },
    /// What KDebugSettings offers the app's log by. No digest: nothing of ours reads it.
    KdeLoggingCategories { file: String, text: String },
    /// The settings schema of `GSettings`.
    GnomeGsettingsSchema { file: String, sealed: PlanSealedArtifact },
}

impl fmt::Debug for PlannedArtifact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KdeXmlGuiRc { file, .. } => f.debug_struct("KdeXmlGuiRc").field("file", file).finish_non_exhaustive(),
            Self::KdeLoggingCategories { file, .. } => f.debug_struct("KdeLoggingCategories").field("file", file).finish_non_exhaustive(),
            Self::GnomeGsettingsSchema { file, sealed } => f.debug_struct("GnomeGsettingsSchema").field("file", file).field("digest", &sealed.digest).finish_non_exhaustive(),
        }
    }
}

/// Resolves the definition for one platform, with its standard rules and the app's
/// overrides, and asks everything there is to ask about the result.
macro_rules! resolved {
    (
        $platform:ident, $name:literal, $key:literal, $static_name:literal, $type_name:literal,
        $resolve:ident, $rules:ident, $overrides:ident, $authored:ident, $conformance:ident, $artifacts:expr
    ) => {{
        let resolution = $resolve(&ARCHIVER, &$rules::STANDARD, $overrides);
        let written = source::written(&resolution.plan);
        let conformance = $conformance(&resolution.plan, &ARCHIVER);
        ResolvedPlatform {
            platform: Platform::$platform,
            name: $name,
            key: $key,
            static_name: $static_name,
            type_name: $type_name,
            tree: PlanValue::read(&written),
            written,
            diagnostics: resolution.diagnostics,
            conformance: conformance.into_iter().map(|failure| ConformanceFailure { property: failure.property, problem: failure.problem }).collect(),
            rules: $rules::STANDARD
                .every_rule()
                .iter()
                .map(|rule| PlatformRule { id: rule.id.0, states: rule.states, cites: rule.cites, is_sourced: rule.is_sourced() })
                .collect(),
            overrides: $overrides
                .iter()
                .map(|change| PlatformOverride {
                    subject: change.subject,
                    supersedes: change.supersedes.0,
                    reason: change.reason,
                    is_authored: matches!(change.change, $authored::Authored(_)),
                })
                .collect(),
            artifacts: $artifacts(resolution.plan),
        }
    }};
}

impl ResolvedPlatform {
    /// All four, on any host (0001 D3.3).
    pub fn all() -> Vec<Self> {
        Platform::ALL.iter().map(|platform| Self::of(*platform)).collect()
    }

    pub fn of(platform: Platform) -> Self {
        match platform {
            Platform::Gnome => resolved!(
                Gnome, "GNOME", "gnome", "GNOME_PLAN", "GnomePlan",
                resolve_gnome, GnomeIdiomRules, GNOME_OVERRIDES, GnomeOverrideChange, gnome_conformance, gnome_artifacts
            ),
            Platform::Kde => resolved!(
                Kde, "KDE Plasma", "kde", "KDE_PLAN", "KdePlan",
                resolve_kde, KdeIdiomRules, KDE_OVERRIDES, KdeOverrideChange, kde_conformance, kde_artifacts
            ),
            Platform::Macos => resolved!(
                Macos, "macOS", "macos", "MACOS_PLAN", "MacosPlan",
                resolve_macos, MacosIdiomRules, MACOS_OVERRIDES, MacosOverrideChange, macos_conformance, |_| Vec::new()
            ),
            Platform::Windows => resolved!(
                Windows, "Windows", "windows", "WINDOWS_PLAN", "WindowsPlan",
                resolve_windows, WindowsIdiomRules, WINDOWS_OVERRIDES, WindowsOverrideChange, windows_conformance, |_| Vec::new()
            ),
        }
    }

    /// What the rule of that id says the platform does.
    pub fn statement_of(&self, rule: &str) -> Option<&'static str> {
        self.rules.iter().find(|row| row.id == rule).map(|row| row.states)
    }

    /// By the name it has on the command line.
    pub fn named(key: &str) -> Option<Self> {
        Self::platform_named(key).map(Self::of)
    }

    fn platform_named(key: &str) -> Option<Platform> {
        match key {
            "gnome" => Some(Platform::Gnome),
            "kde" => Some(Platform::Kde),
            "macos" => Some(Platform::Macos),
            "windows" => Some(Platform::Windows),
            _ => None,
        }
    }
}

fn gnome_artifacts(plan: GnomePlan) -> Vec<PlannedArtifact> {
    vec![PlannedArtifact::GnomeGsettingsSchema { file: gnome_gsettings_schema_file(&ARCHIVER), sealed: emit_gnome_gsettings_schema(&plan, &ARCHIVER) }]
}

fn kde_artifacts(plan: KdePlan) -> Vec<PlannedArtifact> {
    vec![
        PlannedArtifact::KdeLoggingCategories { file: format!("{}.categories", ARCHIVER.component), text: emit_kde_logging_categories(&plan, &ARCHIVER) },
        PlannedArtifact::KdeXmlGuiRc { file: format!("{}ui.rc", ARCHIVER.component), emit: Box::new(move |version| emit_kde_xmlgui_rc(&plan, &ARCHIVER, version)) },
    ]
}
