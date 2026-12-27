//! That what one job says costs the same however many others there are (0026 item 1). Alone in its
//! binary, as `one_gesture.rs` is, and of the same shape: no time is promised, only that nothing
//! goes through all of them.

mod common;

use std::time::{Duration, Instant};

use common::{Bench, extract_job, list_job, progress, rename, started};
use diogenes_job_model::{JobEnd, JobOutcome};
use diogenes_job_proto::JobEvent;
use diogenes_store::job::{JobControl, JobId, JobPrompt, JobPromptAnswer, JobPromptId, JobPromptQuestion, JobPromptRoute, JobState};
use diogenes_store::testing::RecordingApplication;
use diogenes_store::{Intent, JobWork, Message, PromptAnswer, RequestAttendance, RequestOrigin};

const FEW: usize = 500;
const ROUNDS: usize = 100;
const ROUTE: JobPromptRoute = JobPromptRoute::Interactive;

fn start(bench: &mut Bench, work: JobWork) -> JobId {
    bench.state.application.jobs_on_perform.push_back(work);
    started(&bench.intent(rename(RequestOrigin::FileManager)))[0].0
}

fn says(job: JobId, event: JobEvent) -> Message {
    Message::JobEvent { job, event }
}

fn asks(job: JobId, id: u64) -> Message {
    says(job, JobEvent::PromptRaised(JobPrompt { id: JobPromptId(id), question: JobPromptQuestion::Password { for_entry: None, attempt: 1 } }))
}

fn ended(job: JobId) -> Message {
    Message::JobEnded { job, end: JobEnd::Reported(JobOutcome::Cancelled { committed: Default::default(), abandoned: vec![], debris: vec![] }), archive: None }
}

/// Everything that one job can go through, for one of `many`, each of which waits for an answer
/// while somebody has asked to quit. They have no documents: of those every input restates all
/// (0025 item 2.2), which is measured in `many_documents.rs`.
fn each_of(many: usize) -> Duration {
    let mut bench = Bench::new(RecordingApplication::default());
    for _ in 0..many {
        let job = start(&mut bench, extract_job(None, ROUTE));
        bench.message(asks(job, 1));
    }
    bench.intent(Intent::QuitRequested { attendance: RequestAttendance::Attended });

    let mut took = Duration::ZERO;
    for nth in 0..ROUNDS {
        let began = Instant::now();
        let document = bench.open(&format!("/{nth}.zip"));
        let (job, listing) = (start(&mut bench, extract_job(Some(document), ROUTE)), start(&mut bench, list_job(Some(document), ROUTE)));
        bench.message(says(job, JobEvent::StateChanged(JobState::Running)));
        bench.message(Message::JobProgressed { job, progress: progress(1) });
        bench.message(asks(job, 1));
        took += began.elapsed();
        // Which prompt it is, is found by going through all of them, and that is the test's doing.
        let (prompt, _) = bench.view().prompts().last().unwrap();

        let began = Instant::now();
        bench.intent(Intent::PromptAnswered { prompt, answer: PromptAnswer::Job(JobPromptAnswer::Dismissed) });
        bench.message(asks(job, 2));
        bench.message(asks(listing, 1));
        bench.intent(Intent::CloseRequested { documents: vec![document] });
        bench.intent(Intent::JobControlRequested { job, control: JobControl::Cancel });
        bench.message(ended(job));
        bench.message(ended(listing));
        took += began.elapsed();
    }
    took / ROUNDS as u32
}

#[test]
fn what_one_job_says_costs_the_same_however_many_there_are() {
    // The quickest of some: whatever else the machine does only ever adds to one.
    let quickest = |many| (0..5).map(|_| each_of(many)).min().unwrap_or_default();
    let (of_few, of_many) = (quickest(FEW), quickest(16 * FEW));
    println!("one job among {FEW} took {of_few:?}, and one among {} took {of_many:?}", 16 * FEW);
    assert!(of_many < 4 * of_few, "one job among {FEW} took {of_few:?} and one among {} took {of_many:?}: something goes through all of them", 16 * FEW);
}
