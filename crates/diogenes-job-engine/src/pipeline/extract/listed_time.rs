//! When an entry was modified, for a person who compares it with a file on this disk.

use diogenes_archive_model::{EntryTimestamp, EntryTimestampZone};
use diogenes_job_model::JobTimestamp;
use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};

/// As the list shows it: a time without a zone, which is what nearly every zip has, is read
/// in this machine's. That is `archiver-core`'s `LocalWallClock` for a list, and the two
/// have to agree, or one entry has two dates.
///
/// Reads the zone from the disk the first time. If that fails the time is read as UTC, as
/// there, where it is also said.
pub(super) fn instant_of(listed: EntryTimestamp) -> JobTimestamp {
    let seconds = match listed.zone {
        EntryTimestampZone::Utc => listed.seconds,
        EntryTimestampZone::LocalUnspecified => in_zone(listed.seconds, &TimeZone::try_system().unwrap_or(TimeZone::UTC)),
    };
    JobTimestamp { seconds, nanos: listed.nanos }
}

/// Beyond the years that a calendar has, where a zone means nothing, it stays as it is.
fn in_zone(seconds: i64, zone: &TimeZone) -> i64 {
    Timestamp::from_second(seconds)
        .and_then(|as_if_utc| zone.to_timestamp(Offset::UTC.to_datetime(as_if_utc)))
        .map_or(seconds, |instant| instant.as_second())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same hours as in `archiver-core`'s test, two that are no ordinary ones among them.
    #[test]
    fn a_time_without_a_zone_is_the_one_that_the_list_shows() {
        let new_york = TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
        let seconds = |time: &str| time.parse::<Timestamp>().unwrap().as_second();
        for (stored, meant) in [
            ("2026-01-15T14:30:00Z", "2026-01-15T14:30:00-05:00"),
            ("2026-07-15T14:30:00Z", "2026-07-15T14:30:00-04:00"),
            ("2026-03-08T02:30:00Z", "2026-03-08T02:30:00-05:00"),
            ("2026-11-01T01:30:00Z", "2026-11-01T01:30:00-04:00"),
        ] {
            assert_eq!(in_zone(seconds(stored), &new_york), seconds(meant), "{stored}");
        }
        assert_eq!(in_zone(i64::MAX, &new_york), i64::MAX);
    }
}
