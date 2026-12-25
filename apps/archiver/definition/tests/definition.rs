//! What roadmap package M1.A promises about the definition.

use archiver_definition::ids::ENTRY_CAN_BE_OPENED;
use archiver_definition::{ARCHIVER, ArchiverAction, ArchiverOperation};
use diogenes_ui_model::{ActionAvailability, ObservableScope, ObservableSource, OperationScripting, PlaceholderCondition, PlatformSet, SceneDeclaration};

/// The compile-time assertion stops at the first problem; this lists them all.
#[test]
fn it_is_well_formed() {
    let problems: Vec<String> = ARCHIVER.problems().map(|problem| problem.to_string()).collect();
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn every_id_of_the_closed_enums_is_declared_once_and_in_order() {
    assert!(ARCHIVER.actions.iter().map(|action| action.id).eq(ArchiverAction::ALL.iter().map(|action| action.id())));
    assert!(ARCHIVER.operations.iter().map(|operation| operation.id).eq(ArchiverOperation::ALL.iter().map(|operation| operation.id())));
}

/// "The definition for M1" in `docs/roadmap.md`: one of each, and three columns.
#[test]
fn it_holds_what_m1_needs() {
    assert_eq!((ARCHIVER.documents.len(), ARCHIVER.collections.len(), ARCHIVER.scenes.len()), (1, 1, 1));
    assert_eq!(ARCHIVER.collections[0].columns.len(), 3);
    let SceneDeclaration::Browser(browser) = &ARCHIVER.scenes[0] else { panic!("the scene is not a browser") };
    assert_eq!(browser.placeholders.len(), 1);
    assert_eq!(browser.placeholders[0].shown_when, PlaceholderCondition::NoDocument);
}

/// Nothing can open an entry before M5, and a script is not told otherwise.
#[test]
fn opening_an_entry_is_declared_and_not_promised() {
    assert_eq!(ArchiverAction::OpenEntry.declaration().enabled, ActionAvailability::When(ENTRY_CAN_BE_OPENED));
    assert!(matches!(ArchiverOperation::OpenEntry.declaration().scripting, OperationScripting::NotScripted { .. }));
}

/// The platforms are peers, and this app is the same thing on each. What an archive that was
/// refused is offered waits for two of the plans (`content.rs`).
#[test]
fn everything_is_offered_everywhere() {
    let refusals = [ArchiverAction::OpenAnyway.id()];
    assert!(ARCHIVER.actions.iter().all(|action| action.offered_on == PlatformSet::ALL || refusals.contains(&action.id)));
    assert!(ARCHIVER.operations.iter().all(|operation| operation.offered_on == PlatformSet::ALL));
    // And what is declared is about an archive: whether one is open is not declared (0025 item 1).
    let of_a_document = ObservableSource::DerivedByApp { scope: ObservableScope::OfADocument };
    assert!(ARCHIVER.observables.iter().all(|observable| observable.source == of_a_document));
}

#[test]
fn its_version_is_the_workspaces() {
    assert_eq!(ARCHIVER.identity.version, env!("CARGO_PKG_VERSION"));
}
