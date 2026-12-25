//! macOS's static artifacts (0001 D6; 0006 D4–D6).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/macos/plan.rs` from the same plan in memory (0001 D6.1). Where the format
//! has a place for it, it carries `PlanDigest::of(plan)` (0001 D6.3).

use diogenes_plan::macos::MacosPlan;
use diogenes_ui_model::AppDefinition;

/// The `.sdef`: the scripting dictionary, the Standard Suite included
/// (0006 D5).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_macos_scripting_definition(plan: &MacosPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_macos_scripting_definition` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The part of `Info.plist` that follows from the plan: document types, the
/// sdef's name, services (0006 D4).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_macos_info_plist_fragment(plan: &MacosPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_macos_info_plist_fragment` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The names of the Objective-C classes that must be registered first in `main`,
/// each with who looks it up (0006 D4).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_macos_runtime_class_list(plan: &MacosPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_macos_runtime_class_list` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The Swift declarations of the App Intents (0006 D6.1).
///
/// The one artifact that is not checked in: the macOS build calls this with the
/// checked-in `MACOS_PLAN` and writes the result into its build directory. What
/// is reviewed is the plan's [`app_intents`] (0001 D6.1).
///
/// [`app_intents`]: diogenes_plan::macos::MacosAutomationPlan::app_intents
///
/// # Panics
///
/// Always, until roadmap package M8.Mac-f writes it.
pub fn emit_macos_app_intents_swift(plan: &MacosPlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_macos_app_intents_swift` is not written yet: roadmap package M8.Mac-f (docs/roadmap.md)")
}
