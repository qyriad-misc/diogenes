//! What a [`JobStageContext`] passes on to the engine, and when.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use diogenes_archive::{JobCancelled, JobChildToken, JobStageContext, JobStageControl, JobStageCounters, JobSyscallToken};
use diogenes_job_model::{JobItemLabel, JobPromptAnswer, JobPromptQuestion, JobSyscall, JobSyscallSite, JobWireOsString, JobWirePath};
use diogenes_job_proto::JobDiagnostic;

/// Writes down what it is told, in order.
#[derive(Debug, Default)]
struct RecordingControl {
    said: Mutex<Vec<String>>,
    tokens: AtomicU64,
}

impl RecordingControl {
    fn say(&self, what: String) {
        self.said.lock().unwrap().push(what);
    }
}

impl JobStageControl for RecordingControl {
    fn checkpoint(&self) -> Result<(), JobCancelled> {
        self.say("checkpoint".to_owned());
        Err(JobCancelled)
    }

    fn entering(&self, site: JobSyscallSite) -> JobSyscallToken {
        let token = self.tokens.fetch_add(1, Ordering::Relaxed);
        self.say(format!("entering {token}: {:?} {}", site.call, site.path.os.to_string_lossy()));
        JobSyscallToken(token)
    }

    fn left(&self, token: JobSyscallToken) {
        self.say(format!("left {}", token.0));
    }

    fn ask(&self, _question: JobPromptQuestion) -> Result<JobPromptAnswer, JobCancelled> {
        self.say("ask".to_owned());
        Err(JobCancelled)
    }

    fn note(&self, diagnostic: JobDiagnostic) {
        self.say(format!("note {diagnostic:?}"));
    }

    fn child_started(&self, pid: u32) -> JobChildToken {
        let token = self.tokens.fetch_add(1, Ordering::Relaxed);
        self.say(format!("child {pid} is {token}"));
        JobChildToken(token)
    }

    fn child_reaped(&self, token: JobChildToken) {
        self.say(format!("reaped {}", token.0));
    }
}

fn site(call: JobSyscall, path: &str) -> JobSyscallSite {
    JobSyscallSite { call, path: JobWirePath { os: JobWireOsString::Unix(path.as_bytes().to_vec()), access_grant: None } }
}

fn password_question() -> JobPromptQuestion {
    JobPromptQuestion::Password { for_entry: Some(JobItemLabel("a.txt".to_owned())), attempt: 1 }
}

#[test]
fn guards_say_when_a_call_returned_and_a_child_was_reaped() {
    let control = Arc::new(RecordingControl::default());
    let cx = JobStageContext::new(Arc::default(), control.clone());

    {
        let _outer = cx.entering(site(JobSyscall::Open, "/mnt/nas/a"));
        let _inner = cx.entering(site(JobSyscall::Read, "/mnt/nas/a"));
    }
    let child = cx.register_child(4242);
    drop(child);

    assert_eq!(
        *control.said.lock().unwrap(),
        ["entering 0: Open /mnt/nas/a", "entering 1: Read /mnt/nas/a", "left 1", "left 0", "child 4242 is 2", "reaped 2"]
    );
}

#[test]
fn a_guard_is_left_also_when_the_call_panics() {
    let control = Arc::new(RecordingControl::default());
    let cx = JobStageContext::new(Arc::default(), control.clone());

    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _inside = cx.entering(site(JobSyscall::Read, "/a"));
        panic!("inside a call");
    }));

    assert!(unwound.is_err());
    assert_eq!(*control.said.lock().unwrap(), ["entering 0: Read /a", "left 0"]);
}

#[test]
fn a_cancel_reaches_the_stage_through_checkpoint_and_ask() {
    let cx = JobStageContext::new(Arc::default(), Arc::new(RecordingControl::default()));
    assert_eq!(cx.checkpoint(), Err(JobCancelled));
    assert_eq!(cx.ask(password_question()), Err(JobCancelled));
}

/// 0012 C2: counting is atomics and no dyn call, from any thread.
#[test]
fn counting_goes_to_the_shared_counters_and_not_through_the_control() {
    let counters = Arc::new(JobStageCounters::default());
    let control = Arc::new(RecordingControl::default());
    let cx = JobStageContext::new(counters.clone(), control.clone());

    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..1000 {
                    cx.add_bytes(3);
                    cx.add_entry();
                }
            });
        }
    });

    assert_eq!(counters.bytes.load(Ordering::Relaxed), 12_000);
    assert_eq!(counters.entries.load(Ordering::Relaxed), 4_000);
    assert!(control.said.lock().unwrap().is_empty());
}

#[test]
fn a_detached_context_never_cancels_and_dismisses_every_question() {
    let cx = JobStageContext::detached();
    assert_eq!(cx.checkpoint(), Ok(()));
    assert_eq!(cx.ask(password_question()), Ok(JobPromptAnswer::Dismissed));
    drop(cx.entering(site(JobSyscall::Read, "/a")));
    drop(cx.register_child(1));
    cx.note(JobDiagnostic::GuaranteeDegraded { because: "nobody hears this".to_owned() });
}
