//! What the store says is true of a job, and why a list shows nothing (0054): each row of the tables in sections 2 and 3.

mod common;

use std::time::Duration;

use common::window::*;
use common::{Bench, extract_job, started};
use diogenes_store::job::{JobControl, JobId, JobPromptId, JobPromptRoute, JobState, JobTotal};
use diogenes_store::testing::{JobSituation, job_cancelled, job_completed, job_has_listed, job_is, job_takes_back, job_worker_died};
use diogenes_store::{DocumentListing, EntryId, RequestOrigin};
use diogenes_ui_model::EmptyListCase;
use diogenes_ui_model::JobCircumstance::{self, *};

fn extracting(bench: &mut Bench) -> JobId {
    bench.state.application.jobs_on_perform.push_back(extract_job(None, JobPromptRoute::Interactive));
    started(&bench.intent(common::rename(RequestOrigin::FileManager)))[0].0
}

/// The situation came about, and is not only written down.
#[test]
fn the_store_is_in_each_situation_that_it_was_brought_into() {
    let every = JobSituation::every();
    // Ten states with a control or none, the same with a question and without "cancel", and the one of a job that stops.
    assert_eq!(every.len(), 7 * (10 * 4 + 10 * 3 + 1));
    for situation in &every {
        let (app, job) = situation.brought_about();
        let view = app.store.view();
        let shown = view.job(job).unwrap();
        assert_eq!((&shown.state, &shown.progress, shown.control_pending, view.is_waiting_for_an_answer(job)), (&situation.state, &situation.progress, situation.control, situation.asks));
    }
}

/// The table of section 2, a row for each member.
#[test]
fn each_circumstance_holds_exactly_if_the_table_says_so() {
    for situation in JobSituation::every() {
        let JobSituation { state, progress, asks, control } = &situation;
        let (app, job) = situation.brought_about();
        let view = app.store.view();
        let now = view.job_circumstances(job).unwrap();
        for circumstance in JobCircumstance::ALL {
            let holds = match circumstance {
                CleaningUp => *state == JobState::CleaningUp,
                ToldToStop => *state == JobState::Cancelling || *control == Some(JobControl::Cancel),
                // Not by `AwaitingDecision`.
                AsksSomething => *asks,
                Queued => matches!(state, JobState::Queued { .. }),
                Stalled => matches!(state, JobState::Stalled { .. }),
                StandsStill => *control == Some(JobControl::Pause) || (matches!(state, JobState::Paused { .. }) && *control != Some(JobControl::Resume)),
                MakesFolders => progress.as_ref().is_some_and(|progress| progress.folders.done == 12),
                HasAmounts => progress.as_ref().is_some_and(|progress| progress.bytes.total != JobTotal::Known(0)),
            };
            assert_eq!(now.holds(*circumstance), holds, "{circumstance:?} in {situation:?}");
        }
    }
}

/// So that a table which says "never" of a member is not taken for one that is right.
#[test]
fn each_circumstance_holds_at_times_and_with_each_other_that_can() {
    let sets: Vec<_> = JobSituation::every().iter().map(JobSituation::brought_about).map(|(state, job)| state.store.view().job_circumstances(job).unwrap()).collect();
    for circumstance in JobCircumstance::ALL {
        assert!(sets.iter().any(|now| now.holds(*circumstance)) && sets.iter().any(|now| !now.holds(*circumstance)), "{circumstance:?}");
    }
    // One that was paused while it made folders, and then told to stop; and one that asks something meanwhile.
    assert!(sets.iter().any(|now| [ToldToStop, StandsStill, MakesFolders, HasAmounts].iter().all(|together| now.holds(*together))));
    assert!(sets.iter().any(|now| [AsksSomething, StandsStill, MakesFolders, HasAmounts].iter().all(|together| now.holds(*together))));
    // At work, and there is nothing to tell yet.
    assert!(sets.iter().any(|now| JobCircumstance::ALL.iter().all(|circumstance| !now.holds(*circumstance))));
}

#[test]
fn a_job_that_has_ended_or_never_was_has_none() {
    let mut bench = Bench::new(Default::default());
    let (first, second) = (extracting(&mut bench), extracting(&mut bench));
    assert!(bench.view().job_circumstances(first).is_some());
    bench.message(job_is(first, JobState::CleaningUp));
    bench.message(job_completed(first, 0));
    bench.message(job_cancelled(second));
    assert_eq!([first, second, JobId(u128::MAX)].map(|job| bench.view().job_circumstances(job)), [None; 3]);
}

/// The job waits until the question is gone, whatever its state says.
#[test]
fn a_question_that_is_withdrawn_is_asked_no_more() {
    let mut bench = Bench::new(Default::default());
    let job = extracting(&mut bench);
    let every = JobSituation::every();
    let asks = every.iter().find(|situation| situation.asks && matches!(situation.state, JobState::AwaitingDecision { .. })).unwrap();
    for input in asks.inputs(job) {
        bench.feed(input);
    }
    assert!(bench.view().job_circumstances(job).unwrap().holds(AsksSomething));
    bench.message(job_takes_back(job, JobPromptId(1)));
    assert!(!bench.view().job_circumstances(job).unwrap().holds(AsksSomething));
}

// ---- why a list shows nothing -----------------------------------------------------------------

/// How a listing has gone on after the entries that it has sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Listing {
    Underway,
    /// It says that there is one more than has come.
    CompleteBeforeTheLastRow,
    Complete,
    Stopped,
    Failed,
}

/// A window on an archive of these paths, of whose listing that much is known.
fn listed(paths: &[&str], went: Listing) -> Window {
    let mut window = Window::new(in_folders(), Duration::ZERO);
    if !paths.is_empty() {
        window.list(records(paths));
    }
    let (job, sent) = (window.job(), paths.len() as u64);
    let says = match went {
        Listing::Underway => None,
        Listing::CompleteBeforeTheLastRow => Some(job_has_listed(job, sent + 1)),
        Listing::Complete => Some(job_has_listed(job, sent)),
        Listing::Stopped => Some(job_cancelled(job)),
        Listing::Failed => Some(job_worker_died(job)),
    };
    if let Some(says) = says {
        window.store.inbox().post(says);
        let document = window.document;
        window.until("what the listing says", |view, _| !matches!(view.listing(document), Some(DocumentListing::Underway { .. })));
    }
    window
}

fn case_of(window: &Window, folder: Option<EntryId>) -> Option<EmptyListCase> {
    let shown = window.shown();
    window.store.with(|store| store.view().empty_list_case(window.document, &shown, folder))
}

/// The table of section 3, of lists at the top.
#[test]
fn why_there_are_no_rows_is_what_the_table_says() {
    for (went, searched, not_searched) in [
        (Listing::Complete, Some(EmptyListCase::NothingFound), Some(EmptyListCase::DocumentIsEmpty)),
        (Listing::CompleteBeforeTheLastRow, None, None),
        (Listing::Underway, None, None),
        (Listing::Stopped, Some(EmptyListCase::NothingFoundInWhatWasRead), Some(EmptyListCase::NotAllWasRead)),
        (Listing::Failed, Some(EmptyListCase::NothingFoundInWhatWasRead), Some(EmptyListCase::NotAllWasRead)),
    ] {
        assert_eq!(case_of(&listed(&[], went), None), not_searched, "nothing in it, {went:?}");
        let mut some = listed(&["readme.txt", "docs/"], went);
        assert_eq!(case_of(&some, None), None, "there are rows, {went:?}");
        some.filter("qqq");
        assert_eq!(case_of(&some, None), searched, "searched, {went:?}");
        some.filter("read");
        assert_eq!(case_of(&some, None), None, "found, {went:?}");
    }
}

/// And of a folder that is open.
#[test]
fn an_empty_folder_is_not_an_empty_document_and_not_a_search_that_found_nothing() {
    for (went, searched, not_searched) in [
        (Listing::Complete, Some(EmptyListCase::NothingFound), Some(EmptyListCase::FolderIsEmpty)),
        (Listing::CompleteBeforeTheLastRow, None, None),
        (Listing::Underway, None, None),
        (Listing::Stopped, Some(EmptyListCase::NothingFoundInWhatWasRead), Some(EmptyListCase::NotAllWasRead)),
        (Listing::Failed, Some(EmptyListCase::NothingFoundInWhatWasRead), Some(EmptyListCase::NotAllWasRead)),
    ] {
        let mut window = listed(&["readme.txt", "docs/"], went);
        let shown = window.shown();
        let docs = every_entry(&shown).into_iter().find(|entry| name(&shown, *entry) == "docs").unwrap();
        assert_eq!(case_of(&window, Some(docs)), not_searched, "{went:?}");
        // The filter hides the folder that is open, too: nothing is in it here.
        window.filter("readme");
        assert_eq!(case_of(&window, Some(docs)), searched, "{went:?}");
    }
}

/// An app that has its rows from elsewhere: nobody has asked for a listing.
#[test]
fn without_a_listing_only_a_search_can_find_nothing() {
    let mut bench = Bench::new(Default::default());
    let document = bench.open("/a.zip");
    assert_eq!(bench.view().listing(document), None);
    let mut elsewhere = listed(&["readme.txt"], Listing::Complete);
    let full = elsewhere.shown();
    elsewhere.filter("qqq");
    assert_eq!(bench.view().empty_list_case(document, &elsewhere.shown(), None), Some(EmptyListCase::NothingFound));
    assert_eq!(bench.view().empty_list_case(document, &full, None), None, "there are rows");
    let empty = listed(&[], Listing::Complete);
    assert_eq!(bench.view().empty_list_case(document, &empty.shown(), None), None, "whether more will come only the app knows");
}
