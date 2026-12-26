//! Windows' rules for one name (0007 D6).
//!
//! Most of them are not the file system's. NTFS would store `NUL.txt` and
//! `x.`, and a path that begins with `\\?\` reaches them; every program that
//! names the file the ordinary way then gets a device, or a file without the
//! dot. A file the person cannot open or delete is what these rules prevent, so
//! they hold however the engine itself goes about making it.

use diogenes_job_proto::DestinationNameChange;

/// `name` as Windows can store it and its programs can reach it. Each change is
/// added to `changes` unless it is there.
///
/// The order matters. Replacing characters comes first, because it can leave a
/// device's name behind and never makes one out of nothing (`NUL:` is a device,
/// `NUL_` is not). The dot or space at the end comes next: with its `_`, `NUL ` is
/// no device, and `NUL.` still is.
pub(super) fn component(name: &str, changes: &mut Vec<DestinationNameChange>) -> String {
    let mut did = |change| {
        if !changes.contains(&change) {
            changes.push(change);
        }
    };

    let mut accepted: String = name
        .chars()
        .map(|character| match character {
            // `:` would name a stream of the file before it, not a file.
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => {
                did(DestinationNameChange::ReservedCharacter(character));
                '_'
            }
            '\u{1}'..='\u{1f}' => {
                did(DestinationNameChange::ControlCharacter);
                '_'
            }
            _ => character,
        })
        .collect();
    if accepted.ends_with(['.', ' ']) {
        did(DestinationNameChange::TrailingDotOrSpace);
        accepted.push('_');
    }
    if names_a_device(&accepted) {
        did(DestinationNameChange::ReservedDeviceName);
        accepted.insert(0, '_');
    }
    accepted
}

/// Whether some Windows takes `name`, which has no `:`, for a device.
///
/// By the rule of Windows 10 and before: what stands before the first dot,
/// without the spaces at its end. Windows 11 reserves less (`NUL.txt` is a file
/// there), but a folder is copied to other machines, and Microsoft still says to
/// avoid these.
///
/// `CONIN$` and `CONOUT$` are not in 0007 D6's list, nor in Microsoft's of
/// reserved names: `CreateFile`'s own page has them, as the console.
fn names_a_device(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let is = |device: &str| base.eq_ignore_ascii_case(device);
    if ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].into_iter().any(is) {
        return true;
    }
    // `get`, because the third byte may be inside a character.
    let (Some(port), Some(number)) = (base.get(..3), base.get(3..)) else { return false };
    (port.eq_ignore_ascii_case("COM") || port.eq_ignore_ascii_case("LPT"))
        && matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
}
