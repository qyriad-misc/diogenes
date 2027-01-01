//! Many documents, all restated on every input (0025 item 2, "Cost"). Alone in its binary, as
//! `scale.rs` is and for the same reason; what counts against the budget is the same, too.
//!
//! If it fails, the first remedy is in 0025 "Revisit if": skip documents by the *for* brief's rule.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use diogenes_store::testing::{answer_of_nothing_more, SYNTHETIC_APP, run_many_documents_session};
use diogenes_store::{
    ComputedParamRequest, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal, OperationRefusalReason, ParamValue, StoreApplication, StoreNotice,
    StoreTuning, StoreUpdateScope, StoreView,
};
use diogenes_ui_model::{AppDefinition, Observable, ObservableDeclaration, ObservableId, ObservableScope};

const DOCUMENTS: usize = 100;
const OBSERVABLES: usize = 32;
const INPUTS: usize = 200;

static FLAGS: LazyLock<Vec<Observable<bool>>> = LazyLock::new(|| {
    // Alike but for the end, as an app's are not: the lookup gets no help from the names.
    (0..OBSERVABLES).map(|number| Observable::new(ObservableId(format!("archive-can-be-changed-{number}").leak()))).collect()
});

static DEFINITION: LazyLock<&'static AppDefinition> = LazyLock::new(|| {
    let observables: Vec<_> = FLAGS.iter().map(|flag| ObservableDeclaration::new(flag.id(), ObservableScope::OfADocument)).collect();
    Box::leak(Box::new(AppDefinition { observables: observables.leak(), ..SYNTHETIC_APP }))
});

/// Reads something of each document and sets all of its observables, to what they were or to
/// the opposite.
#[derive(Debug)]
struct ManyDocumentsApplication {
    all_change: bool,
    derivations: AtomicU64,
    /// What it wastes in every input: a lock, a disk, a thread it waits for.
    waits: Duration,
    /// And what it wastes at work: so many steps, and not so much time. Until a time has gone by on the clock, a
    /// thread that was not let run may have done next to nothing, and the session is right to say so.
    works: u64,
}

fn work(steps: u64) {
    for step in 0..steps {
        std::hint::black_box(step);
    }
}

/// How many steps take this long where nothing gets in the way.
fn steps_in(time: Duration) -> u64 {
    const SOME: u64 = 100_000;
    let quickest = (0..50).map(|_| {
        let began = std::time::Instant::now();
        work(SOME);
        began.elapsed()
    });
    (time.as_nanos() * u128::from(SOME) / quickest.min().unwrap_or_default().as_nanos().max(1)) as u64
}

impl StoreApplication for ManyDocumentsApplication {
    fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        OperationOutcome::Completed
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        let reason = OperationRefusalReason::NoComputedValue { param: request.param };
        Err(OperationRefusal { operation: request.operation, reason, message: "nothing is computed here".to_owned() })
    }

    fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        answer_of_nothing_more(notice)
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, out: &mut ObservableWriter<'_>) {
        let input = self.derivations.fetch_add(1, Ordering::Relaxed);
        let value = self.all_change && input % 2 == 1;
        if !self.waits.is_zero() {
            std::thread::sleep(self.waits);
        }
        work(self.works);
        out.each_document(|out| {
            let is_open = out.view().location(out.document()).is_some();
            FLAGS.iter().for_each(|flag| out.set(*flag, is_open && value));
        });
    }
}

/// One test, because it is alone in its binary: beside another it would be measured with that one.
#[test]
fn a_hundred_documents_cost_no_update_its_budget() {
    a_session_that_should_fail_does();
    for all_change in [true, false] {
        let application = || ManyDocumentsApplication { all_change, derivations: AtomicU64::new(0), waits: Duration::ZERO, works: 0 };
        let report = run_many_documents_session(&DEFINITION, application, StoreTuning::default(), DOCUMENTS, INPUTS);
        println!("every value changes: {all_change}. {report:#?}");
        assert_eq!(report.updates, (2 * DOCUMENTS + INPUTS) as u64, "each is asked for, and then it is known where it is");
        assert!(!report.took.is_zero() && report.application.took >= report.application.longest_took);
    }
}

/// What every session rests on, and could not do on Windows and macOS until 0026: an application
/// that waits is found out, by name and with how long. On Linux at once; elsewhere because it waited
/// in each of five sessions, which is also how one is found that only works too long, on any system.
fn a_session_that_should_fail_does() {
    let session = |waits, works| {
        let application = || ManyDocumentsApplication { all_change: false, derivations: AtomicU64::new(0), waits, works };
        let failed = std::panic::catch_unwind(|| run_many_documents_session(&DEFINITION, application, StoreTuning::default(), 3, 3));
        *failed.expect_err("it took too long, and was not found out").downcast::<String>().expect("a failed session says why")
    };
    let said = session(Duration::ZERO, steps_in(Duration::from_millis(6)));
    assert!(said.contains("in each of 5 sessions"), "{said}");

    let said = session(Duration::from_millis(3), 0);
    // Not that all six are named: of one that a busy machine held up as well, too much may be excused.
    for part in ["over the budget of 2ms with 3 documents", "Intent::OpenRequested", "Message::DocumentReach", "`derive_observables`"] {
        assert!(said.contains(part), "{part:?} is missing from: {said}");
    }
}
