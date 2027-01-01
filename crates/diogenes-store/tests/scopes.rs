//! State about the app and state about a document (0025), through `update` alone.

mod common;

use std::sync::Mutex;

use diogenes_store::job::{JobControl, JobId};
use diogenes_store::testing::{COLLECTION, RecordingApplication, SYNTHETIC_APP, SyntheticCollection, rebuilt, update_where_each_is_where_it_says};
use diogenes_store::{
    ActionContext, AppState, ChangeSet, ComputedParamRequest, DocumentId, DocumentLocation, Effect, Intent, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome,
    OperationRefusal, ParamValue, RequestOrigin, SelectionEdit, SnapshotRow, StoreApplication, StoreDiagnostic, StoreInput, StoreNotice, StoreState,
    StoreUpdateScope, StoreView,
};
use diogenes_ui_model::{
    ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, CellValueType, Observable, ObservableDeclaration, ObservableId, ObservableScope,
    Presentable,
};

/// Of the app.
const SEVERAL_ARE_OPEN: Observable<bool> = Observable::new(ObservableId("several-are-open"));
/// Of a document, from what is its own.
const ANYTHING_SELECTED: Observable<bool> = Observable::new(ObservableId("anything-selected"));
/// Of a document, from what is another's.
const ONE_FROM_INSIDE_IS_OPEN: Observable<bool> = Observable::new(ObservableId("one-from-inside-is-open"));

const EXTRACT_ALL: ActionId = ActionId("extract-all");
const DELETE: ActionId = ActionId("delete");
const GATHER: ActionId = ActionId("gather");
const HELP: ActionId = ActionId("help");

const fn action(id: ActionId, enabled: ActionAvailability) -> ActionDeclaration {
    ActionDeclaration { effect: ActionEffect::Presents(Presentable::About), enabled, ..ActionDeclaration::new(id) }
}

fn definition() -> &'static AppDefinition {
    static DEFINITION: std::sync::LazyLock<&'static AppDefinition> = std::sync::LazyLock::new(|| {
        Box::leak(Box::new(AppDefinition {
            observables: const {
                &[
                    // Of both kinds in turn, so that a place in the table is not a place in a scope.
                    ObservableDeclaration::new(ANYTHING_SELECTED.id(), ObservableScope::OfADocument),
                    ObservableDeclaration::new(SEVERAL_ARE_OPEN.id(), ObservableScope::OfTheApp),
                    ObservableDeclaration::new(ONE_FROM_INSIDE_IS_OPEN.id(), ObservableScope::OfADocument),
                ]
            },
            actions: const {
                &[
                    action(EXTRACT_ALL, ActionAvailability::InADocument),
                    action(DELETE, ActionAvailability::When(ANYTHING_SELECTED)),
                    action(GATHER, ActionAvailability::When(SEVERAL_ARE_OPEN)),
                    action(HELP, ActionAvailability::Always),
                ]
            },
            ..SYNTHETIC_APP
        }))
    });
    &DEFINITION
}

#[derive(Debug, Default)]
struct ScopedApplication {
    recording: RecordingApplication,
    /// The documents gone through, of every input since it was last emptied.
    derived: Mutex<Vec<DocumentId>>,
}

impl StoreApplication for ScopedApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        self.recording.perform(call, scope)
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        self.recording.compute_param(request, view)
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        self.recording.notice(notice, scope)
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        let several = out.view().documents().nth(1).is_some();
        out.set(SEVERAL_ARE_OPEN, several);
        out.each_document(|out| {
            let (this, view) = (out.document(), out.view());
            let selected = view.selection_summary(this, COLLECTION).rows > 0;
            let from_inside = view
                .documents()
                .any(|other| matches!(view.location(other), Some(DocumentLocation::Nested { outer, .. }) if *outer == this));
            out.set(ANYTHING_SELECTED, selected);
            out.set(ONE_FROM_INSIDE_IS_OPEN, from_inside);
            self.derived.lock().unwrap().push(this);
        });
    }
}

#[derive(Debug)]
struct Bench {
    state: AppState<ScopedApplication>,
    changed: ChangeSet,
}

impl Bench {
    /// With a row in each document that it opens.
    fn new() -> Self {
        let store = StoreState::new(definition(), common::PLATFORM, common::NONCE);
        Self { state: AppState { store, application: ScopedApplication::default() }, changed: ChangeSet::new(definition()) }
    }

    /// What changed is of this input alone.
    fn feed(&mut self, input: StoreInput) -> Vec<Effect> {
        self.changed = ChangeSet::new(definition());
        self.state.application.derived.lock().unwrap().clear();
        update_where_each_is_where_it_says(&mut self.state, input, &mut self.changed)
    }

    fn intent(&mut self, intent: Intent) {
        self.feed(StoreInput::Intent(intent));
    }

    fn open(&mut self, location: DocumentLocation) -> DocumentId {
        self.intent(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
        let document = self.view().document_at(&location).expect("browsing opens a document");
        let rows = SyntheticCollection::new(&definition().collections[0]).entries(3).snapshot();
        let message = rebuilt(self.view(), document, COLLECTION, rows);
        self.feed(StoreInput::Message(message));
        document
    }

    fn select(&mut self, document: DocumentId, selected: bool) {
        let generation = self.view().snapshot(document, COLLECTION).unwrap().generation();
        let rows = SnapshotRow::new(0)..SnapshotRow::new(1);
        let edit = if selected { SelectionEdit::Add { parent: None, rows } } else { SelectionEdit::Remove { parent: None, rows } };
        self.intent(Intent::SelectionEdited { document, collection: COLLECTION, generation, edit });
    }

    fn view(&self) -> StoreView<'_> {
        self.state.store.view()
    }

    fn changes(&self) -> Vec<(Option<DocumentId>, ObservableId)> {
        self.changed.iter().collect()
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.state.store.diagnostics().cloned().collect()
    }
}

#[test]
fn two_open_documents_hold_different_values_of_one_observable() {
    let mut bench = Bench::new();
    let (a, b) = (bench.open(common::file("/a.zip")), bench.open(common::file("/b.zip")));

    bench.select(a, true);
    assert_eq!([a, b].map(|document| bench.view().get(ANYTHING_SELECTED, Some(document))), [true, false]);
    assert_eq!([a, b].map(|document| bench.view().is_available(DELETE, Some(document))), [true, false]);
    // `contains` says of what `get` answers whether it changed, for the same arguments.
    assert_eq!(bench.changes(), [(Some(a), ANYTHING_SELECTED.id())]);
    assert_eq!([Some(a), Some(b), None].map(|document| bench.changed.contains(ANYTHING_SELECTED, document)), [true, false, false]);
    assert!(!bench.changed.contains(SEVERAL_ARE_OPEN, Some(a)));
    assert!(!bench.changed.is_empty() && ChangeSet::new(definition()).is_empty(), "a document's alone is something");

    bench.select(b, true);
    bench.select(a, false);
    assert_eq!([a, b].map(|document| bench.view().get(ANYTHING_SELECTED, Some(document))), [false, true]);
    assert_eq!(bench.changes(), [(Some(a), ANYTHING_SELECTED.id())], "b's window finds nothing of its document's");
    assert_eq!(bench.diagnostics(), []);
}

/// 0025 item 2.2: nobody chooses which.
#[test]
fn an_input_about_one_document_restates_all_of_them() {
    let mut bench = Bench::new();
    let documents = ["/a.zip", "/b.zip", "/c.zip"].map(|path| bench.open(common::file(path)));
    bench.select(documents[1], true);
    assert_eq!(*bench.state.application.derived.lock().unwrap(), documents, "each once, oldest first");
    bench.intent(Intent::ActionInvoked { action: ActionId("no-such"), context: ActionContext::default() });
    assert_eq!(*bench.state.application.derived.lock().unwrap(), documents, "for the input that was dropped, too");
}

/// What a rule for choosing documents by the input would get wrong (0025 "Why").
#[test]
fn opening_what_is_inside_changes_what_is_true_of_the_outer_one() {
    let mut bench = Bench::new();
    let (outer, other) = (bench.open(common::file("/outer.zip")), bench.open(common::file("/other.zip")));
    let entry = bench.view().snapshot(outer, COLLECTION).unwrap().child_at(None, SnapshotRow::new(0));
    let nested = DocumentLocation::Nested { outer, entry };
    bench.intent(Intent::OpenRequested { locations: vec![nested.clone()], origin: RequestOrigin::FileManager, beside: None });
    let inner = bench.view().document_at(&nested).unwrap();
    assert_eq!([outer, other, inner].map(|document| bench.view().get(ONE_FROM_INSIDE_IS_OPEN, Some(document))), [true, false, false]);
    assert_eq!(bench.changes(), [(Some(outer), ONE_FROM_INSIDE_IS_OPEN.id())]);

    bench.intent(Intent::CloseRequested { documents: vec![inner] });
    assert!(!bench.view().get(ONE_FROM_INSIDE_IS_OPEN, Some(outer)));
    assert_eq!(bench.changes(), [(Some(outer), ONE_FROM_INSIDE_IS_OPEN.id())]);
}

/// An empty window, beside a full one.
#[test]
fn where_there_is_no_document_a_documents_actions_are_shut() {
    let mut bench = Bench::new();
    let all = [EXTRACT_ALL, DELETE, GATHER, HELP];
    let available = |bench: &Bench, document| all.map(|action| bench.view().is_available(action, document));
    assert_eq!(available(&bench, None), [false, false, false, true]);

    let (a, b) = (bench.open(common::file("/a.zip")), bench.open(common::file("/b.zip")));
    bench.select(a, true);
    assert_eq!(available(&bench, Some(a)), [true, true, true, true]);
    assert_eq!(available(&bench, Some(b)), [true, false, true, true]);
    assert_eq!(available(&bench, None), [false, false, true, true], "what is the app's is the same everywhere");
    assert!(!bench.view().get(ANYTHING_SELECTED, None));
    assert!(bench.view().get(SEVERAL_ARE_OPEN, None) && bench.view().get(SEVERAL_ARE_OPEN, Some(b)));

    // The store asks the same question of what is invoked, and of the document it is invoked in.
    for (action, document) in [(EXTRACT_ALL, None), (DELETE, None), (DELETE, Some(b))] {
        bench.intent(Intent::ActionInvoked { action, context: ActionContext { document, ..ActionContext::default() } });
        assert_eq!(bench.diagnostics().pop(), Some(StoreDiagnostic::ActionNotEnabled { action }), "in {document:?}");
    }
    let refused = bench.diagnostics().len();
    for (action, document) in [(EXTRACT_ALL, Some(b)), (DELETE, Some(a)), (HELP, None)] {
        bench.intent(Intent::ActionInvoked { action, context: ActionContext { document, ..ActionContext::default() } });
    }
    assert_eq!(bench.diagnostics().len(), refused);

    bench.intent(Intent::CloseRequested { documents: vec![a] });
    assert_eq!(available(&bench, Some(a)), [false, false, false, true], "a window may be asked about a document that has just closed");
}

/// Within one turn, which may be of several inputs.
#[test]
fn what_changed_of_a_document_goes_with_it() {
    let mut bench = Bench::new();
    let (a, b) = (bench.open(common::file("/a.zip")), bench.open(common::file("/b.zip")));
    let mut changed = ChangeSet::new(definition());
    let generation = bench.view().snapshot(a, COLLECTION).unwrap().generation();
    let edit = |document| {
        let edit = SelectionEdit::Add { parent: None, rows: SnapshotRow::new(0)..SnapshotRow::new(1) };
        Intent::SelectionEdited { document, collection: COLLECTION, generation, edit }
    };
    update_where_each_is_where_it_says(&mut bench.state, StoreInput::Intent(edit(a)), &mut changed);
    assert!(changed.contains(ANYTHING_SELECTED, Some(a)));
    update_where_each_is_where_it_says(&mut bench.state, StoreInput::Intent(Intent::CloseRequested { documents: vec![a] }), &mut changed);
    assert!(!changed.contains(ANYTHING_SELECTED, Some(a)));
    assert_eq!(changed.iter().collect::<Vec<_>>(), [(None, SEVERAL_ARE_OPEN.id())]);
    assert!(!bench.view().get(ANYTHING_SELECTED, Some(b)));
}

// ---- mistakes of the app's -------------------------------------------------------------

#[test]
fn the_wrong_writer_is_refused_and_says_which_is_right() {
    let stored = |key: Observable<bool>| Observable::new(key.id());
    let flag = diogenes_store::StoredCellValue::Flag(true);
    let application = RecordingApplication {
        derived: vec![(stored(ANYTHING_SELECTED), flag.clone())],
        derived_of_each_document: vec![(stored(SEVERAL_ARE_OPEN), flag)],
        ..Default::default()
    };
    let mut bench = common::Bench::with_store(StoreState::new(definition(), common::PLATFORM, common::NONCE), application);
    bench.changed = ChangeSet::new(definition());
    let document = bench.open("/a.zip");
    // Once when it was opened, and once when it was known where it is.
    let said = bench.diagnostics();
    assert_eq!(said[..2], said[2..]);
    let [
        StoreDiagnostic::ObservableNotWritten { observable: of_a_document, because: not_the_apps },
        StoreDiagnostic::ObservableNotWritten { observable: of_the_app, because: not_a_documents },
    ] = &said[..2]
    else {
        panic!("{said:?}")
    };
    assert_eq!([*of_a_document, *of_the_app], [ANYTHING_SELECTED.id(), SEVERAL_ARE_OPEN.id()]);
    assert!(not_the_apps.contains("ObservableWriter::each_document"), "{not_the_apps}");
    assert!(not_a_documents.contains("ObservableWriter::set"), "{not_a_documents}");
    assert!(!bench.view().get(ANYTHING_SELECTED, Some(document)) && !bench.view().get(SEVERAL_ARE_OPEN, None));
}

/// Derives what is the app's, and forgets that there are documents.
#[derive(Debug, Default)]
struct ForgetfulApplication(RecordingApplication);

impl StoreApplication for ForgetfulApplication {
    fn perform(&mut self, call: OperationCall<'_>, scope: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        self.0.perform(call, scope)
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, view: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        self.0.compute_param(request, view)
    }

    fn notice(&mut self, notice: StoreNotice<'_>, scope: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        self.0.notice(notice, scope)
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        out.set(SEVERAL_ARE_OPEN, false);
    }
}

#[test]
fn documents_that_are_forgotten_are_reported_once() {
    let said = |definition: &'static AppDefinition| {
        let store = StoreState::new(definition, common::PLATFORM, common::NONCE);
        let (mut state, mut changed) = (AppState { store, application: ForgetfulApplication::default() }, ChangeSet::new(definition));
        // An input that does nothing.
        update_where_each_is_where_it_says(&mut state, StoreInput::Intent(Intent::JobControlRequested { job: JobId(1), control: JobControl::Pause }), &mut changed);
        let before = state.store.diagnostics().count();
        for path in ["/a.zip", "/b.zip"] {
            update_where_each_is_where_it_says(&mut state, StoreInput::Intent(common::open(path, RequestOrigin::FileManager)), &mut changed);
        }
        (before, state.store.diagnostics().cloned().collect::<Vec<_>>())
    };
    assert_eq!(said(definition()), (0, vec![StoreDiagnostic::DocumentObservablesNotDerived]), "not while nothing is open, and not again");

    // Where nothing about a document is declared there is nothing to forget.
    let only_the_apps = AppDefinition {
        observables: const {
            &[
                ObservableDeclaration::new(SEVERAL_ARE_OPEN.id(), ObservableScope::OfTheApp),
                ObservableDeclaration { value: CellValueType::Text, ..ObservableDeclaration::new(ObservableId("summary"), ObservableScope::OfTheApp) },
            ]
        },
        ..*definition()
    };
    assert_eq!(said(Box::leak(Box::new(only_the_apps))), (0, vec![]));
}
