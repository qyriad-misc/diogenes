//! Two observables with one id: const evaluation fails (E0080), and the
//! compiler's message names the id.

#[path = "empty.rs"]
mod empty;

use diogenes_ui_model::{AppDefinition, ObservableDeclaration, ObservableId};

static DEFINITION: AppDefinition = AppDefinition {
    observables: &[
        ObservableDeclaration::new(ObservableId("read-only")),
        ObservableDeclaration::new(ObservableId("read-only")),
    ],
    ..empty::EMPTY
};
const _: () = DEFINITION.assert_well_formed();

fn main() {}
