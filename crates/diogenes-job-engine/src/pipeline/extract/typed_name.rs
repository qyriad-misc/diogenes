//! A name that somebody typed because another was taken (0028 item 6).
//!
//! It is used exactly as it was typed, or refused with the reason; never repaired. An archive's
//! names are repaired because whoever wrote them is not there. This author is, and would look
//! for the file under the name they gave it.

use diogenes_archive_model::{ArchiveReported, EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding, EntryPath};
use diogenes_job_model::{JobConflictChoice, JobFailure, JobItemLabel, JobRefusedName, JobTypedName};
use diogenes_job_proto::DestinationNameChange;

use crate::{DestinationCharacterRules, DestinationName, DestinationNameRefusal, DestinationNamingRules, destination_name};

/// What was decided about an entry whose name is taken.
#[derive(Debug, Clone)]
pub(crate) enum NameDecision {
    /// About the name that is taken: the archive's, or one that was typed and was taken too.
    Choice(JobConflictChoice),
    /// Nothing, by anybody: what had the name was gone when it was to be asked about. It is used if
    /// it is still free, and otherwise the job chooses another.
    WhateverIsFree,
    /// Keep both, this one under a name that somebody typed. The rules have nothing against it;
    /// whether it is free, and whether the disk takes it, only making the file shows.
    Under(DestinationName),
}

/// What a file is called that takes `typed` for its name in the folder where `taken` is, or why
/// there can be none.
pub(crate) fn name_as_typed(typed: &JobTypedName, taken: &DestinationName, rules: &DestinationNamingRules) -> Result<DestinationName, JobRefusedName> {
    let refused = |because| JobRefusedName { typed: typed.clone(), because };
    match destination_name(&as_an_entry(typed), rules) {
        // Whatever an archive's name would have been repaired for makes these differ.
        Ok(DestinationName { components, changes }) if changes.is_empty() && matches!(&components[..], [only] if *only == *typed.0) => {
            let mut components_there = taken.components.clone();
            components_there.pop();
            components_there.extend(components);
            Ok(DestinationName { components: components_there, changes: Vec::new() })
        }
        Ok(DestinationName { changes, .. }) => Err(refused(in_words(typed, rules, changes.first().copied(), None))),
        Err(refusal) => Err(refused(in_words(typed, rules, None, Some(refusal)))),
    }
}

/// The rules had nothing against `name`, whose last part was typed, and the system had.
pub(crate) fn refused_by_the_disk(name: &DestinationName) -> JobRefusedName {
    // It was text, so nothing is lost.
    let typed = JobTypedName(name.components.last().map(|last| last.to_string_lossy().into_owned()).unwrap_or_default());
    let what = "There can be no file of this name in this folder: the name or the path to it is too long, or has a character that this disk does not take.";
    let because = about(&typed, what.to_owned(), "Type a shorter or a simpler name.");
    JobRefusedName { typed, because }
}

fn as_an_entry(typed: &JobTypedName) -> EntryPath {
    EntryPath {
        stored: ArchiveReported::NotStored,
        alternates: Vec::new(),
        decoded: typed.0.clone(),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::DecodedByBackend, lossy: false },
        hazards: Vec::new(),
    }
}

/// Names the character or the reserved word (0028 item 6.2; 0012 C5.2: composed once).
fn in_words(typed: &JobTypedName, rules: &DestinationNamingRules, change: Option<DestinationNameChange>, refusal: Option<DestinationNameRefusal>) -> JobFailure {
    let is_separator = |character: char| character == '/' || (character == '\\' && rules.characters == DestinationCharacterRules::Windows);
    let without = "Type a name without it.";
    let another = "Type another name.";

    let (what, remedy) = if typed.0.is_empty() {
        ("A file must have a name.".to_owned(), "Type one.")
    } else if let "." | ".." = &*typed.0 {
        (format!("“{}” stands for a folder, so no file can be called that.", typed.0), another)
    } else if let Some(separator) = typed.0.chars().find(|character| is_separator(*character)) {
        // More than one part, or nothing but a separator more than one: a place and not a name.
        (format!("A file name cannot have “{separator}” in it, which stands between the names of folders."), without)
    } else {
        match (change, refusal) {
            (_, Some(DestinationNameRefusal::Nul)) => ("A file name cannot have the character in it that has the number zero.".to_owned(), without),
            // `C:` at the start. Anywhere else the character is what is said, so here too.
            (_, Some(DestinationNameRefusal::DriveLetter)) => (not_in_a_name_here(':'), without),
            (Some(DestinationNameChange::ReservedCharacter(character)), _) => (not_in_a_name_here(character), without),
            (Some(DestinationNameChange::ControlCharacter), _) => {
                ("A file name in this folder cannot have a control character in it, such as a tab or a line break.".to_owned(), without)
            }
            (Some(DestinationNameChange::TrailingDotOrSpace), _) => {
                let (last, called) = if typed.0.ends_with(' ') { (" ", "a space") } else { (".", "a dot") };
                (format!("A file name in this folder cannot end with {called} (“{last}”)."), "Type a name that ends with something else.")
            }
            (Some(DestinationNameChange::ReservedDeviceName), _) => {
                let device = typed.0.split('.').next().unwrap_or(&typed.0).trim_end_matches(' ');
                (format!("“{device}” is the name of a device on Windows, so no file in this folder can be called that, whatever follows a dot after it."), another)
            }
            _ => ("No file in this folder can have this name.".to_owned(), another),
        }
    };
    about(typed, what, remedy)
}

fn not_in_a_name_here(character: char) -> String {
    format!("A file name in this folder cannot have “{character}” in it.")
}

fn about(typed: &JobTypedName, what: String, remedy: &str) -> JobFailure {
    let to = (!typed.0.is_empty()).then(|| JobItemLabel(typed.0.clone()));
    JobFailure { what, to, remedy: Some(remedy.to_owned()), way_past: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken() -> DestinationName {
        DestinationName { components: vec!["d".into(), "a.txt".into()], changes: Vec::new() }
    }

    /// Exactly as typed, whatever is odd about it.
    #[test]
    fn a_name_that_can_be_is_used_as_it_was_typed() {
        use DestinationNamingRules as Rules;
        let everywhere = ["b.txt", "b", ".b", "...b", " b", "a (2).txt", "é", "e\u{301}", "~", "COM0", "nul_", "com10.txt", "a\u{2044}b", "\u{202e}txt.b", "$(rm)", "-rf"];
        let not_on_windows = ["nul.txt", "NUL", "COM¹", "b.", "b ", "...", " ", "a:b", "C:b", "a\\b", "what?", "a\nb", "\t"];
        let cases = [(Rules::UNIX, true), (Rules::MACOS, true), (Rules::WINDOWS, false)];
        for (rules, takes_all) in cases {
            for typed in everywhere.iter().chain(not_on_windows.iter().filter(|_| takes_all)) {
                let name = name_as_typed(&JobTypedName((*typed).to_owned()), &taken(), &rules).unwrap_or_else(|refused| panic!("{refused:?}"));
                assert_eq!(name, DestinationName { components: vec!["d".into(), (*typed).into()], changes: Vec::new() });
            }
        }
        // At the top there is no folder before it.
        let top = DestinationName { components: vec!["a.txt".into()], changes: Vec::new() };
        assert_eq!(name_as_typed(&JobTypedName("b".to_owned()), &top, &Rules::UNIX).unwrap().components, ["b"]);
    }

    /// What an archive's name would have been repaired for, and what it would have been refused
    /// for. The reason has the character or the word in it.
    #[test]
    fn a_name_that_cannot_be_is_refused_and_the_reason_named() {
        use DestinationNamingRules as Rules;
        let everywhere = [
            ("", "must have a name"), (".", "“.”"), ("..", "“..”"), ("/", "“/”"), ("/b", "“/”"), ("b/", "“/”"), ("./b", "“/”"), ("../b", "“/”"), ("c/b", "“/”"), ("a\0b", "number zero"),
        ];
        let on_windows = [
            ("nul.txt", "“nul”"), ("NUL", "“NUL”"), ("Com1 .tar.gz", "“Com1”"), ("COM¹", "“COM¹”"), ("conin$", "“conin$”"), ("\\b", "“\\”"), ("c\\b", "“\\”"), ("..\\b", "“\\”"),
            ("b.", "a dot"), ("b ", "a space"), ("...", "a dot"), (" ", "a space"), ("C:", "“:”"), ("C:b", "“:”"), ("b:stream", "“:”"), ("what?", "“?”"), ("a|b", "“|”"), ("a\nb", "control character"),
        ];
        for (rules, cases) in [(Rules::UNIX, &everywhere[..]), (Rules::MACOS, &everywhere), (Rules::WINDOWS, &everywhere), (Rules::WINDOWS, &on_windows)] {
            for (typed, named) in cases {
                let typed = JobTypedName((*typed).to_owned());
                let refused = name_as_typed(&typed, &taken(), &rules).expect_err(&typed.0);
                assert_eq!(refused.typed, typed, "as it was typed, to be put right");
                assert!(refused.because.what.contains(named), "{typed:?}: {}", refused.because.what);
                assert!(refused.because.remedy.is_some());
            }
        }
    }
}
