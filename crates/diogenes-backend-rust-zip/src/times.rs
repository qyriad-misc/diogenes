//! A zip's many ways of saying when.

use diogenes_archive_model::{ArchiveReported, EntryTimestamp, EntryTimestampPrecision, EntryTimestampZone};

use crate::fields::{split, u16_at, u64_at};
use crate::record::{ZipExtraFields, extra_id};

/// What an entry's extra fields say, finest first: NTFS's, then Info-ZIP's two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ZipExtraTimes {
    pub(crate) modified: ArchiveReported<EntryTimestamp>,
    pub(crate) accessed: ArchiveReported<EntryTimestamp>,
    pub(crate) created: ArchiveReported<EntryTimestamp>,
}

impl ZipExtraTimes {
    pub(crate) fn of(extra: ZipExtraFields<'_>) -> Self {
        let none = [ArchiveReported::NotStored; 3];
        let ntfs = extra.get(extra_id::NTFS).and_then(ntfs_times).map_or(none, |times| times.map(ntfs_time));
        let extended = extra.get(extra_id::EXTENDED_TIMESTAMP).map_or(none, extended_times);
        let old = extra.get(extra_id::UNIX_1).map_or(none, |mut field| {
            let accessed = unix_time(&mut field);
            [unix_time(&mut field), accessed, ArchiveReported::NotStored]
        });

        // In each: modified, accessed, created. A time that is there beats one
        // that is somewhere else, which beats none.
        let [modified, accessed, created] = [0, 1, 2].map(|index| {
            let said = [ntfs[index], extended[index], old[index]];
            let known = said.iter().find(|time| matches!(time, ArchiveReported::Reported(_)));
            *known.or(said.iter().find(|time| **time == ArchiveReported::NotReportedByBackend)).unwrap_or(&ArchiveReported::NotStored)
        });
        Self { modified, accessed, created }
    }
}

/// Info-ZIP's "UT" field: a byte that says which of the three the entry's own
/// header has, and in the directory only the first of them, as a rule. The
/// others are then there and not read.
fn extended_times(mut field: &[u8]) -> [ArchiveReported<EntryTimestamp>; 3] {
    let [present] = split::<1>(&mut field).unwrap_or_default();
    [1, 2, 4].map(|bit| match present & bit != 0 {
        false => ArchiveReported::NotStored,
        true if field.is_empty() => ArchiveReported::NotReportedByBackend,
        true => unix_time(&mut field),
    })
}

fn unix_time(field: &mut &[u8]) -> ArchiveReported<EntryTimestamp> {
    split::<4>(field).map_or(ArchiveReported::NotStored, |seconds| {
        ArchiveReported::Reported(EntryTimestamp {
            seconds: i32::from_le_bytes(seconds).into(),
            nanos: 0,
            precision: EntryTimestampPrecision::Second,
            zone: EntryTimestampZone::Utc,
        })
    })
}

/// The NTFS field: four bytes of nothing, then tagged values. Tag 1 is three
/// times: modified, accessed, created (4.5.5).
fn ntfs_times(field: &[u8]) -> Option<[u64; 3]> {
    let mut rest = field.get(4..)?;
    loop {
        let header = split::<4>(&mut rest)?;
        let (value, after) = rest.split_at_checked(u16_at(&header, 2).into())?;
        if u16_at(&header, 0) == 1 && value.len() >= 24 {
            return Some([0, 8, 16].map(|at| u64_at(value, at)));
        }
        rest = after;
    }
}

/// 100 ns steps since 1601. 0 is how NTFS itself says that there is none.
fn ntfs_time(ticks: u64) -> ArchiveReported<EntryTimestamp> {
    const TICKS_PER_SECOND: u64 = 10_000_000;
    const FROM_1601_TO_1970: i64 = 11_644_473_600;
    if ticks == 0 {
        return ArchiveReported::NotStored;
    }
    ArchiveReported::Reported(EntryTimestamp {
        seconds: (ticks / TICKS_PER_SECOND) as i64 - FROM_1601_TO_1970,
        nanos: (ticks % TICKS_PER_SECOND) as u32 * 100,
        precision: EntryTimestampPrecision::HundredNanos,
        zone: EntryTimestampZone::Utc,
    })
}

/// The time every entry has room for (4.4.6): a clock on some wall, in steps of
/// two seconds, from 1980. `None` if it is not a time, as when a writer that had
/// none put zeros: there is no month 0.
pub(crate) fn dos_time(date: u16, time: u16) -> Option<EntryTimestamp> {
    let (year, month, day) = (1980 + i64::from(date >> 9), i64::from(date >> 5 & 0xf), i64::from(date & 0x1f));
    let (hour, minute, second) = (i64::from(time >> 11), i64::from(time >> 5 & 0x3f), i64::from(time & 0x1f) * 2);

    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 if is_leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=days_in_month).contains(&day) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }

    // <https://howardhinnant.github.io/date_algorithms.html#days_from_civil>,
    // for years after 0: the year begins in March, so that a leap day ends it.
    let year = if month <= 2 { year - 1 } else { year };
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = year * 365 + year / 4 - year / 100 + year / 400 + day_of_year - 719_468;
    Some(EntryTimestamp {
        seconds: days * 86_400 + hour * 3600 + minute * 60 + second,
        nanos: 0,
        precision: EntryTimestampPrecision::TwoSeconds,
        zone: EntryTimestampZone::LocalUnspecified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dos(year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16) -> Option<i64> {
        dos_time((year - 1980) << 9 | month << 5 | day, hour << 11 | minute << 5 | (second / 2)).map(|time| time.seconds)
    }

    /// Against `date -u -d … +%s`.
    #[test]
    fn a_dos_time_is_read_as_a_calendar_does() {
        assert_eq!(dos(1980, 1, 1, 0, 0, 0), Some(315_532_800));
        assert_eq!(dos(2000, 2, 29, 23, 59, 58), Some(951_868_798));
        assert_eq!(dos(2026, 12, 25, 12, 34, 56), Some(1_798_202_096));
        assert_eq!(dos(2107, 12, 31, 0, 0, 0), Some(4_354_732_800));
    }

    #[test]
    fn what_is_not_a_time_is_none() {
        for (year, month, day, hour, minute, second) in
            [(1980, 0, 0, 0, 0, 0), (2026, 13, 1, 0, 0, 0), (2026, 2, 29, 0, 0, 0), (2026, 4, 31, 0, 0, 0), (2100, 2, 29, 0, 0, 0), (2026, 1, 1, 24, 0, 0), (2026, 1, 1, 0, 60, 0), (2026, 1, 1, 0, 0, 60)]
        {
            assert_eq!(dos(year, month, day, hour, minute, second), None, "{year}-{month}-{day} {hour}:{minute}:{second}");
        }
    }
}
