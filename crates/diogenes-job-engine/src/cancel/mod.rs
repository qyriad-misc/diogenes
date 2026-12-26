//! The engine's rungs of the cancel ladder (0008 §3).
//!
//! 1. The token: `checkpoint` answers `Err`. Children end. Nearly always enough,
//!    within a chunk or an entry.
//! 2. Halfway through `cancel_grace`, Windows only: a system call that was already
//!    under way when the job was cancelled is interrupted
//!    ([`SyscallInterrupter`]).
//! 3. At `cancel_grace`: whoever has still not come back is given up on, by name.
//!
//! **A job that is cleaning up** has done as it was told, and what is left to do can take
//! minutes. From then on `cancel_grace` is how long nothing may be heard of it: each call
//! that is begun or comes back starts it anew, and only a device that has stopped answering
//! is given up on (0036 §5). None of its calls is interrupted.
//!
//! Rungs 4 and 5, ending the process and removing what it staged, are the host's
//! (roadmap package M2.A). The engine only has to return without waiting for
//! anybody, and does.
//!
//! What is here decides and acts; who is stuck where is known by
//! `pipeline::threads`, and the control thread climbs.

mod children;
mod interrupt;

use std::time::{Duration, Instant};

pub(crate) use children::JobChildren;
pub(crate) use interrupt::SyscallInterrupter;

/// Where a job that is ending stands on the ladder.
///
/// It is climbed by a job that is cancelled, and by one that fails while some of
/// its threads are still at work: they too get `cancel_grace`, and no more, to
/// come back.
///
/// It is for threads that work on. When they have come back and the job cleans up, it is
/// [`gives_up_on_silence`](Self::gives_up_on_silence) that counts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct JobCancelLadder {
    since: Instant,
    grace: Duration,
    interrupted: bool,
}

/// What it is time for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JobCancelRung {
    /// Waiting for the token to be noticed.
    Wait,
    /// Answered once: a call that is interrupted twice may be another call.
    Interrupt,
    GiveUp,
}

impl JobCancelLadder {
    pub(crate) fn from_now(grace: Duration) -> Self {
        Self { since: Instant::now(), grace, interrupted: false }
    }

    pub(crate) fn elapsed(&self) -> Duration {
        self.since.elapsed()
    }

    /// For a job that is cleaning up, of which nothing was heard for that long. If it had
    /// been silent before anybody told it to stop, it has its time from then.
    pub(crate) fn gives_up_on_silence(&self, silent_for: Duration) -> bool {
        silent_for.min(self.elapsed()) >= self.grace
    }

    pub(crate) fn rung(&mut self) -> JobCancelRung {
        self.rung_after(self.elapsed())
    }

    fn rung_after(&mut self, elapsed: Duration) -> JobCancelRung {
        if elapsed >= self.grace {
            JobCancelRung::GiveUp
        } else if !self.interrupted && elapsed >= self.grace / 2 {
            self.interrupted = true;
            JobCancelRung::Interrupt
        } else {
            JobCancelRung::Wait
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ladder_is_climbed_in_order_and_interrupts_once() {
        let mut ladder = JobCancelLadder::from_now(Duration::from_secs(3));
        let rungs = [0, 1499, 1500, 1600, 2999, 3000].map(|millis| ladder.rung_after(Duration::from_millis(millis)));
        use JobCancelRung::*;
        assert_eq!(rungs, [Wait, Wait, Interrupt, Wait, Wait, GiveUp]);
    }

    #[test]
    fn a_job_that_is_cleaning_up_is_given_up_on_for_its_silence_alone() {
        let mut ladder = JobCancelLadder::from_now(Duration::ZERO);
        assert!(ladder.gives_up_on_silence(Duration::ZERO));
        ladder.grace = Duration::from_secs(3);
        assert!(!ladder.gives_up_on_silence(Duration::from_secs(60)), "it was silent before it was told, and has its time from then");
        ladder.since = Instant::now().checked_sub(Duration::from_secs(5)).expect("this machine has been up for five seconds");
        assert!(!ladder.gives_up_on_silence(Duration::from_millis(2999)), "however long ago it was told");
        assert!(ladder.gives_up_on_silence(Duration::from_secs(3)));
    }

    /// A control thread that was itself held up must not interrupt what it should
    /// have given up on.
    #[test]
    fn giving_up_does_not_wait_for_the_rung_before() {
        assert_eq!(JobCancelLadder::from_now(Duration::ZERO).rung_after(Duration::ZERO), JobCancelRung::GiveUp);
    }
}
