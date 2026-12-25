//! What an archive of `tests/corpus/zip/` is known to hold, from
//! `tests/corpus/expected/rust-zip.txt`.

use crate::stage::repository_root;

/// The names of the entries of `zip/<fixture>.zip`, in the archive's order.
pub fn expected_entry_names(fixture: &str) -> Result<Vec<String>, String> {
    let path = repository_root().join("tests/corpus/expected/rust-zip.txt");
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if is_refused(&text, fixture) {
        return Err(format!("{fixture}.zip is an archive that cannot be opened, so there are no entries to hold the rows against"));
    }
    entry_names(&text, fixture).ok_or_else(|| format!("{} says nothing of zip/{fixture}.zip, or not in a form this reads", path.display()))
}

/// Whether the archive is one that the backend does not open: there is no count of entries.
fn is_refused(text: &str, fixture: &str) -> bool {
    let heading = format!("zip/{fixture}.zip");
    let mut lines = text.lines().skip_while(|line| *line != heading).skip(1);
    lines.next().is_some_and(|first| !first.ends_with(" entries"))
}

fn entry_names(text: &str, fixture: &str) -> Option<Vec<String>> {
    let heading = format!("zip/{fixture}.zip");
    let mut names = Vec::new();
    for line in text.lines().skip_while(|line| *line != heading).skip(1).take_while(|line| !line.is_empty()) {
        // `  0 "folder/" (CP437 …`: the only lines that begin with a number.
        let line = line.strip_prefix("  ")?;
        let Some((ordinal, rest)) = line.split_once(' ') else { continue };
        if ordinal.is_empty() || !ordinal.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        names.push(unquote_debug(rest)?);
    }
    text.lines().any(|line| line == heading).then_some(names)
}

/// The string whose `{:?}` begins `text`.
fn unquote_debug(text: &str) -> Option<String> {
    let mut characters = text.strip_prefix('"')?.chars();
    let mut unquoted = String::new();
    loop {
        match characters.next()? {
            '"' => return Some(unquoted),
            '\\' => unquoted.push(match characters.next()? {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                '0' => '\0',
                'u' => {
                    let digits: String = characters.by_ref().skip(1).take_while(|character| *character != '}').collect();
                    char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?
                }
                itself => itself,
            }),
            character => unquoted.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: &str = include_str!("../../../tests/corpus/expected/rust-zip.txt");

    #[test]
    fn names_are_read_as_the_corpus_has_them() {
        assert_eq!(entry_names(EXPECTED, "plain").unwrap(), ["folder/", "folder/stored.txt", "deflated.txt"]);
        assert_eq!(entry_names(EXPECTED, "rev").unwrap()[0], "ò\\.txt");
        assert!(entry_names(EXPECTED, "empty").unwrap().is_empty());
        assert_eq!(entry_names(EXPECTED, "no-such"), None);
        assert!(is_refused(EXPECTED, "not-a-zip") && !is_refused(EXPECTED, "empty") && !is_refused(EXPECTED, "plain"));
    }

    #[test]
    fn what_debug_escapes_is_put_back() {
        assert_eq!(unquote_debug(r#""a\u{202e}\0\"\\" (UTF-8)"#).unwrap(), "a\u{202e}\0\"\\");
    }
}
