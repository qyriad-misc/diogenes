//! What a platform's rules say in a plan, for the tests that hold them to be about no particular app.
//!
//! Included by path in the tests of each idiom crate.

use std::fmt::Debug;

/// The words of every label and message of `plan` that are the platform's and not the app's.
///
/// Read out of what `Debug` prints, so that no field can be forgotten here: a list written by hand would miss the next one.
pub fn platform_words(plan: &impl Debug) -> Vec<String> {
    strings_after("Platform { text: \"", plan)
}

/// What each rule in the table `rules` says that the platform does, which `cargo xtask plan --explain` prints for the plan of any app
/// (0065 section 5). What a rule cites is not among them.
pub fn statements(rules: &impl Debug) -> Vec<String> {
    strings_after("states: \"", rules)
}

fn strings_after(before: &str, printed: &impl Debug) -> Vec<String> {
    let printed = format!("{printed:?}");
    let mut found = Vec::new();
    for rest in printed.split(before).skip(1) {
        let mut is_escaped = false;
        let end = rest.char_indices().find(|(_, letter)| {
            let ends = *letter == '"' && !is_escaped;
            is_escaped = *letter == '\\' && !is_escaped;
            ends
        });
        found.push(rest[..end.expect("`Debug` closes a string").0].to_owned());
    }
    found
}

/// Those of them that only an archive manager could say (0051 section 6): "archive" or "extract", in any capitals. What an
/// argument is called, `{worked_on}`, is not looked at: authors of rules see it, and C21 holds it to what there is.
pub fn said_only_of_archives(words: &[String]) -> Vec<&String> {
    let without_arguments = |text: &str| {
        text.split('{').enumerate().map(|(nth, part)| if nth == 0 { part } else { part.split_once('}').map_or(part, |(_, after)| after) }).collect::<String>().to_lowercase()
    };
    words.iter().filter(|text| { let says = without_arguments(text); says.contains("archive") || says.contains("extract") }).collect()
}
