//! What roadmap package M1.A promises about the definition.

use archiver_definition::ids::{ARCHIVE, ARCHIVE_CAN_BE_EXTRACTED, CHOICE_NUMBERS_BY_VALUE, CHOICE_SHOW, ENTRIES_ARE_SELECTED, ENTRY_CAN_BE_OPENED, MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE, PARAM_DESTINATION, PARAM_ENTRIES, PHRASE_EXTRACT, PHRASE_EXTRACT_ANYWAY, PHRASE_EXTRACTING, PHRASE_OPEN, PHRASE_OPEN_ENTRY_ANYWAY, PHRASE_OPENING, SHEET_ARCHIVE_FACTS, SHEET_DETAILS};
use archiver_definition::{ARCHIVER, ArchiverAction, ArchiverOperation};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{
    ActionAvailability, ActionEffect, DetailDescribes, ObservableScope, ObservableSource, OperationJobDoubts, OperationJobServes, OperationRuns, OperationScripting, OperationTarget, ParamBinding, ParamConstant, ParamDefault,
    PlaceholderCondition, Platform, PlatformSet, SceneDeclaration, SettingType,
};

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

/// Roadmap package M3.C: a list in folders, with everything that a browser can have around it.
#[test]
fn its_window_holds_what_an_archive_managers_does() {
    assert_eq!((ARCHIVER.documents.len(), ARCHIVER.collections.len()), (1, 1));
    assert!(ARCHIVER.collections[0].is_hierarchical());
    let [SceneDeclaration::Browser(browser), SceneDeclaration::FactSheet(properties)] = ARCHIVER.scenes else { panic!("{:#?}", ARCHIVER.scenes) };
    assert!(browser.location.is_some_and(|location| location.offered_on == PlatformSet::ALL));
    assert!(browser.filter.is_some() && browser.notices.len() == 1);
    // Beside the list it is the selection's facts while there is one, and otherwise the archive's.
    let detail = browser.detail.unwrap();
    assert_eq!([true, false].map(|selected| detail.describes_now(selected)), [DetailDescribes::TheSelection, DetailDescribes::TheDocument]);
    assert_eq!((detail.facts, properties.detail.facts), (SHEET_DETAILS, SHEET_ARCHIVE_FACTS));
    assert_eq!(browser.placeholders.len(), 1);
    assert_eq!(browser.placeholders[0].shown_when, PlaceholderCondition::NoDocument);
}

/// Asked for by their ids, so they are spelt out: which columns a person sees at first, unless a platform's rule knows better.
/// GNOME's hides the last, which it is offered as every other is (`gnome.column.kind-said-by-icon`; 0043 section 2).
#[test]
fn three_columns_and_the_type_are_there_at_first() {
    let shown = |platform| {
        let columns = ARCHIVER.collections[0].columns.iter().filter(move |column| column.offered_on.contains(platform));
        columns.filter(|column| column.standing != ColumnStanding::AvailableOnRequest).map(|column| column.id.0).collect::<Vec<_>>()
    };
    for platform in Platform::ALL {
        assert_eq!(shown(*platform), ["name", "size", "modified", "kind"], "{platform:?}");
    }
    // What a summary of the selection adds up is the first that can be added up.
    assert_eq!(ARCHIVER.collections[0].columns.iter().find(|column| column.summable).map(|column| column.id.0), Some("size"));
}

/// A fact in both sheets is one fact, with one meaning and one type, whatever it is called in each.
#[test]
fn a_fact_of_two_sheets_is_of_one_type() {
    let [archive, details] = ARCHIVER.fact_sheets else { panic!() };
    let shared: Vec<_> = archive.facts.iter().filter_map(|fact| Some((fact, details.facts.iter().find(|other| other.id == fact.id)?))).collect();
    assert!(shared.len() > 3, "{shared:?}");
    assert!(shared.iter().all(|(one, other)| one.value == other.value), "{shared:?}");
}

/// Nothing can open an entry before M5, and a script is not told otherwise.
#[test]
fn opening_an_entry_is_declared_and_not_promised() {
    assert_eq!(ArchiverAction::OpenEntry.declaration().enabled, ActionAvailability::When(ENTRY_CAN_BE_OPENED));
    assert!(matches!(ArchiverOperation::OpenEntry.declaration().scripting, OperationScripting::NotScripted { .. }));
}

/// 0002 D3.1, 0025 section 7: one verb, and three ways to offer it.
#[test]
fn what_is_extracted_and_where_to_is_all_that_tells_the_three_apart() {
    let offered = |action: ArchiverAction| {
        let declared = action.declaration();
        let ActionEffect::Performs { operation, bindings } = declared.effect else { panic!("{action:?} performs nothing") };
        assert_eq!(operation, ArchiverOperation::Extract.id());
        let from = |param| bindings.iter().find(|bound| bound.param == param).unwrap().binding;
        (from(PARAM_ENTRIES), from(PARAM_DESTINATION), declared.enabled)
    };
    let selected = ActionAvailability::When(ENTRIES_ARE_SELECTED);
    assert_eq!(offered(ArchiverAction::ExtractHere), (ParamBinding::CurrentSelection, ParamBinding::Default, selected));
    assert_eq!(offered(ArchiverAction::ExtractTo), (ParamBinding::CurrentSelection, ParamBinding::Ask, selected));
    assert_eq!(offered(ArchiverAction::ExtractAll), (ParamBinding::Fixed(ParamConstant::Everything), ParamBinding::Ask, ActionAvailability::When(ARCHIVE_CAN_BE_EXTRACTED)));
    // Of an archive that is open or of a file, since nothing in it needs a list or a window (0044 section 7).
    assert_eq!(ArchiverOperation::Extract.declaration().target, OperationTarget::DocumentOrFiles(ARCHIVE));
    // So a script that names neither gets both, and M5.B can put smart extract behind the second.
    let defaults: Vec<_> = ArchiverOperation::Extract.declaration().params.iter().map(|param| (param.id, param.default)).collect();
    let beside = ParamDefault::Computed { described: MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE };
    assert_eq!(defaults, [(PARAM_ENTRIES, ParamDefault::Fixed(ParamConstant::Everything)), (PARAM_DESTINATION, beside)]);
}

/// 0027 item 1.2.
#[test]
fn what_is_read_goes_with_the_document_and_what_is_made_does_not() {
    for operation in ArchiverOperation::ALL {
        let OperationRuns::AsJob { serves, .. } = operation.declaration().runs else { panic!("{operation:?} is no job") };
        let expected = match operation {
            ArchiverOperation::Open | ArchiverOperation::OpenEntry | ArchiverOperation::OpenAnyway => OperationJobServes::TheDocument,
            ArchiverOperation::Extract => OperationJobServes::ThePerson,
        };
        assert_eq!(serves, expected, "{operation:?}");
    }
}

/// 0051 section 1: what only reads cannot make too much. Each button has a phrase of its own: the command
/// `open-anyway` is about something else.
#[test]
fn what_makes_files_may_ask_whether_to_go_on() {
    for operation in ArchiverOperation::ALL {
        let OperationRuns::AsJob { doubts, .. } = operation.declaration().runs else { panic!("{operation:?} is no job") };
        let expected = match operation {
            ArchiverOperation::Open | ArchiverOperation::OpenAnyway => OperationJobDoubts::Never,
            ArchiverOperation::OpenEntry => OperationJobDoubts::MayAsk { go_on: PHRASE_OPEN_ENTRY_ANYWAY },
            ArchiverOperation::Extract => OperationJobDoubts::MayAsk { go_on: PHRASE_EXTRACT_ANYWAY },
        };
        assert_eq!(doubts, expected, "{operation:?}");
    }
}

/// 0057 section 2: the name of an archive follows both. "Open" is not `open-entry`, which names a command.
#[test]
fn what_an_operation_does_is_said_as_an_activity_and_as_an_act() {
    for operation in ArchiverOperation::ALL {
        let OperationRuns::AsJob { activity, act, .. } = operation.declaration().runs else { panic!("{operation:?} is no job") };
        let expected = match operation {
            ArchiverOperation::Open | ArchiverOperation::OpenEntry | ArchiverOperation::OpenAnyway => (PHRASE_OPENING, PHRASE_OPEN),
            ArchiverOperation::Extract => (PHRASE_EXTRACTING, PHRASE_EXTRACT),
        };
        assert_eq!((activity, act), expected, "{operation:?}");
    }
}

/// They stand side by side on KDE, and then one number is not to have two names.
#[test]
fn a_fact_has_one_name_beside_the_list_and_in_properties() {
    let facts = |sheet| ARCHIVER.fact_sheets.iter().find(|declared| declared.id == sheet).unwrap().facts;
    let mut in_both = 0;
    for beside in facts(SHEET_DETAILS) {
        if let Some(in_properties) = facts(SHEET_ARCHIVE_FACTS).iter().find(|fact| fact.id == beside.id) {
            in_both += 1;
            assert_eq!(beside.label, in_properties.label, "{:?}", beside.id);
        }
    }
    assert!(in_both > 3, "{in_both}");
}

/// The platforms are peers, and this app is the same thing on each.
#[test]
fn everything_is_offered_everywhere() {
    for action in ARCHIVER.actions {
        assert_eq!(action.offered_on, PlatformSet::ALL, "{:?}", action.id);
    }
    assert!(ARCHIVER.operations.iter().all(|operation| operation.offered_on == PlatformSet::ALL));
    // And what is declared is about an archive: whether one is open is not declared (0025 item 1).
    let of_a_document = ObservableSource::DerivedByApp { scope: ObservableScope::OfADocument };
    assert!(ARCHIVER.observables.iter().all(|observable| observable.source == of_a_document));
}

#[test]
fn its_version_is_the_workspaces() {
    assert_eq!(ARCHIVER.identity.version, env!("CARGO_PKG_VERSION"));
}

/// What a person has set is stored under these, so they are spelt out here once more: a test that has to
/// be changed says that somebody's settings are lost (0045, point 5).
#[test]
fn the_ids_that_settings_are_stored_under_are_for_keeps() {
    let settings: Vec<_> = ARCHIVER.settings.offered_on(Platform::Kde).collect();
    assert_eq!(settings.iter().map(|setting| setting.id.0).collect::<Vec<_>>(), ["group-folders-first", "order-of-names", "when-a-file-manager-opens"]);
    assert_eq!((settings[0].value, settings[0].default), (SettingType::Flag, ParamConstant::Flag(false)), "0019 D12: \"no folders-first: Perfect\"");
    for (setting, ids, default) in [(settings[1], ["numbers-by-value", "digit-by-digit"], CHOICE_NUMBERS_BY_VALUE), (settings[2], ["show", "extract-here"], CHOICE_SHOW)] {
        let SettingType::Choice(choices) = setting.value else { panic!("{setting:?}") };
        assert_eq!(choices.iter().map(|choice| choice.id.0).collect::<Vec<_>>(), ids);
        assert_eq!(setting.default, ParamConstant::Choice(default));
    }
    for platform in Platform::ALL {
        assert_eq!(ARCHIVER.settings.offered_on(*platform).count(), settings.len(), "{platform:?}");
    }
}
