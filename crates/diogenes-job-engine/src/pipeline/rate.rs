//! How fast a job is, smoothed so that a number can be read.

use std::time::{Duration, Instant};

/// How much of the past counts: a sample this old weighs a third of a new one. Long
/// enough that small files between large ones do not make the number jump, short
/// enough that a disk that slows down shows. No ruling fixes it.
const MEMORY: Duration = Duration::from_secs(3);

/// Before that there is not enough to go on.
const FIRST_AFTER: Duration = Duration::from_secs(1);

/// The bytes per second of [`JobProgressSnapshot`](diogenes_job_model::JobProgressSnapshot).
#[derive(Debug, Default)]
pub(crate) struct JobRate {
    last: Option<(Instant, u64)>,
    /// Exponentially weighted, and how long it has been gathered.
    average: f64,
    gathered: Duration,
}

impl JobRate {
    /// `done` bytes, in all, at `now`.
    pub(crate) fn sample(&mut self, done: u64, now: Instant) {
        if let Some((then, before)) = self.last {
            let passed = now.saturating_duration_since(then);
            if passed.is_zero() {
                return;
            }
            let speed = done.saturating_sub(before) as f64 / passed.as_secs_f64();
            self.gathered += passed;
            // At first the plain mean, or the start would count for `MEMORY`.
            let weight = (passed.as_secs_f64() / self.gathered.as_secs_f64()).max(1.0 - (-passed.as_secs_f64() / MEMORY.as_secs_f64()).exp());
            self.average += weight * (speed - self.average);
        }
        self.last = Some((now, done));
    }

    /// Begins anew: the job stood still, and not because it is slow.
    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }

    /// `None` until there is enough to go on, and for a job that moves no payload.
    pub(crate) fn per_second(&self) -> Option<u64> {
        (self.gathered >= FIRST_AFTER && self.last.is_some_and(|(_, done)| done > 0)).then_some(self.average as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(speeds: &[u64]) -> JobRate {
        let (mut rate, mut done, start) = (JobRate::default(), 0, Instant::now());
        rate.sample(0, start);
        for (tick, speed) in (1..).zip(speeds) {
            done += speed / 10;
            rate.sample(done, start + Duration::from_millis(100) * tick);
        }
        rate
    }

    #[test]
    fn a_steady_job_has_its_speed_once_a_second_has_passed() {
        assert_eq!(after(&[1000; 9]).per_second(), None);
        let settled = after(&[1000; 11]).per_second().unwrap();
        assert!((999..=1000).contains(&settled), "{settled}");
        assert_eq!(after(&[0; 20]).per_second(), None);
    }

    #[test]
    fn a_change_shows_within_seconds_and_not_at_once() {
        let slower = |ticks| after(&[vec![1000; 50], vec![100; ticks]].concat()).per_second().unwrap();
        assert!(slower(2) > 900, "{}", slower(2));
        assert!((100..160).contains(&slower(90)), "{}", slower(90));
    }
}
