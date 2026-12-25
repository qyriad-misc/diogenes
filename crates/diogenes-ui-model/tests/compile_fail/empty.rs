//! A definition with nothing in it, for the fixtures beside this file to put
//! one mistake into. Not a fixture itself.

use diogenes_ui_model::{AppDefinition, AppIdentityDeclaration, AutomationDeclaration, SettingsDeclaration};

pub const EMPTY: AppDefinition = AppDefinition {
    component: "empty",
    identity: AppIdentityDeclaration::new("org.example.Empty"),
    phrases: &[],
    messages: &[],
    observables: &[],
    documents: &[],
    collections: &[],
    fact_sheets: &[],
    operations: &[],
    groups: &[],
    actions: &[],
    app_actions: &[],
    scenes: &[],
    questions: &[],
    settings: SettingsDeclaration { pages: &[], without_page: &[] },
    automation: AutomationDeclaration { classes: &[] },
};
