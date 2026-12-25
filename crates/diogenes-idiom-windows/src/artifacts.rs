//! Windows' static artifacts (0001 D6; 0005 D9).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/windows/plan.rs` from the same plan in memory (0001 D6.1). Where the format
//! has a place for it, it carries `PlanDigest::of(plan)` (0001 D6.3).

use diogenes_plan::windows::WindowsPlan;
use diogenes_ui_model::AppDefinition;

/// The `<Extensions>` of the identity package's manifest: context menu verbs, the
/// COM server, App Actions (0005 D8.2).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_windows_identity_manifest_extensions(plan: &WindowsPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_windows_identity_manifest_extensions` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The App Actions definition file (0005 D8.2).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_windows_app_actions_definition(plan: &WindowsPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_windows_app_actions_definition` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The static registry verbs Explorer has when the app has no package identity
/// (0005 D8.2). One that must gather or confirm invokes an action and not an
/// operation (0012 C7.5).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_windows_registry_verbs(plan: &WindowsPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_windows_registry_verbs` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The table of names and DISPIDs that the automation server answers from
/// (0005 D9).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_windows_dispid_table(plan: &WindowsPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_windows_dispid_table` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}
