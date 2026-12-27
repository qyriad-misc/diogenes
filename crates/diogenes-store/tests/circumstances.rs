//! What the store says is true of a job, and why a list shows nothing (0054): each row of the tables in sections 2 and 3.

mod common;

use common::{Bench, extract_job, started};
use diogenes_store::job::{JobControl, JobId, JobPromptId, JobPromptRoute, JobState, JobTotal};
use diogenes_store::testing::{JobSituation, job_cancelled, job_completed, job_is, job_takes_back};
use diogenes_store::RequestOrigin;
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
