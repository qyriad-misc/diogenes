//! `decode_entry_name` and `classify_entry_companion`, as tables (0007 D6;
//! 0014 items 3 and 7).

use diogenes_archive_model::{
    ArchiveReported, EntryCompanionRole, EntryNameDeclaration, EntryNameDecoding, EntryNameDecodingBasis as Basis, EntryNameEncoding,
    EntryNameEncodingGuess, EntryNameUnits, EntryPath, EntryStoredName, classify_entry_companion, decode_entry_name, stored_name_hash,
};

fn encoding(name: &str) -> EntryNameEncoding {
    EntryNameEncoding(name.to_owned())
}

fn guess(name: &str) -> Option<EntryNameEncodingGuess> {
    Some(EntryNameEncodingGuess { encoding: encoding(name), confidence: 70 })
}

/// "表.txt" in Shift-JIS, whose second byte is ASCII's `\`.
const SHIFT_JIS: &[u8] = b"\x95\x5c.txt";

/// Each row removes the evidence that decided the row before it, so that the
/// order of 0007 D6 is what is tested and not only its steps.
#[test]
fn the_first_evidence_there_is_decides() {
    let bytes = "é".as_bytes();
    let all = EntryNameDeclaration {
        mandated: Some(encoding("cp437")),
        unicode_path: Some("from the field".to_owned()),
        utf8_flag: true,
        archive_guess: guess("CP437"),
    };
    let without_mandate = EntryNameDeclaration { mandated: None, ..all.clone() };
    let without_field = EntryNameDeclaration { unicode_path: None, ..without_mandate.clone() };
    let without_flag = EntryNameDeclaration { utf8_flag: false, ..without_field.clone() };

    let cases = [
        (bytes, &all, Some("UTF-8"), "é", "UTF-8", Basis::UserOverride),
        (bytes, &all, None, "├⌐", "CP437", Basis::FormatMandates),
        (bytes, &without_mandate, None, "from the field", "UTF-8", Basis::ExtraField),
        (bytes, &without_field, None, "é", "UTF-8", Basis::FlagSaysUtf8),
        (bytes, &without_flag, None, "é", "UTF-8", Basis::ValidUtf8),
        // Not UTF-8, so the guess has its turn.
        (&b"\x82"[..], &without_flag, None, "é", "CP437", Basis::Guessed { confidence: 70 }),
        (&b"\x82"[..], &EntryNameDeclaration::default(), None, "é", "CP437", Basis::Guessed { confidence: 0 }),
        // ASCII is valid UTF-8 and says nothing by it.
        (&b"a.txt"[..], &without_flag, None, "a.txt", "CP437", Basis::Guessed { confidence: 70 }),
        (&b"a.txt"[..], &EntryNameDeclaration::default(), None, "a.txt", "CP437", Basis::FormatMandates),
    ];
    for (stored, declared, wanted, name, used, basis) in cases {
        let wanted = wanted.map(encoding);
        let found = decode_entry_name(EntryNameUnits::Bytes(stored), declared, wanted.as_ref());
        let expected = EntryNameDecoding { encoding: encoding(used), basis, lossy: false };
        assert_eq!(found, (name.to_owned(), expected), "{stored:?} {declared:?} {wanted:?}");
    }
}

/// A wish that cannot be granted must not look granted.
#[test]
fn an_encoding_there_is_no_table_for_is_passed_over_and_the_basis_says_so() {
    let wish = encoding("Shift_JIS");
    let (name, decoding) = decode_entry_name(EntryNameUnits::Bytes(SHIFT_JIS), &EntryNameDeclaration::default(), Some(&wish));
    assert_eq!((name.as_str(), decoding.basis), ("ò\\.txt", Basis::Guessed { confidence: 0 }));

    let declared = EntryNameDeclaration { archive_guess: guess("Shift_JIS"), mandated: Some(encoding("EBCDIC")), ..Default::default() };
    let (_, decoding) = decode_entry_name(EntryNameUnits::Bytes(SHIFT_JIS), &declared, None);
    assert_eq!((decoding.encoding, decoding.basis), (encoding("CP437"), Basis::Guessed { confidence: 0 }));
}

#[test]
fn what_cannot_be_decoded_is_marked_as_lost() {
    let flagged = EntryNameDeclaration { utf8_flag: true, ..Default::default() };
    let (name, decoding) = decode_entry_name(EntryNameUnits::Bytes(b"caf\x82"), &flagged, None);
    assert_eq!((name.as_str(), decoding.basis, decoding.lossy), ("caf\u{fffd}", Basis::FlagSaysUtf8, true));

    let (name, decoding) = decode_entry_name(EntryNameUnits::Wide(&[0x61, 0xd800, 0x62]), &flagged, Some(&encoding("CP437")));
    assert_eq!((name.as_str(), decoding.encoding.0.as_str(), decoding.basis, decoding.lossy), ("a\u{fffd}b", "UTF-16", Basis::FormatMandates, true));
}

/// Awkward characters are reported by `entry_path_hazards`, never repaired here.
#[test]
fn a_name_is_not_tidied() {
    let awkward = b"..\\C:\\a\0b//\x01\x7f";
    let (name, _) = decode_entry_name(EntryNameUnits::Bytes(awkward), &EntryNameDeclaration::default(), None);
    assert_eq!(name.as_bytes(), awkward);
}

/// Both ends of each row of the table, against Unicode's CP437.TXT; and all of it
/// by the hash of what Python's `cp437` codec makes of the 256 bytes, so that two
/// characters that changed places inside a row are noticed.
#[test]
fn cp437_is_the_whole_table() {
    let all: Vec<u8> = (0..=255).collect();
    let (name, decoding) = decode_entry_name(EntryNameUnits::Bytes(&all), &EntryNameDeclaration::default(), Some(&encoding("ibm437")));
    let characters: Vec<char> = name.chars().collect();
    assert_eq!(characters.len(), 256);
    assert!(characters[..128].iter().zip(0u8..).all(|(character, byte)| *character == char::from(byte)));

    let ends: String = (0x80..=0xff).step_by(0x10).flat_map(|row: usize| [characters[row], characters[row + 15]]).collect();
    assert_eq!(ends, "ÇÅÉƒá»░┐└╧╨▀α∩≡\u{a0}");
    assert_eq!(stored_name_hash(EntryNameUnits::Bytes(name.as_bytes())), 0xfe87_7e1b_a92b_88fb);
    assert!(!decoding.lossy);
}

#[test]
fn companions_are_told_by_their_names() {
    use EntryCompanionRole::{AppleDoubleInline, AppleDoubleSequestered, DsStore, None};
    let cases = [
        ("photo.jpg", None),
        ("__MACOSX/", AppleDoubleSequestered),
        ("__MACOSX/album/", AppleDoubleSequestered),
        ("__MACOSX/album/._photo.jpg", AppleDoubleSequestered),
        ("__MACOSX/._.DS_Store", AppleDoubleSequestered),
        // Not an AppleDouble file, so not one to leave out of what is shown.
        ("__MACOSX/setup.exe", None),
        ("__MACOSX", None),
        ("__macosx/._photo.jpg", AppleDoubleInline),
        ("backup/__MACOSX/._photo.jpg", AppleDoubleInline),
        ("album/._photo.jpg", AppleDoubleInline),
        ("._", None),
        ("._album/", None),
        ("._album/photo.jpg", None),
        (".DS_Store", DsStore),
        ("album/.DS_Store", DsStore),
        (".DS_Store/", None),
        ("a.DS_Store", None),
        ("", None),
    ];
    for (name, role) in cases {
        let (decoded, decoding) = decode_entry_name(EntryNameUnits::Bytes(name.as_bytes()), &EntryNameDeclaration::default(), Option::None);
        let stored = ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded);
        let path = EntryPath { stored, alternates: Vec::new(), decoded, decoding, hazards: Vec::new() };
        assert_eq!(classify_entry_companion(&path), role, "{name:?}");
    }
}
