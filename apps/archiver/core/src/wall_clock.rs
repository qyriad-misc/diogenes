//! What a time without a zone means on this machine.

use std::sync::OnceLock;

use archiver_definition::ARCHIVER;
use diogenes_store::ArchiveWallClock;
use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};

/// Reads an archive's zone-less times in this machine's time zone, as the file
/// managers do.
///
/// The zone is looked up when the first such time comes, which is on a derivation
/// thread, because it is read from the disk; and once, so a machine that travels is
/// believed to be where it was until the app is started again.
///
/// If the zone cannot be found out the times are read as UTC, and one line on the
/// standard error stream says so. There is nobody else to tell: a clock knows no
/// document, and a time is asked for in the middle of an entry.
#[derive(Debug, Default)]
pub struct LocalWallClock {
    zone: OnceLock<TimeZone>,
}

impl LocalWallClock {
    /// This machine's.
    pub fn new() -> Self {
        Self::default()
    }

    /// A machine's in this zone, for whoever knows better, and for tests.
    pub fn in_zone(zone: TimeZone) -> Self {
        Self { zone: zone.into() }
    }

    fn zone(&self) -> &TimeZone {
        self.zone.get_or_init(|| {
            TimeZone::try_system().unwrap_or_else(|error| {
                eprintln!(
                    "{}: this machine's time zone could not be found out ({error}), so times that an archive gives without one are \
                     read as UTC. Setting TZ, for example to Europe/Berlin, puts them right.",
                    ARCHIVER.component
                );
                TimeZone::UTC
            })
        })
    }
}

impl ArchiveWallClock for LocalWallClock {
    /// Where clocks are put forward, a time that never was is read as if they had not
    /// been; where they are put back, one that was twice is the first.
    fn instant_of(&self, seconds: i64) -> i64 {
        // Only beyond the year 9999 or before -9999 does either fail, and there a zone
        // means nothing.
        Timestamp::from_second(seconds)
            .and_then(|as_if_utc| self.zone().to_timestamp(Offset::UTC.to_datetime(as_if_utc)))
            .map_or(seconds, |instant| instant.as_second())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// New York's rule, written out, so that the test needs no zone data.
    fn new_york() -> LocalWallClock {
        LocalWallClock::in_zone(TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap())
    }

    fn seconds(text: &str) -> i64 {
        text.parse::<Timestamp>().unwrap().as_second()
    }

    #[test]
    fn a_time_is_read_as_a_clock_on_this_wall_showed_it() {
        let clock = new_york();
        assert_eq!(clock.instant_of(seconds("2026-01-15T14:30:00Z")), seconds("2026-01-15T14:30:00-05:00"));
        assert_eq!(clock.instant_of(seconds("2026-07-15T14:30:00Z")), seconds("2026-07-15T14:30:00-04:00"), "in summer");
    }

    #[test]
    fn an_hour_that_never_was_and_one_that_was_twice() {
        let clock = new_york();
        assert_eq!(clock.instant_of(seconds("2026-03-08T02:30:00Z")), seconds("2026-03-08T02:30:00-05:00"));
        assert_eq!(clock.instant_of(seconds("2026-11-01T01:30:00Z")), seconds("2026-11-01T01:30:00-04:00"));
    }

    #[test]
    fn a_time_beyond_any_calendar_stays_as_it_is() {
        assert_eq!(new_york().instant_of(i64::MAX), i64::MAX);
    }
}
