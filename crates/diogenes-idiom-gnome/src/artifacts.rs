//! GNOME's static artifacts: the list of 0010 D8, and nothing else. A file is
//! emitted only if something other than our own process reads it (0010 D1.2).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/gnome/plan.rs` from the same plan in memory (0001 D6.1). The one a
//! realiser loads, the settings schema, carries its own digest (0018 item 5).

use diogenes_plan::PlanSealedArtifact;
use diogenes_plan::gnome::GnomePlan;
use diogenes_ui_model::AppDefinition;

/// The `.desktop` file: what the shell shows, and which files the app opens.
///
/// A file it opens is announced as coming from the file manager, so the command
/// line in it says so (0012 C7.2).
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_gnome_desktop_entry(plan: &GnomePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_gnome_desktop_entry` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The D-Bus activation `.service` file: how the bus starts the app.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_gnome_dbus_service(plan: &GnomePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_gnome_dbus_service` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The AppStream metainfo: what a software centre shows, from the declared
/// identity.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_gnome_metainfo(plan: &GnomePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_gnome_metainfo` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The `.gschema.xml`.
///
/// Its digest is the default of its key `plan-digest`, and not a comment: a comment
/// does not survive `glib-compile-schemas` (0010 D6.2).
/// [`PlanDigest::seal`](diogenes_plan::PlanDigest::seal) puts it there.
///
/// # Panics
///
/// Always, until roadmap package M3.D writes it.
pub fn emit_gnome_gsettings_schema(plan: &GnomePlan, definition: &AppDefinition) -> PlanSealedArtifact {
    let _ = (plan, definition);
    unimplemented!("`emit_gnome_gsettings_schema` is not written yet: roadmap package M3.D (docs/roadmap.md)")
}

/// The introspection XML of the designed D-Bus interface (0010 D3).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_gnome_introspection_xml(plan: &GnomePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_gnome_introspection_xml` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}
