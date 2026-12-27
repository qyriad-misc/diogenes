//! Jobs that left out as much as an archive can have, one after the other: what their ends cost the UI
//! thread (0033 section 3, 0040 item 13). Alone in its binary, as `scale.rs` is.

mod common;

use common::{extract_job, rename};
use diogenes_archive_model::{ArchiveOwnHeaders, ArchiveReported, EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding, EntryPath};
use diogenes_job_model::{JobCommitReport, JobEnd, JobOutcome};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobFindings, ArchiveJobOutcome, JobDiagnostic};
use diogenes_store::job::{JobAccount, JobAccountCause, JobAccountFate, JobAccountItem, JobAccountPart, JobFailure, JobItemLabel, JobPromptRoute};
use diogenes_store::testing::{SYNTHETIC_APP, run_job_ends_session};
use diogenes_store::{
    CollectionArrangement, ComputedParamRequest, DocumentId, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal, ParamValue, RequestOrigin, StoreApplication, StoreNotice, StoreTuning,
    StoreUpdateScope, StoreView,
};
use diogenes_ui_model::CollectionId;

/// Begins a job when it is asked for anything, and does nothing when that ends: a recording one would
/// copy all that is measured here.
#[derive(Debug)]
struct Quiet;

impl StoreApplication for Quiet {
    fn perform(&mut self, _: OperationCall<'_>, cx: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        OperationOutcome::AwaitsJob(cx.start_job(extract_job(None, JobPromptRoute::Interactive)))
    }

    fn compute_param(&self, request: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        panic!("{request:?}")
    }

    fn notice(&mut self, _: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        NoticeAnswer::Nothing
    }

    fn arrangement(&self, _: DocumentId, _: CollectionId, _: StoreView<'_>) -> CollectionArrangement {
        CollectionArrangement::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

/// More than are kept, so that the oldest have to go for each of the last.
const JOBS: usize = 60;

/// All that the engine puts into one: 500 names of every cause, and a thousand remarks for the log.
fn worst() -> ArchiveJobEnd {
    let because = || JobFailure { what: "This entry is damaged in the archive: its contents are not what it says they are.".to_owned(), to: None, remedy: Some("Get it again.".to_owned()), way_past: None };
    let named = |number: u64| JobAccountItem { item: JobItemLabel(format!("a folder/another folder/a file of a usual name {number}.jpeg")), fate: JobAccountFate::NotThere(because()) };
    let part = |cause| JobAccountPart { cause, count: 1_000_000, named: (0..500).map(named).collect() };
    let account = JobAccount::of(JobAccountCause::ALL.map(part).to_vec());
    let entry = |number: u64| EntryPath {
        stored: ArchiveReported::NotStored,
        alternates: vec![],
        decoded: format!("a folder/another folder/a file of a usual name {number}.jpeg"),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::DecodedByBackend, lossy: false },
        hazards: vec![],
    };
    let failed = |number| JobDiagnostic::EntryFailed { entry: entry(number), error: because(), diagnosis: Some("the checksum is another".to_owned()) };
    let committed = JobCommitReport { entries_left_out: account.counts().entries_left_out(), ..Default::default() };
    let found = ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared };
    ArchiveJobEnd::reported(ArchiveJobOutcome::completed(committed, account, (0..1000).map(failed).collect(), found))
}

#[test]
fn a_job_that_has_as_much_to_tell_as_there_can_be_costs_no_update_its_budget() {
    let JobEnd::Reported(JobOutcome::Completed { account, .. }) = worst().end else { unreachable!() };
    let kept = StoreTuning::default().job_accounts_kept_bytes / account.bytes_held();
    println!("each account takes {} bytes in the store, which keeps {kept} of them", account.bytes_held());
    assert!((1..JOBS).contains(&kept));
    let report = run_job_ends_session(&SYNTHETIC_APP, || Quiet, StoreTuning::default(), &rename(RequestOrigin::FileManager), &|| (0..JOBS).map(|_| worst()).collect());
    println!("{report:#?}");
}
