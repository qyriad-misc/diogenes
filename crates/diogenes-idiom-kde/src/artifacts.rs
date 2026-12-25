//! KDE's static artifacts (0001 D6; 0004 D1.3, D5.5).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/kde/plan.rs` from the same plan in memory (0001 D6.1). The one a
//! realiser loads, the KXMLGUI file, carries its own digest (0018 item 5).

use diogenes_plan::PlanSealedArtifact;
use diogenes_plan::kde::KdePlan;
use diogenes_ui_model::AppDefinition;

/// `<component>ui.rc`: the menus and toolbars that KXmlGui merges into its own.
///
/// Holds only the entries the plan says are placed by our file
/// ([`KdeRcFile::Ours`](diogenes_plan::kde::KdeRcFile::Ours)): what `ui_standards.rc` places must not be placed twice
/// (0004 "Consequences").
///
/// `version` is the `version` attribute. It is neither in the definition nor in
/// the plan, but only in the checked-in file (0001 D6.4), so it has to be given,
/// and this is the one emitter with a third parameter (0018 item 3). `--check`
/// passes the checked-in file's version and compares the whole text. `--write`
/// does the same, and only if the two differ emits again with that version plus
/// one. The first version is 1.
///
/// The digest is in [`PlanDigest::XML_COMMENT`](diogenes_plan::PlanDigest::XML_COMMENT), put there by [`seal`](diogenes_plan::PlanDigest::seal),
/// so the realiser finds it with [`found_in_xml`](diogenes_plan::PlanDigest::found_in_xml).
///
/// # Panics
///
/// Always, until roadmap package M1.C writes it.
pub fn emit_kde_xmlgui_rc(plan: &KdePlan, definition: &AppDefinition, version: u32) -> PlanSealedArtifact {
    let _ = (plan, definition, version);
    unimplemented!("`emit_kde_xmlgui_rc` is not written yet: roadmap package M1.C (docs/roadmap.md)")
}

/// The introspection XML of the designed D-Bus interface, which a
/// `QDBusVirtualObject` returns (0004 D5.5).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_kde_introspection_xml(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_introspection_xml` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The `.desktop` file: what Plasma shows, and which files the app opens.
///
/// A file it opens is announced as coming from the file manager, so the command
/// line in it says so (0012 C7.2).
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_desktop_entry(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_desktop_entry` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The D-Bus activation `.service` file: how the bus starts the app.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_dbus_service(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_dbus_service` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The AppStream metainfo: what Discover shows, from the declared identity.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_metainfo(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_metainfo` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}
