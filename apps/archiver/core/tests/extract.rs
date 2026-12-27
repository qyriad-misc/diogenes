//! Extracting, from the gesture to what a host is given: the store, the executor with its
//! threads, the real `rust-zip` listing, and a host that writes down each specification and on
//! which thread it came. What a specification says of the archive and its entries is held against
//! what the real engine reads there. That files come of it is the last test, which waits for a
//! backend that reads entries.

#[path = "../examples/headless/session.rs"]
#[allow(dead_code, reason = "each test uses its own part of it")]
mod session;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

use archiver_definition::ids::{ENTRIES, ENTRIES_ARE_SELECTED, PARAM_DESTINATION, PARAM_ENTRIES};
use archiver_definition::{ArchiverAction, ArchiverOperation};
use diogenes_archive_model::{ArchiveOpenOptions, ArchiveOwnHeaders, ArchiveReadingChoice, BackendChoice, EntryRef, EntrySelection};
use diogenes_job_host::{InProcessJobHost, JobHandle, JobHost};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_job_proto::{ArchiveJobEnd, ArchiveJobEnding, ArchiveJobFindings, ArchiveJobOutcome, JobError, JobEvent, JobKind, JobObserver, JobSpec};
use diogenes_store::job::{
    JobAccountCounts, JobCommand, JobConflictPolicy, JobControl, JobId, JobProgressSnapshot, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute,
};
use diogenes_store::{
    ActionContext, DocumentId, DocumentListing, DocumentLocation, DocumentReach, Intent, JobWorkEntries, Message, OpenDisposition, OpenDispositionPolicy, OperationRefusalReason,
    OperationSubject, ParamValue, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, SelectionEdit, SnapshotRow, StoreDiagnostic, StoreJobEnding,
};
use session::{HeadlessSession, is_listed};

const PATIENCE: Duration = Duration::from_secs(60);

// ---- the host ---------------------------------------------------------------

/// Lists for real, and extracts nothing: it says at once that it has.
#[derive(Debug)]
struct NotingJobHost {
    lists: InProcessJobHost,
    extracts: InProcessJobHost,
    noted: Mutex<Vec<(JobSpec, ThreadId)>>,
    /// Waits here before it takes an extraction, if there is one.
    gate: Mutex<Option<Receiver<()>>>,
    panics: bool,
}

fn found_nothing() -> ArchiveJobFindings {
    ArchiveJobFindings { changed: None, own_headers: ArchiveOwnHeaders::NotCompared }
}

impl NotingJobHost {
    fn new() -> Self {
        let extracts = InProcessJobHost::running(|_, _| ArchiveJobOutcome::completed(Default::default(), Default::default(), vec![], found_nothing()));
        Self { lists: InProcessJobHost::new(), extracts, noted: Mutex::default(), gate: Mutex::default(), panics: false }
    }
}

impl JobHost for NotingJobHost {
    fn start(&self, spec: JobSpec, observer: Arc<dyn JobObserver>) -> JobHandle {
        if matches!(spec.kind, JobKind::List { .. }) {
            return self.lists.start(spec, observer);
        }
        assert!(!self.panics, "the test has the host fail");
        self.noted.lock().unwrap().push((spec.clone(), std::thread::current().id()));
        if let Some(gate) = &*self.gate.lock().unwrap() {
            gate.recv_timeout(PATIENCE).unwrap();
        }
        self.extracts.start(spec, observer)
    }
}

/// What the real engine finds in the archive of this extraction, opened with the options that it
/// would be opened with.
fn read_for_real(spec: &JobSpec) -> (ArchiveJobEnd, Vec<EntryRef>) {
    let JobKind::Extract { archive, .. } = &spec.kind else { panic!("{spec:?}") };
    let options = match &spec.backend {
        BackendChoice::Pinned { seal, .. } => seal.options.clone(),
        BackendChoice::Chain { .. } => ArchiveOpenOptions::default(),
        other => panic!("{other:?}"),
    };
    let rules = archiver_core::ArchiverBackendRules::default().rules;
    let spec = JobSpec { kind: JobKind::List { archive: archive.clone(), options }, backend: BackendChoice::Chain { rules, exclusions: vec![] }, ..spec.clone() };
    let found = Arc::new(EntriesFound::default());
    let end = InProcessJobHost::new().start(spec, found.clone()).wait();
    (end, std::mem::take(&mut *found.0.lock().unwrap()))
}

#[derive(Debug, Default)]
struct EntriesFound(Mutex<Vec<EntryRef>>);

impl JobObserver for EntriesFound {
    fn progress(&self, _: &JobProgressSnapshot) {}
    fn event(&self, event: &JobEvent) {
        if let JobEvent::Entries(batch) = event {
            self.0.lock().unwrap().extend(batch.iter().map(|record| EntryRef { ordinal: record.ordinal, check: record.check.clone() }));
        }
    }
    fn ended(&self, _: &JobEnd, _: Option<&ArchiveJobEnding>) {}
}

/// Why a job failed.
fn error(end: &ArchiveJobEnd) -> Option<&JobError> {
    match (&end.end, &end.archive) {
        (JobEnd::Reported(JobOutcome::Failed { .. }), Some(ArchiveJobEnding::Reported(archive))) => archive.error.as_ref(),
        _ => None,
    }
}

// ---- the session --------------------------------------------------------------

#[derive(Debug)]
struct Bench {
    session: HeadlessSession,
    host: Arc<NotingJobHost>,
}

fn fixture(name: &str) -> PathBuf {
    std::path::absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/corpus/zip").join(name)).unwrap()
}

/// Absolute on every platform.
fn elsewhere() -> PathBuf {
    std::env::temp_dir().join("elsewhere")
}

impl Bench {
    fn new() -> Self {
        Self::with(NotingJobHost::new(), OpenDispositionPolicy::STANDARD)
    }

    fn with(host: NotingJobHost, policy: OpenDispositionPolicy) -> Self {
        let host = Arc::new(host);
        let session = HeadlessSession::start(|composition| {
            composition.jobs = host.clone();
            composition.open_policy = Some(policy);
        });
        Self { session, host }
    }

    fn intent(&self, intent: Intent) {
        self.session.store.dispatch(intent);
    }

    fn open(&mut self, path: &Path) -> DocumentId {
        let location = DocumentLocation::File(path.to_owned());
        self.intent(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
        let document = self.session.store.with(|store| store.view().document_at(&location)).unwrap();
        self.wait_for_list(document);
        document
    }

    fn wait_for_list(&mut self, document: DocumentId) {
        assert!(self.session.run_until(PATIENCE, |store, shown| is_listed(store, shown, document)));
    }

    /// The first `rows` of the list.
    fn select(&self, document: DocumentId, rows: u32) {
        let generation = self.session.store.with(|store| store.view().snapshot(document, ENTRIES).unwrap().generation());
        let edit = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(0)..SnapshotRow::new(rows)].into_iter().collect())].into());
        self.intent(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit });
    }

    fn invoke(&self, action: ArchiverAction, document: DocumentId) {
        self.intent(Intent::ActionInvoked { action: action.id(), context: ActionContext::of_document(document) });
    }

    fn request(&self, document: DocumentId, arguments: Vec<(diogenes_ui_model::ParamId, ParamValue)>, origin: RequestOrigin) {
        self.intent(Intent::OperationRequested { operation: ArchiverOperation::Extract.id(), subject: OperationSubject::Document(document), arguments, origin });
    }

    fn question(&self) -> Option<(PromptId, PromptQuestion)> {
        self.session.store.with(|store| store.view().prompts().next().map(|(id, asked)| (id, asked.clone())))
    }

    fn extractions(&self) -> Vec<JobId> {
        self.session.store.with(|store| store.view().jobs().filter(|(_, job)| job.operation == ArchiverOperation::Extract.id()).map(|(id, _)| id).collect())
    }

    fn wait_for_end(&mut self, job: JobId) -> StoreJobEnding {
        let ending = |store: &diogenes_store::Store| store.view().job(job).unwrap().ending.clone();
        assert!(self.session.run_until(PATIENCE, |store, _| ending(store).is_some()));
        self.session.store.with(ending).unwrap()
    }

    /// The only extraction there was, once it has ended.
    #[track_caller]
    fn extracted(&mut self) -> JobSpec {
        let [job] = self.extractions()[..] else { panic!("one extraction was expected: {:#?}", self.diagnostics()) };
        assert_eq!(self.wait_for_end(job), StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE });
        let noted = self.host.noted.lock().unwrap();
        let [(spec, thread)] = &noted[..] else { panic!("{noted:?}") };
        assert_ne!(*thread, std::thread::current().id(), "a specification is built, and its host called, off the UI thread");
        assert_eq!(spec.id, job);
        spec.clone()
    }

    fn diagnostics(&self) -> Vec<StoreDiagnostic> {
        self.session.store.with(|store| store.diagnostics().cloned().collect())
    }

    #[track_caller]
    fn refusal(&self) -> (OperationRefusalReason, String) {
        let refused = self.diagnostics().into_iter().rev().find_map(|said| match said {
            StoreDiagnostic::OperationRefused(refusal) => Some((refusal.reason, refusal.message)),
            _ => None,
        });
        refused.unwrap_or_else(|| panic!("nothing was refused: {:#?}", self.diagnostics()))
    }
}

fn parts(spec: &JobSpec) -> (&EntrySelection, PathBuf) {
    let JobKind::Extract { selection, destination, .. } = &spec.kind else { panic!("{spec:?}") };
    (selection, destination.os.to_os_string().unwrap().into())
}

// ---- what is asked for ----------------------------------------------------------

#[test]
fn extract_here_takes_what_is_selected_to_where_the_archive_is() {
    let mut bench = Bench::new();
    let path = fixture("plain.zip");
    let document = bench.open(&path);
    bench.select(document, 1);
    bench.invoke(ArchiverAction::ExtractHere, document);
    assert_eq!(bench.question(), None);

    let spec = bench.extracted();
    let (selection, destination) = parts(&spec);
    let EntrySelection::Refs(entries) = selection else { panic!("{selection:?}") };
    assert_eq!(entries.len(), 1);
    assert_eq!(destination, path.parent().unwrap());
    assert_eq!((spec.conflicts, spec.prompts), (JobConflictPolicy::Ask, JobPromptRoute::Interactive));

    // To the listing it was selected from: its backend, its options, its archive (0007 D4.3).
    let seal = bench.session.store.with(|store| store.view().archive_state(document).unwrap().seal);
    let BackendChoice::Pinned { seal: pinned, .. } = &spec.backend else { panic!("{:?}", spec.backend) };
    assert_eq!(*pinned, seal);
    let JobKind::Extract { fingerprint, .. } = &spec.kind else { unreachable!() };
    assert_eq!(*fingerprint, Some(seal.archive));
    let (_, found) = read_for_real(&spec);
    assert!(found.contains(&entries[0]), "{entries:?} is one of {found:?}");
}

#[test]
fn extract_to_asks_for_the_folder_and_begins_with_the_archives_own() {
    let mut bench = Bench::new();
    let path = fixture("plain.zip");
    let document = bench.open(&path);
    bench.select(document, 2);
    let beside = ParamValue::Directory(path.parent().unwrap().to_owned());

    bench.invoke(ArchiverAction::ExtractTo, document);
    let (prompt, question) = bench.question().unwrap();
    let asked = PromptQuestion::Gather { action: ArchiverAction::ExtractTo.id(), asking: vec![PARAM_DESTINATION], initial: vec![(PARAM_DESTINATION, beside)] };
    assert_eq!(question, asked);
    bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
    assert_eq!(bench.extractions(), []);

    bench.invoke(ArchiverAction::ExtractTo, document);
    let (prompt, _) = bench.question().unwrap();
    // What was selected when it was asked for is what is meant.
    bench.select(document, 3);
    let answer = PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(elsewhere()))]);
    bench.intent(Intent::PromptAnswered { prompt, answer });
    let spec = bench.extracted();
    let (selection, destination) = parts(&spec);
    assert!(matches!(selection, EntrySelection::Refs(entries) if entries.len() == 2), "{selection:?}");
    assert_eq!(destination, elsewhere());
}

/// Whether it was selected or never was, "everything" is one word and not a list.
#[test]
fn everything_is_said_as_everything() {
    for action in [ArchiverAction::ExtractHere, ArchiverAction::ExtractAll] {
        let mut bench = Bench::new();
        let document = bench.open(&fixture("plain.zip"));
        if action == ArchiverAction::ExtractHere {
            bench.select(document, 3);
        }
        bench.invoke(action, document);
        if let Some((prompt, _)) = bench.question() {
            assert_eq!(action, ArchiverAction::ExtractAll);
            bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Gathered(vec![(PARAM_DESTINATION, ParamValue::Directory(elsewhere()))]) });
        }
        let spec = bench.extracted();
        assert_eq!(*parts(&spec).0, EntrySelection::All, "{action:?}");
        assert!(matches!(spec.backend, BackendChoice::Pinned { .. }), "{:?}", spec.backend);
    }
}

// ---- which archive, and how it is read ---------------------------------------------

#[test]
fn what_was_opened_anyway_is_extracted_as_it_is_shown() {
    let mut bench = Bench::new();
    let document = bench.open(&fixture("two-ends.zip"));
    bench.invoke(ArchiverAction::OpenAnyway, document);
    bench.wait_for_list(document);
    let shown = bench.session.rows(document).len() as u32;
    assert!(shown > 0);
    bench.select(document, shown);
    bench.invoke(ArchiverAction::ExtractHere, document);

    let spec = bench.extracted();
    let BackendChoice::Pinned { seal, .. } = &spec.backend else { panic!("{:?}", spec.backend) };
    assert_eq!(seal.options.reading, ArchiveReadingChoice::Preferred);
    assert_eq!(read_for_real(&spec).1.len(), shown as usize);
}

fn extracting_opens() -> Bench {
    Bench::with(NotingJobHost::new(), OpenDispositionPolicy { from_file_manager: OpenDisposition::ExtractBeside })
}

fn from_the_file_manager(path: &Path) -> Intent {
    Intent::OpenRequested { locations: vec![DocumentLocation::File(path.to_owned())], origin: RequestOrigin::FileManager, beside: None }
}

/// 0024 item 2.6. Nobody has listed it, and no window is opened for it.
#[test]
fn an_archive_that_nobody_listed_is_opened_as_anybody_would() {
    let mut bench = extracting_opens();
    let path = fixture("plain.zip");
    bench.intent(from_the_file_manager(&path));
    assert_eq!(bench.session.store.with(|store| store.view().documents().count()), 0);
    let spec = bench.extracted();
    assert_eq!(parts(&spec), (&EntrySelection::All, path.parent().unwrap().to_owned()));
    assert!(matches!(&spec.backend, BackendChoice::Chain { rules, .. } if !rules.is_empty()), "{:?}", spec.backend);
    assert!(matches!(spec.kind, JobKind::Extract { fingerprint: None, .. }));
    assert_eq!(spec.prompts, JobPromptRoute::Interactive, "somebody clicked in the file manager");
    assert_eq!(read_for_real(&spec).1.len(), 3);
}

#[test]
fn an_archive_that_nobody_listed_and_that_has_two_contents_is_refused_and_not_guessed_at() {
    let mut bench = extracting_opens();
    bench.intent(from_the_file_manager(&fixture("two-ends.zip")));
    let (end, _) = read_for_real(&bench.extracted());
    assert!(matches!(error(&end), Some(JobError::ArchiveDisputed { asked: ArchiveReadingChoice::Undisputed, .. })), "{end:?}");
    assert!(end.end.failure().unwrap().what.contains("in more than one way"));
}

/// The job is about the archive as it was listed, and not about what is there by now.
#[test]
fn an_archive_that_has_changed_since_is_not_extracted() {
    let directory = std::env::temp_dir().join(format!("diogenes-extract-changed-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("a.zip");
    std::fs::copy(fixture("plain.zip"), &path).unwrap();
    let mut bench = Bench::new();
    let document = bench.open(&path);
    std::fs::copy(fixture("dup.zip"), &path).unwrap();
    bench.select(document, 1);
    bench.invoke(ArchiverAction::ExtractHere, document);
    let spec = bench.extracted();
    let JobKind::Extract { archive, fingerprint, selection, .. } = spec.kind.clone() else { unreachable!() };
    // Opens and checks as an extraction does, and writes nothing.
    let end = InProcessJobHost::new().start(JobSpec { kind: JobKind::Test { archive, fingerprint, selection }, ..spec }, Arc::new(EntriesFound::default())).wait();
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(matches!(error(&end), Some(JobError::ArchiveChangedSinceListed { .. })), "{end:?}");
}

// ---- who asks ------------------------------------------------------------------------

#[test]
fn a_script_that_says_nothing_gets_everything_beside_the_archive_and_no_question() {
    for (origin, prompts) in [(RequestOrigin::Automation, JobPromptRoute::Unattended), (RequestOrigin::FileManager, JobPromptRoute::Interactive)] {
        let mut bench = Bench::new();
        let path = fixture("plain.zip");
        let document = bench.open(&path);
        bench.request(document, vec![], origin);
        assert_eq!(bench.question(), None);
        let spec = bench.extracted();
        assert_eq!(parts(&spec), (&EntrySelection::All, path.parent().unwrap().to_owned()));
        assert_eq!(spec.prompts, prompts, "{origin:?}");
    }
}

#[test]
fn a_folder_that_is_relative_to_nobody_knows_what_is_refused() {
    let mut bench = Bench::new();
    let document = bench.open(&fixture("plain.zip"));
    bench.request(document, vec![(PARAM_DESTINATION, ParamValue::Directory("out".into()))], RequestOrigin::Automation);
    let (reason, message) = bench.refusal();
    assert_eq!(reason, OperationRefusalReason::BadArgument { param: PARAM_DESTINATION });
    assert!(message.contains("“out”") && message.contains("whole path"), "{message}");
    assert_eq!(bench.extractions(), []);
}

/// 0010 D7.3: beside it nothing can be made. Asking still works, with nowhere to begin.
#[test]
fn beside_an_archive_that_was_shared_alone_nothing_is_extracted() {
    let mut bench = Bench::new();
    let document = bench.open(&fixture("plain.zip"));
    bench.session.store.with(|store| store.inbox().post(Message::DocumentReach { document, reach: DocumentReach::SingleFileGrant }));
    assert!(bench.session.run_until(PATIENCE, |store, _| store.view().reach(document).is_some()));
    bench.select(document, 1);
    bench.invoke(ArchiverAction::ExtractHere, document);
    assert_eq!(bench.extractions(), []);
    // By its name alone: the folder is one that nobody has chosen, as `/run/user/1000/doc/1a2b3c` is.
    assert_eq!(bench.refusal().1, "Only “plain.zip” itself was shared with this app, and not the folder it is in. Choose where to extract to.");

    bench.invoke(ArchiverAction::ExtractTo, document);
    let (_, question) = bench.question().unwrap();
    assert!(matches!(&question, PromptQuestion::Gather { initial, .. } if initial.is_empty()), "{question:?}");
}

/// Each window by its own archive, and by what is selected in it.
#[test]
fn what_acts_on_a_selection_waits_for_one() {
    let mut bench = Bench::new();
    let (first, second) = (bench.open(&fixture("plain.zip")), bench.open(&fixture("dup.zip")));
    let refused = bench.open(&fixture("two-ends.zip"));
    bench.select(first, 1);
    let offered = |action: ArchiverAction| {
        bench.session.store.with(|store| [Some(first), Some(second), Some(refused), None].map(|document| store.view().is_available(action.id(), document)))
    };
    assert_eq!(offered(ArchiverAction::ExtractHere), [true, false, false, false]);
    assert_eq!(offered(ArchiverAction::ExtractTo), [true, false, false, false]);
    // 0040 item 8: of an archive that is refused nothing would come.
    assert_eq!(offered(ArchiverAction::ExtractAll), [true, true, false, false]);
    // Nor is there anything to look through.
    assert_eq!(offered(ArchiverAction::Find), [true, true, false, false]);

    bench.request(second, vec![(PARAM_ENTRIES, selected_in(&bench, second))], RequestOrigin::Automation);
    assert!(bench.refusal().1.starts_with("Nothing is selected in"));
}

/// 0040 item 8: only for an archive of which nothing could be read. One that is being read, and one that
/// somebody stopped, can be extracted, since the extraction reads it by itself; and a refusal is not for good.
#[test]
fn everything_can_be_extracted_unless_nothing_could_be_read() {
    let mut bench = Bench::new();
    let can_be = |bench: &Bench, document| bench.session.store.with(|store| store.view().is_available(ArchiverAction::ExtractAll.id(), Some(document)));

    // Before any turn has run, and so while it is read.
    let location = DocumentLocation::File(fixture("plain.zip"));
    bench.session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let (document, listing) = bench.session.store.with(|store| {
        let document = store.view().document_at(&location).unwrap();
        (document, store.view().listing(document).map(|listing| matches!(listing, DocumentListing::Underway { .. })))
    });
    assert_eq!((listing, can_be(&bench, document)), (Some(true), true));
    assert!(bench.session.store.with(|store| store.view().is_available(ArchiverAction::Find.id(), Some(document))), "what comes while it is searched is searched too");

    let disputed = bench.open(&fixture("two-ends.zip"));
    assert!(!can_be(&bench, disputed));
    let open_anyway = Intent::ActionInvoked { action: ArchiverAction::OpenAnyway.id(), context: ActionContext::of_document(disputed) };
    bench.session.store.dispatch(open_anyway);
    assert!(bench.session.run_until(PATIENCE, |store, _| matches!(store.view().listing(disputed), Some(DocumentListing::Complete))));
    assert!(can_be(&bench, disputed));
}

fn selected_in(bench: &Bench, document: DocumentId) -> ParamValue {
    ParamValue::Entries(JobWorkEntries::Selected(bench.session.store.with(|store| store.view().selection(document, ENTRIES)).unwrap()))
}

// ---- between the gesture and the host --------------------------------------------------

fn gated() -> (Bench, Sender<()>) {
    let (open, gate) = channel();
    let host = NotingJobHost { gate: Mutex::new(Some(gate)), ..NotingJobHost::new() };
    (Bench::with(host, OpenDispositionPolicy::STANDARD), open)
}

/// 0027: whoever closes the window still wants the files. And whoever cancels before a host has
/// heard of the job is not forgotten.
#[test]
fn an_extraction_outlives_its_window_and_can_be_cancelled_before_it_begins() {
    let (mut bench, open_gate) = gated();
    let document = bench.open(&fixture("plain.zip"));
    // The first holds up the thread that prepares the second.
    bench.request(document, vec![], RequestOrigin::Automation);
    bench.request(document, vec![], RequestOrigin::Automation);
    let [first, second] = bench.extractions()[..] else { panic!() };
    bench.intent(Intent::CloseRequested { documents: vec![document] });
    let pending = |bench: &Bench, job| bench.session.store.with(|store| store.view().job(job).unwrap().control_pending);
    assert_eq!((pending(&bench, first), pending(&bench, second)), (None, None));
    assert_eq!(bench.session.store.with(|store| store.view().jobs_that_outlive_windows().count()), 2);

    bench.intent(Intent::JobControlRequested { job: second, control: JobControl::Cancel });
    open_gate.send(()).unwrap();
    assert_eq!(bench.wait_for_end(first), StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE });
    let end = bench.wait_for_end(second);
    assert!(matches!(end, StoreJobEnding::Cancelled { .. }), "{end:?}");
    assert_eq!(bench.host.noted.lock().unwrap().len(), 1, "the host never heard of it");
}

/// Whatever a job is told reaches it, in the order said: also what is said while its specification is being
/// made, when there is no host yet to say it to.
#[test]
fn a_job_hears_what_it_is_told_before_it_begins_and_after() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (hears, began) = (Arc::clone(&heard), std::time::Instant::now());
    let extracts = InProcessJobHost::running(move |_, link| {
        let question = JobPromptQuestion::Password { for_entry: None, attempt: 1 };
        link.emit(JobEvent::PromptRaised(JobPrompt { id: JobPromptId(1), question }));
        while began.elapsed() < PATIENCE {
            let Some(command) = link.poll() else { std::thread::sleep(Duration::from_millis(1)); continue };
            hears.lock().unwrap().push(command.clone());
            if command == JobCommand::Cancel {
                break;
            }
        }
        ArchiveJobOutcome::cancelled(Default::default(), vec![], vec![], found_nothing())
    });
    let (open_gate, gate) = channel();
    let mut bench = Bench::with(NotingJobHost { extracts, gate: Mutex::new(Some(gate)), ..NotingJobHost::new() }, OpenDispositionPolicy::STANDARD);
    let document = bench.open(&fixture("plain.zip"));
    bench.request(document, vec![], RequestOrigin::FileManager);
    let [job] = bench.extractions()[..] else { panic!() };
    let tell = |bench: &Bench, control| bench.intent(Intent::JobControlRequested { job, control });

    tell(&bench, JobControl::Pause);
    open_gate.send(()).unwrap();
    assert!(bench.session.run_until(PATIENCE, |store, _| store.view().prompts().next().is_some()));
    tell(&bench, JobControl::Resume);
    let (prompt, _) = bench.question().unwrap();
    bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Dismissed });
    tell(&bench, JobControl::Cancel);
    assert!(matches!(bench.wait_for_end(job), StoreJobEnding::Cancelled { .. }));
    let answer = JobCommand::Answer { prompt: JobPromptId(1), answer: JobPromptAnswer::Dismissed };
    assert_eq!(*heard.lock().unwrap(), [JobCommand::Pause, JobCommand::Resume, answer, JobCommand::Cancel]);
}

/// The store waits for the end of every job, and a window for as long.
#[test]
fn a_job_that_could_not_be_prepared_ends_all_the_same() {
    let mut bench = Bench::with(NotingJobHost { panics: true, ..NotingJobHost::new() }, OpenDispositionPolicy::STANDARD);
    let document = bench.open(&fixture("plain.zip"));
    bench.select(document, 1);
    bench.invoke(ArchiverAction::ExtractHere, document);
    bench.request(document, vec![], RequestOrigin::Automation);
    // By the thread of its own, and by the one that prepares the rest.
    for job in bench.extractions() {
        let StoreJobEnding::Failed(failure) = bench.wait_for_end(job) else { panic!("it was never started") };
        // It accuses no helper program and no backend, which were never reached (0032 item 23).
        assert_eq!(failure.what, "The job could not be prepared: something went wrong in the app while it did so.");
    }
    assert_eq!(bench.extractions().len(), 2);
    // And that thread goes on.
    bench.open(&fixture("dup.zip"));
}

/// Until the last entry is there and sealed, a list can be looked at and not acted on.
#[test]
fn nothing_is_extracted_by_a_list_that_has_not_ended() {
    let mut bench = Bench::new();
    let document = bench.open(&fixture("plain.zip"));
    bench.select(document, 1);
    let selected = selected_in(&bench, document);
    assert!(bench.session.store.with(|store| store.view().get(ENTRIES_ARE_SELECTED, Some(document))));

    // The same document, given up and read anew. Its first turn has not come yet.
    let closed = Intent::CloseRequested { documents: vec![document] };
    bench.intent(closed);
    bench.intent(from_the_file_manager(&fixture("plain.zip")));
    let again = bench.session.store.with(|store| store.view().documents().next()).unwrap();
    bench.request(again, vec![(PARAM_ENTRIES, selected)], RequestOrigin::Automation);
    let (reason, message) = bench.refusal();
    assert_eq!(reason, OperationRefusalReason::NotNow);
    assert_eq!(message, "“plain.zip” is still being read. Wait until all of its files are listed, or extract everything.");
    assert_eq!(bench.extractions(), []);
}

// ---- the whole way -----------------------------------------------------------------------

#[test]
fn files_come_of_it() {
    let directory = std::env::temp_dir().join(format!("diogenes-extract-whole-way-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::copy(fixture("plain.zip"), directory.join("a.zip")).unwrap();
    let mut session = HeadlessSession::start(|_| {});
    let location = DocumentLocation::File(directory.join("a.zip"));
    session.store.dispatch(Intent::OpenRequested { locations: vec![location.clone()], origin: RequestOrigin::FileManager, beside: None });
    let document = session.store.with(|store| store.view().document_at(&location)).unwrap();
    assert!(session.run_until(PATIENCE, |store, shown| is_listed(store, shown, document)));
    let generation = session.store.with(|store| store.view().snapshot(document, ENTRIES).unwrap().generation());
    let edit = SelectionEdit::ReplaceAll([(None, [SnapshotRow::new(0)..SnapshotRow::new(3)].into_iter().collect())].into());
    session.store.dispatch(Intent::SelectionEdited { document, collection: ENTRIES, generation, edit });
    session.store.dispatch(Intent::ActionInvoked { action: ArchiverAction::ExtractHere.id(), context: ActionContext::of_document(document) });

    let ending = |store: &diogenes_store::Store| store.view().jobs().last().unwrap().1.ending.clone();
    assert!(session.run_until(PATIENCE, |store, _| ending(store).is_some()));
    let ending = session.store.with(ending);
    let sizes = ["deflated.txt", "folder/stored.txt"].map(|name| std::fs::metadata(directory.join(name)).map(|file| file.len()).ok());
    let there = std::fs::read_dir(&directory).unwrap().count();
    std::fs::remove_dir_all(&directory).unwrap();
    assert_eq!(ending, Some(StoreJobEnding::Completed { entries_left_out: 0, account: JobAccountCounts::NONE }));
    assert_eq!((sizes, there), ([Some(9), Some(7)], 3), "and no staging is left");
}
