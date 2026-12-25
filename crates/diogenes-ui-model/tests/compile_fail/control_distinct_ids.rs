//! `duplicate_id.rs` without its mistake. That this compiles is what shows that
//! the mistake is why the other does not.

#[path = "empty.rs"]
mod empty;

use diogenes_ui_model::{AppDefinition, ObservableDeclaration, ObservableId, ObservableScope};

static DEFINITION: AppDefinition = AppDefinition {
    observables: &[
        ObservableDeclaration::new(ObservableId("read-only"), ObservableScope::OfADocument),
        ObservableDeclaration::new(ObservableId("anything-selected"), ObservableScope::OfADocument),
    ],
    ..empty::EMPTY
};
const _: () = DEFINITION.assert_well_formed();

fn main() {}
