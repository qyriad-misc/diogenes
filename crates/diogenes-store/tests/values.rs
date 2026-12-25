//! Values as cells, observables and arguments of wording hold them (0015 D4).

use diogenes_store::{PhraseArguments, StoredCellValue};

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
