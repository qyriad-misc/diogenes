//! Values as cells, observables and arguments of wording hold them (0015 D4).

use diogenes_store::{PhraseArguments, SharePercent, ShareReading, StoredCellValue};

/// An observable that goes from absent to known has changed, and one that is absent twice has not.
#[test]
fn what_is_absent_equals_only_what_is_absent() {
    let nothing_of_nothing = StoredCellValue::Ratio { part: 3, whole: 0 };
    assert_eq!(StoredCellValue::Absent, nothing_of_nothing, "a part of nothing says nothing");
    for present in [StoredCellValue::Flag(false), StoredCellValue::ByteCount(0), StoredCellValue::Text(String::new()), StoredCellValue::Ratio { part: 0, whole: 1 }] {
        assert_ne!(present, StoredCellValue::Absent, "{present:?}");
        assert_ne!(StoredCellValue::Absent, present, "{present:?}");
        assert_eq!(present, present.clone());
    }
    assert_ne!(StoredCellValue::Count(1), StoredCellValue::ByteCount(1), "of two types");
}

#[test]
fn an_argument_is_found_by_its_name_and_the_last_one_said_counts() {
    let text = |text: &str| StoredCellValue::Text(text.to_owned());
    let arguments = PhraseArguments::NONE.with("archive", text("a.zip")).with("count", StoredCellValue::Count(2)).with("archive", text("b.zip"));
    assert_eq!(arguments.get("archive"), Some(&text("b.zip")));
    assert_eq!(arguments.get("count"), Some(&StoredCellValue::Count(2)));
    assert_eq!(arguments.get("folder"), None);
    assert_eq!(arguments, PhraseArguments::NONE.with("count", StoredCellValue::Count(2)).with("archive", text("b.zip")));
}

/// As a realiser would, in no locale.
fn read(part: u64, whole: u64) -> String {
    let Some(reading) = ShareReading::of(part, whole) else { return String::new() };
    let (sign, percent) = reading.sign_and_percent();
    let (number, decimals) = percent.number_and_decimals();
    format!("{sign}{number:.*}%", usize::from(decimals))
}

/// 0055 section 2, the table, and each edge from both of its sides.
#[test]
fn a_share_never_reads_as_an_end_that_it_has_not_reached() {
    let as_ruled = [
        ((0, 5), "0%"),
        ((5, 5), "100%"),
        // 1.3 of 288.0 MiB.
        ((13, 2880), "0.5%"),
        ((4, 10_000), "<0.1%"),
        ((1, 3), "33%"),
        ((994, 1000), "99%"),
        ((996, 1000), "99.6%"),
        ((9996, 10_000), ">99.9%"),
        ((1_000_012, 1_000_000), ">100%"),
        ((1004, 1000), "100.4%"),
        ((1006, 1000), "101%"),
        ((5, 0), ""),
    ];
    let at_the_edges = [
        ((0, 0), ""),
        ((0, u64::MAX), "0%"),
        ((1, u64::MAX), "<0.1%"),
        // 0.05 %.
        ((499, 1_000_000), "<0.1%"),
        ((500, 1_000_000), "0.1%"),
        // 0.5 %. Half of a per cent rounds to one, and is no end any more.
        ((4_999, 1_000_000), "0.5%"),
        ((5_000, 1_000_000), "1%"),
        ((10_000, 1_000_000), "1%"),
        // 99.5 %.
        ((994_999, 1_000_000), "99%"),
        ((995_000, 1_000_000), "99.5%"),
        // 99.95 %.
        ((999_499, 1_000_000), "99.9%"),
        ((999_500, 1_000_000), ">99.9%"),
        ((u64::MAX - 1, u64::MAX), ">99.9%"),
        ((u64::MAX, u64::MAX), "100%"),
        // Just over the whole, 100.05 % and 100.5 %.
        ((1_000_001, 1_000_000), ">100%"),
        ((1_000_499, 1_000_000), ">100%"),
        ((1_000_500, 1_000_000), "100.1%"),
        ((1_004_999, 1_000_000), "100.5%"),
        ((1_005_000, 1_000_000), "101%"),
        ((9_990_000, 1_000_000), "999%"),
    ];
    for ((part, whole), expected) in as_ruled.into_iter().chain(at_the_edges) {
        assert_eq!(read(part, whole), expected, "{part} of {whole}");
    }
    // A hundred times the largest there is.
    assert_eq!(ShareReading::of(u64::MAX, 1), Some(ShareReading::Is(SharePercent::Whole(u128::from(u64::MAX) * 100))));
}

/// Over every share with a whole up to 1500, and a part up to an eighth more: what is shown is true, and never goes down as the
/// share goes up.
#[test]
fn what_a_share_reads_as_is_true_and_goes_up_with_it() {
    // In thousandths of the share, twice, so that half a step is whole; and where a sign has it.
    let place = |reading: ShareReading| {
        let (sign, percent) = reading.sign_and_percent();
        let thousandths = match percent {
            SharePercent::Whole(percent) => percent * 10,
            SharePercent::Tenths(tenths) => tenths,
        };
        match sign {
            "<" => thousandths * 2 - 1,
            ">" => thousandths * 2 + 1,
            _ => thousandths * 2,
        }
    };
    for whole in 1..=1500_u64 {
        let mut before = 0;
        for part in 0..=whole + whole / 8 {
            let reading = ShareReading::of(part, whole).unwrap();
            let (part_of, whole_of) = (u128::from(part), u128::from(whole));
            assert_eq!(reading == ShareReading::Is(SharePercent::Whole(0)), part == 0, "{part} of {whole}");
            assert_eq!(reading == ShareReading::Is(SharePercent::Whole(100)), part == whole, "{part} of {whole}");
            let is_true = match reading {
                ShareReading::Is(SharePercent::Whole(percent)) => (part_of * 200).abs_diff(percent * whole_of * 2) <= whole_of,
                ShareReading::Is(SharePercent::Tenths(tenths)) => !matches!(tenths, 0 | 1000) && (part_of * 2000).abs_diff(tenths * whole_of * 2) <= whole_of,
                ShareReading::Below(SharePercent::Tenths(tenths)) => part_of * 1000 < tenths * whole_of,
                ShareReading::Above(SharePercent::Tenths(tenths)) => part_of * 1000 > tenths * whole_of,
                ShareReading::Below(SharePercent::Whole(percent)) => part_of * 100 < percent * whole_of,
                ShareReading::Above(SharePercent::Whole(percent)) => part_of * 100 > percent * whole_of,
            };
            assert!(is_true, "{part} of {whole} reads as {reading:?}");
            let now = place(reading);
            assert!(now >= before, "{part} of {whole} reads as {reading:?}, which is less than what a smaller part reads as");
            before = now;
        }
    }
}
