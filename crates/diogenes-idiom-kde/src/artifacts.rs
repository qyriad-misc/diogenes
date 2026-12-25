//! KDE's static artifacts (0001 D6; 0004 D1.3, D5.5).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/kde/plan.rs` from the same plan in memory (0001 D6.1). Where the format
//! has a place for it, it carries `PlanDigest::of(plan)` (0001 D6.3).

use diogenes_plan::kde::KdePlan;
use diogenes_ui_model::AppDefinition;

/// `<component>ui.rc`: the menus and toolbars that KXmlGui merges into its own.
///
/// Holds only the entries the plan says are placed by our file
/// ([`KdeRcFile::Ours`](diogenes_plan::kde::KdeRcFile::Ours)): what `ui_standards.rc` places must not be placed twice
/// (0004 "Consequences").
///
/// `version` is the `version` attribute. It is neither in the definition nor in
/// the plan, so it has to be given: `xtask plan --write` passes the version of the
/// file it replaces plus one if the body differs, and starts at 1 (0001 D6.4).
/// **That makes this the one emitter with a third parameter**, where 0001 D6.1
/// gives all of them two.
///
/// # Panics
///
/// Always, until roadmap package M1.C writes it.
pub fn emit_kde_xmlgui_rc(plan: &KdePlan, definition: &AppDefinition, version: u32) -> String {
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
