//! Every platform's rules, on whichever platform this runs (0016 item 3).
//!
//! The tables say what the rules are. The sweeps put every short name that can be
//! made of the awkward pieces through them and hold the outcome against a second
//! statement of the same facts, written from the platform's side: what Windows
//! *does* with a name, and not what we do to it.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::PathBuf;

use diogenes_archive_model::{
    ArchiveReported, EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding, EntryPath, EntryStoredName, entry_path_hazards,
};
use diogenes_job_proto::DestinationNameChange::{self, *};

use super::DestinationNameRefusal::{Absolute, DriveLetter, Nul, ParentTraversal, SymlinkEscape};
use super::*;

const UNIX: DestinationNamingRules = DestinationNamingRules::UNIX;
const MACOS: DestinationNamingRules = DestinationNamingRules::MACOS;
const WINDOWS: DestinationNamingRules = DestinationNamingRules::WINDOWS;

fn entry(decoded: &str) -> EntryPath {
    stored_entry(ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded), decoded, false)
}

/// As a backend makes it from bytes that are said to be UTF-8.
fn entry_of_bytes(stored: &[u8]) -> EntryPath {
    let decoded = String::from_utf8_lossy(stored);
    let lossy = std::str::from_utf8(stored).is_err();
    stored_entry(ArchiveReported::Reported(EntryStoredName::Bytes(stored.to_vec())), &decoded, lossy)
}

fn stored_entry(stored: ArchiveReported<EntryStoredName>, decoded: &str, lossy: bool) -> EntryPath {
    EntryPath {
        stored,
        alternates: Vec::new(),
        decoded: decoded.to_owned(),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::FlagSaysUtf8, lossy },
        hazards: entry_path_hazards(decoded),
    }
}

fn named(components: &[&str]) -> DestinationName {
    DestinationName { components: components.iter().map(OsString::from).collect(), changes: Vec::new() }
}

#[track_caller]
fn assert_named(name: &str, rules: &DestinationNamingRules, components: &[&str], changes: &[DestinationNameChange]) {
    let expected = DestinationName { changes: changes.to_vec(), ..named(components) };
    assert_eq!(destination_name(&entry(name), rules), Ok(expected), "{name:?}");
}

/// Every string of up to `longest` of these pieces.
fn every_string_of(pieces: &[&str], longest: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..longest {
        last = last.iter().flat_map(|start| pieces.iter().map(move |piece| format!("{start}{piece}"))).collect();
        all.extend_from_slice(&last);
    }
    all
}

/// The same numbers in every run.
#[derive(Debug)]
struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limit
    }

    fn one_of<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.below(choices.len())]
    }
}

// What is refused, and what is not there.

#[test]
fn a_name_that_leads_elsewhere_is_refused_and_never_repaired() {
    let everywhere = [("/x", Absolute), ("//x", Absolute), ("/", Absolute), ("..", ParentTraversal), ("../x", ParentTraversal),
        ("a/..", ParentTraversal), ("a/../b", ParentTraversal), ("./../x", ParentTraversal), ("a/b/../", ParentTraversal),
        ("a\0b", Nul), ("a/b\0", Nul), ("\0", Nul), ("/../\0", Absolute), ("../\0", ParentTraversal)];
    for rules in [UNIX, MACOS, WINDOWS] {
        for (name, refusal) in everywhere {
            assert_eq!(destination_name(&entry(name), &rules), Err(refusal), "{name:?} under {rules:?}");
        }
    }

    let on_windows = [("\\x", Absolute), ("\\\\server\\share\\x", Absolute), ("\\\\?\\C:\\x", Absolute), ("\\\\.\\COM1", Absolute),
        ("/\\x", Absolute), ("C:\\x", DriveLetter), ("C:/x", DriveLetter), ("c:x", DriveLetter), ("C:", DriveLetter), ("z:..\\x", DriveLetter),
        (".\\C:\\x", DriveLetter), ("C:\\..\\x", DriveLetter), ("..\\x", ParentTraversal), ("a\\..\\..\\x", ParentTraversal),
        ("a/..\\x", ParentTraversal)];
    for (name, refusal) in on_windows {
        assert_eq!(destination_name(&entry(name), &WINDOWS), Err(refusal), "{name:?}");
    }
}

#[test]
fn a_backslash_and_a_drive_are_letters_where_they_mean_nothing() {
    for rules in [UNIX, MACOS] {
        for name in ["\\x", "C:\\x", "C:", "..\\x", "a\\..\\x", "x:stream", "NUL", "x.", "x ", "a?b", "a\u{1}\nb", "...", ".. "] {
            assert_named(name, &rules, &[name], &[]);
        }
    }
}

#[test]
fn components_that_name_nothing_are_left_out() {
    for rules in [UNIX, MACOS, WINDOWS] {
        assert_named("a//b/./c/", &rules, &["a", "b", "c"], &[]);
        for itself in ["./", ".", "", "././/"] {
            assert_named(itself, &rules, &[], &[]);
        }
    }
    assert_named("a\\\\b/.\\c\\", &WINDOWS, &["a", "b", "c"], &[]);
}

// Windows.

#[test]
fn windows_gets_names_it_can_store_and_every_change_is_told() {
    let table: &[(&str, &[&str], &[DestinationNameChange])] = &[
        ("src/main.rs", &["src", "main.rs"], &[]),
        (".hidden", &[".hidden"], &[]),
        ("two  spaces . and dots.txt", &["two  spaces . and dots.txt"], &[]),
        ("日本語/é.txt", &["日本語", "é.txt"], &[]),
        ("what?", &["what_"], &[ReservedCharacter('?')]),
        ("<a>:b\"c|d?e*f", &["_a__b_c_d_e_f"], &[ReservedCharacter('<'), ReservedCharacter('>'), ReservedCharacter(':'), ReservedCharacter('"'),
            ReservedCharacter('|'), ReservedCharacter('?'), ReservedCharacter('*')]),
        ("a?b?/c?", &["a_b_", "c_"], &[ReservedCharacter('?')]),
        // Not a stream of `file`.
        ("file:stream", &["file_stream"], &[ReservedCharacter(':')]),
        ("file::$DATA", &["file__$DATA"], &[ReservedCharacter(':')]),
        ("folder/C:/x", &["folder", "C_", "x"], &[ReservedCharacter(':')]),
        ("é:x", &["é_x"], &[ReservedCharacter(':')]),
        ("a\u{1}b\u{1f}\n", &["a_b__"], &[ControlCharacter]),
        // Only 1 to 31.
        ("a\u{7f}\u{85}", &["a\u{7f}\u{85}"], &[]),
        ("x.", &["x._"], &[TrailingDotOrSpace]),
        ("x ", &["x _"], &[TrailingDotOrSpace]),
        ("x. . ", &["x. . _"], &[TrailingDotOrSpace]),
        ("...", &["..._"], &[TrailingDotOrSpace]),
        (".. ", &[".. _"], &[TrailingDotOrSpace]),
        ("folder./x", &["folder._", "x"], &[TrailingDotOrSpace]),
        // Only U+0020 is dropped by Windows.
        ("x\u{a0}", &["x\u{a0}"], &[]),
        ("NUL", &["_NUL"], &[ReservedDeviceName]),
        ("aux/nul.tar.gz", &["_aux", "_nul.tar.gz"], &[ReservedDeviceName]),
        ("NUL.", &["_NUL._"], &[TrailingDotOrSpace, ReservedDeviceName]),
        // One change is enough for these.
        ("NUL ", &["NUL _"], &[TrailingDotOrSpace]),
        ("NUL:", &["NUL_"], &[ReservedCharacter(':')]),
        ("NUL .txt", &["_NUL .txt"], &[ReservedDeviceName]),
        ("con\u{1}/con", &["con_", "_con"], &[ControlCharacter, ReservedDeviceName]),
    ];
    for (name, components, changes) in table {
        assert_named(name, &WINDOWS, components, changes);
    }
}

#[test]
fn every_device_name_is_reserved_and_nothing_that_looks_like_one() {
    let numbers = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "¹", "²", "³"];
    let ports = ["COM", "LPT"].into_iter().flat_map(|port| numbers.map(|number| format!("{port}{number}")));
    let devices: Vec<String> = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].map(str::to_owned).into_iter().chain(ports).collect();
    assert_eq!(devices.len(), 30);
    for device in &devices {
        let mixed = format!("{}{}", &device[..1], device[1..].to_ascii_lowercase());
        for spelt in [device.clone(), device.to_ascii_lowercase(), mixed] {
            for rest in ["", ".txt", ".tar.gz", " .txt", "   .x", ".a b"] {
                let name = format!("{spelt}{rest}");
                assert_named(&name, &WINDOWS, &[&format!("_{name}")], &[ReservedDeviceName]);
            }
        }
    }

    for free in ["COM0", "LPT0", "COM10", "COM11", "COM", "LPT", "COM⁴", "COM١", "COMx", "CON1", "CONIN", "CONOUT", "NULL", "NU", "_NUL", " NUL",
        "NUL-", "NUL_.txt", "x.NUL", ".NUL", "CONSOLE", "PRNT", "AUXILIARY", "ＮＵＬ", "ÇON", "CO", "日", "é1", "CLOCK$"]
    {
        assert_named(free, &WINDOWS, &[free], &[]);
    }
}

/// What Windows does with one component of an ordinary path, from its side: the
/// device, as `RtlIsDosDeviceName_U` finds it in Windows 10 and before (there: up
/// to the first `.` *or* `:`), and the end that is dropped.
fn windows_would_not_reach(component: &str) -> bool {
    let mut base: Vec<char> = component.chars().take_while(|c| *c != '.' && *c != ':').collect();
    while base.last() == Some(&' ') {
        base.pop();
    }
    let upper: Vec<char> = base.iter().map(char::to_ascii_uppercase).collect();
    let device = match upper[..] {
        ['C', 'O', 'N'] | ['P', 'R', 'N'] | ['A', 'U', 'X'] | ['N', 'U', 'L'] => true,
        ['C', 'O', 'M', n] | ['L', 'P', 'T', n] => ('1'..='9').contains(&n) || "¹²³".contains(n),
        _ => false,
    };
    device
        || component.is_empty()
        || component.chars().next_back().is_some_and(|c| c == '.' || c == ' ')
        || component.chars().any(|c| (c as u32) < 32 || "<>:\"/\\|?*".contains(c))
}

#[test]
fn no_short_name_gets_past_the_rules_for_windows() {
    let pieces = ["a", "C", "NUL", "com", "1", "¹", "é", ".", " ", "/", "\\", ":", "?", "\u{1}", "\0"];
    let names = every_string_of(&pieces, 4);
    let mut accepted = 0;
    for name in &names {
        let parts: Vec<&str> = name.split(['/', '\\']).filter(|part| !matches!(*part, "" | ".")).collect();
        let leads_out = name.starts_with(['/', '\\'])
            || parts.contains(&"..")
            || parts.first().is_some_and(|first| first.as_bytes()[0].is_ascii_alphabetic() && first[1..].starts_with(':'));
        let made = destination_name(&entry(name), &WINDOWS);
        assert_eq!(made.is_err(), leads_out || name.contains('\0'), "{name:?}: {made:?}");
        assert_eq!(made == Err(Nul), !leads_out && name.contains('\0'), "{name:?}: {made:?}");
        let Ok(made) = made else { continue };
        accepted += 1;

        let components: Vec<&str> = made.components.iter().map(|component| component.to_str().unwrap()).collect();
        assert_eq!(components.len(), parts.len(), "{name:?}");
        for (component, part) in components.iter().zip(&parts) {
            assert!(!windows_would_not_reach(component), "{name:?} became {component:?}");
            // Nothing is changed that did not need it.
            assert_eq!(component == part, !windows_would_not_reach(part), "{part:?} in {name:?} became {component:?}");
        }
        assert_eq!(made.changes.is_empty(), components == parts, "{name:?}: {:?}", made.changes);
        assert_eq!(made.changes.iter().collect::<HashSet<_>>().len(), made.changes.len(), "{name:?}: {:?}", made.changes);

        let again = destination_name(&entry(&components.join("\\")), &WINDOWS);
        assert_eq!(again, Ok(DestinationName { changes: Vec::new(), ..made }), "a name that was made is accepted as it is");
    }
    assert!(accepted > 10_000, "only {accepted} of {} names were accepted", names.len());
}

// Unix and macOS.

#[test]
fn unix_changes_nothing_in_any_short_name() {
    let pieces = ["a", "C", "NUL", ".", " ", "/", "\\", ":", "?", "\u{1}", "\0", "é"];
    for rules in [UNIX, MACOS] {
        for name in every_string_of(&pieces, 4) {
            let parts: Vec<&str> = name.split('/').filter(|part| !matches!(*part, "" | ".")).collect();
            let made = destination_name(&entry(&name), &rules);
            if name.starts_with('/') || parts.contains(&"..") || name.contains('\0') {
                assert!(made.is_err(), "{name:?}: {made:?}");
            } else {
                assert_eq!(made, Ok(named(&parts)), "{name:?}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn unix_gets_the_stored_bytes_where_decoding_lost_some() {
    use std::os::unix::ffi::OsStrExt as _;

    let made = destination_name(&entry_of_bytes(b"caf\xe9/\xff\\x."), &UNIX).unwrap();
    assert_eq!(made.changes, [StoredBytesUsedVerbatim]);
    let components: Vec<&[u8]> = made.components.iter().map(|component| component.as_bytes()).collect();
    assert_eq!(components, [b"caf\xe9".as_slice(), b"\xff\\x."]);

    // The bytes are what is judged, since they are what is written.
    for (stored, refusal) in [(b"/\xff".as_slice(), Absolute), (b"\xff/../x", ParentTraversal), (b"\xff\0", Nul)] {
        assert_eq!(destination_name(&entry_of_bytes(stored), &UNIX), Err(refusal), "{stored:?}");
    }
}

#[test]
fn elsewhere_a_name_that_is_not_text_is_replaced_and_said_to_be() {
    let made = destination_name(&entry_of_bytes(b"caf\xe9/x"), &MACOS).unwrap();
    assert_eq!(made, DestinationName { changes: vec![InvalidUtf8Replaced], ..named(&["caf\u{fffd}", "x"]) });
    let made = destination_name(&entry_of_bytes(b"caf\xe9?"), &WINDOWS).unwrap();
    assert_eq!(made, DestinationName { changes: vec![InvalidUtf8Replaced, ReservedCharacter('?')], ..named(&["caf\u{fffd}_"]) });

    // Two entries that have become one name are a collision like any other.
    let mut claims = DestinationNameClaims::new(MACOS);
    claims.claim(&destination_name(&entry_of_bytes(b"\xe9"), &MACOS).unwrap(), false, 0).unwrap();
    let second = claims.claim(&destination_name(&entry_of_bytes(b"\xe8"), &MACOS).unwrap(), false, 1);
    assert_eq!(second, Err(DestinationNameCollision { with_ordinal: 0, only_because: None }));
}

#[test]
fn unix_without_stored_bytes_makes_do_with_what_was_decoded() {
    let lone_surrogate = ArchiveReported::Reported(EntryStoredName::Wide(vec![0x78, 0xd800]));
    for stored in [lone_surrogate, ArchiveReported::NotReportedByBackend] {
        let made = destination_name(&stored_entry(stored, "x\u{fffd}", true), &UNIX).unwrap();
        assert_eq!(made, DestinationName { changes: vec![InvalidUtf8Replaced], ..named(&["x\u{fffd}"]) });
    }
}

/// Decoded from another encoding and nothing lost: the name is the decoded one,
/// in UTF-8, and that is not a change (0007 D6).
#[test]
fn a_name_in_an_old_encoding_is_written_as_it_is_shown() {
    let shown = stored_entry(ArchiveReported::Reported(EntryStoredName::Bytes(b"caf\x82".to_vec())), "café", false);
    for rules in [UNIX, MACOS, WINDOWS] {
        assert_eq!(destination_name(&shown, &rules), Ok(named(&["café"])));
    }
}

/// The rules are the destination's: a stick formatted for Windows, on Linux.
#[test]
fn a_caller_can_mix_rules_and_put_in_a_name_of_their_own() {
    let stick_that_minds_case = DestinationNamingRules { case_sensitive: true, ..WINDOWS };
    let mut claims = DestinationNameClaims::new(stick_that_minds_case);
    claims.claim(&destination_name(&entry("a?"), &stick_that_minds_case).unwrap(), false, 0).unwrap();
    claims.claim(&destination_name(&entry("A?"), &stick_that_minds_case).unwrap(), false, 1).unwrap();

    let mut proposed = destination_name(&entry("log/nul.txt"), &WINDOWS).unwrap();
    assert_eq!(proposed.changes, [ReservedDeviceName]);
    proposed.components[1] = "nothing.txt".into();
    claims.claim(&proposed, false, 2).unwrap();
    let taken = claims.claim(&named(&["log", "nothing.txt"]), false, 3);
    assert_eq!(taken, Err(DestinationNameCollision { with_ordinal: 2, only_because: None }));
}

// Links.

#[test]
fn a_link_climbs_first_and_no_higher_than_it_is_deep() {
    let deep = named(&["a", "b", "link"]);
    let top = named(&["link"]);
    let path = |parts: &[&str]| Ok(parts.iter().collect::<PathBuf>());
    let table: &[(&DestinationName, &str, Result<PathBuf, DestinationNameRefusal>)] = &[
        (&top, "x", path(&["x"])),
        (&top, "x/y/", path(&["x", "y"])),
        (&top, "./x", path(&["x"])),
        (&top, ".", path(&["."])),
        (&top, "", path(&[])),
        (&top, "..", Err(SymlinkEscape)),
        (&top, "../x", Err(SymlinkEscape)),
        (&deep, "../x", path(&["..", "x"])),
        (&deep, "../../x", path(&["..", "..", "x"])),
        (&deep, ".././../x", path(&["..", "..", "x"])),
        (&deep, "../..", path(&["..", ".."])),
        (&deep, "../../../x", Err(SymlinkEscape)),
        (&deep, "x/..", Err(SymlinkEscape)),
        (&deep, "x/../y", Err(SymlinkEscape)),
        (&deep, "../x/../y", Err(SymlinkEscape)),
        (&deep, "/x", Err(SymlinkEscape)),
        (&deep, "/", Err(SymlinkEscape)),
        (&deep, "x\0", Err(Nul)),
        (&deep, "../../../\0", Err(SymlinkEscape)),
    ];
    for rules in [UNIX, MACOS, WINDOWS] {
        for (link, target, expected) in table {
            assert_eq!(destination_link_target(link, &entry(target), &rules), *expected, "{link:?} to {target:?} under {rules:?}");
        }
    }

    for target in ["C:\\x", "C:x", "\\x", "\\\\server\\share", "x\\..\\y", "..\\..\\..\\x"] {
        assert_eq!(destination_link_target(&deep, &entry(target), &WINDOWS), Err(SymlinkEscape), "{target:?}");
        assert_eq!(destination_link_target(&deep, &entry(target), &UNIX), path(&[target]));
    }
    assert_eq!(destination_link_target(&deep, &entry("..\\x"), &WINDOWS), path(&["..", "x"]));
}

#[test]
fn a_link_finds_the_entry_that_had_to_be_renamed() {
    for name in ["aux/a?.", "NUL .txt", "xy:z/z ", "...", "a//b/."] {
        let made = destination_name(&entry(name), &WINDOWS).unwrap();
        assert_eq!(destination_link_target(&named(&["link"]), &entry(name), &WINDOWS), Ok(made.relative_path()), "{name:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_finds_the_entry_that_kept_its_bytes() {
    let made = destination_name(&entry_of_bytes(b"caf\xe9"), &UNIX).unwrap();
    assert_eq!(destination_link_target(&named(&["link"]), &entry_of_bytes(b"caf\xe9"), &UNIX), Ok(made.relative_path()));
}

/// Where a path leads if links are followed the way a kernel does it, as folders
/// below the root; `None` if it leaves the root at any moment.
fn followed(links: &HashMap<Vec<String>, PathBuf>, from: &[String], path: &[String], budget: &mut u32) -> Option<Vec<String>> {
    let mut at = from.to_vec();
    for part in path {
        match part.as_str() {
            "." => {}
            ".." => {
                at.pop()?;
            }
            _ => {
                at.push(part.clone());
                if let Some(target) = links.get(&at) {
                    // A loop: the kernel gives up, and nobody has left.
                    let Some(left) = budget.checked_sub(1) else { return Some(Vec::new()) };
                    *budget = left;
                    at.pop();
                    let target: Vec<String> = target.iter().map(|part| part.to_str().unwrap().to_owned()).collect();
                    at = followed(links, &at, &target, budget)?;
                }
            }
        }
    }
    Some(at)
}

/// The claim that carries the rule: links that each pass stay inside together,
/// however they lead through one another.
#[test]
fn no_chain_of_accepted_links_leads_out() {
    let mut dice = Dice(0x5eed);
    let (mut accepted, mut through_another) = (0, 0);
    for _ in 0..20_000 {
        let mut links: HashMap<Vec<String>, PathBuf> = HashMap::new();
        for _ in 0..6 {
            // Its folders are folders: `DestinationRoot::enter` goes through no link.
            let mut link: Vec<String> = Vec::new();
            for _ in 0..1 + dice.below(3) {
                link.push(dice.one_of(&["a", "b", "z"]).to_owned());
            }
            if (1..=link.len()).any(|depth| links.contains_key(&link[..depth])) || links.keys().any(|other| other.starts_with(&link)) {
                continue;
            }
            let target: Vec<&str> = (0..1 + dice.below(5)).map(|_| dice.one_of(&["a", "b", "z", ".", "..", ".."])).collect();
            let name = DestinationName { components: link.iter().map(OsString::from).collect(), changes: Vec::new() };
            if let Ok(target) = destination_link_target(&name, &entry(&target.join("/")), &UNIX) {
                links.insert(link, target);
            }
        }
        for link in links.keys() {
            accepted += 1;
            let mut budget = 40;
            assert!(followed(&links, &[], link, &mut budget).is_some(), "{link:?} leads out in {links:?}");
            through_another += u32::from(budget < 39);
        }
    }
    assert!(accepted > 20_000 && through_another > 2_000, "{accepted} links, {through_another} through another");
}

// Two entries, one name.

/// The collision of `second` with `first`, both files.
fn collision(rules: DestinationNamingRules, first: &str, second: &str) -> Option<Option<DestinationNameChange>> {
    let mut claims = DestinationNameClaims::new(rules);
    claims.claim(&named(&["folder", first]), false, 7).unwrap();
    let collision = claims.claim(&named(&["folder", second]), false, 8).err()?;
    assert_eq!(collision.with_ordinal, 7);
    Some(collision.only_because)
}

#[test]
fn names_are_one_where_the_file_system_says_so() {
    let (case, normalisation, same) = (Some(Some(CaseFoldCollision)), Some(Some(NormalisationCollision)), Some(None));
    let table = [
        // first, second, and what they are on Unix, macOS and Windows
        ("a", "a", same, same, same),
        ("a", "b", None, None, None),
        ("Readme", "README", None, case, case),
        ("É", "é", None, case, case),
        ("Ж", "ж", None, case, case),
        // Composed and decomposed.
        ("\u{e9}", "e\u{301}", None, normalisation, None),
        ("\u{ac00}", "\u{1100}\u{1161}", None, normalisation, None),
        // Two marks in either order.
        ("q\u{307}\u{323}", "q\u{323}\u{307}", None, normalisation, None),
        // The Ångström sign.
        ("\u{212b}", "\u{c5}", None, normalisation, None),
        // Both differences: it is said to be case.
        ("\u{c9}", "e\u{301}", None, case, None),
        // Compatibility forms are other names.
        ("ＮＵＬ", "NUL", None, None, None),
        ("x²", "x2", None, None, None),
        // One letter for two: full folding, against a table of single letters.
        ("straße", "STRASSE", None, case, None),
        ("ß", "ẞ", None, case, None),
        ("ﬁ", "fi", None, case, None),
        ("ᾳ", "ᾼ", None, case, case),
        // Letters that share a capital with another.
        ("ς", "σ", None, case, None),
        ("ς", "Σ", None, case, None),
        ("\u{b5}", "\u{3bc}", None, case, None),
        ("ſ", "s", None, case, None),
        ("\u{212a}", "k", None, case, None),
        ("ǅ", "ǆ", None, case, None),
        ("Ǆ", "ǆ", None, case, case),
        // No file system here speaks Turkish.
        ("ı", "I", None, None, None),
        ("ı", "i", None, None, None),
        ("İ", "i", None, None, None),
        // Two UTF-16 units each.
        ("𐐀", "𐐨", None, case, None),
    ];
    for (first, second, unix, macos, windows) in table {
        for (rules, expected) in [(UNIX, unix), (MACOS, macos), (WINDOWS, windows)] {
            assert_eq!(collision(rules, first, second), expected, "{first:?}, then {second:?}, under {rules:?}");
            assert_eq!(collision(rules, second, first), expected, "{second:?}, then {first:?}, under {rules:?}");
        }
    }
}

/// Folding is followed by a second decomposition in Unicode's definition, and not
/// here. It would have something to do if a character folded to one that can be
/// decomposed, or to a mark that sorts elsewhere. Only the iota below (U+0345)
/// changes its class, and no mark sorts after it.
#[test]
fn folding_leaves_a_name_decomposed() {
    use unicode_normalization::char::canonical_combining_class;
    use unicode_normalization::{UnicodeNormalization as _, is_nfd};

    let class_of = canonical_combining_class;
    let mut folded_ones = 0;
    for character in (char::MIN..=char::MAX).filter(|c| [*c].into_iter().nfd().eq([*c])) {
        assert!(class_of(character) <= class_of('\u{345}'), "{character:?}");
        let folded: String = diogenes_archive_model::case_folded(character).collect();
        if folded.chars().eq([character]) {
            continue;
        }
        folded_ones += 1;
        assert!(is_nfd(&folded), "{character:?} folds to {folded:?}");
        assert!(folded.chars().all(|c| class_of(c) == class_of(character)) || character == '\u{345}', "{character:?} folds to {folded:?}");
    }
    assert!(folded_ones > 1_000, "{folded_ones}");
}

/// Disks formatted otherwise than is usual, which the device probe can find.
#[test]
fn case_and_normalisation_count_apart() {
    let apfs_that_minds_case = DestinationNamingRules { case_sensitive: true, ..MACOS };
    assert_eq!(collision(apfs_that_minds_case, "É", "é"), None);
    assert_eq!(collision(apfs_that_minds_case, "\u{e9}", "e\u{301}"), Some(Some(NormalisationCollision)));
    let folds_case_only = DestinationNamingRules { case_sensitive: false, ..UNIX };
    assert_eq!(collision(folds_case_only, "ß", "SS"), Some(Some(CaseFoldCollision)));
    assert_eq!(collision(folds_case_only, "\u{e9}", "e\u{301}"), None);
}

#[test]
fn folders_are_shared_and_a_file_is_not_a_folder() {
    let mut claims = DestinationNameClaims::new(WINDOWS);
    let mut claim = |path: &[&str], is_folder, ordinal| claims.claim(&named(path), is_folder, ordinal);
    let taken = |with_ordinal, only_because| Err(DestinationNameCollision { with_ordinal, only_because });

    assert_eq!(claim(&["Docs", "a"], false, 0), Ok(()));
    assert_eq!(claim(&["Docs"], true, 1), Ok(()), "its own entry, after one inside it");
    assert_eq!(claim(&["Docs"], true, 2), Ok(()));
    assert_eq!(claim(&["docs", "b"], false, 3), Ok(()), "another spelling of the same folder");
    assert_eq!(claim(&["DOCS", "A"], false, 4), taken(0, Some(CaseFoldCollision)));
    assert_eq!(claim(&["docs"], false, 5), taken(0, Some(CaseFoldCollision)), "a file with a folder's name");
    assert_eq!(claim(&["x"], false, 6), Ok(()));
    assert_eq!(claim(&["x", "y"], false, 7), taken(6, None), "a folder with a file's name");
    assert_eq!(claim(&["x"], true, 8), taken(6, None));
    assert_eq!(claim(&["Docs", "a"], false, 9), taken(0, None), "the first still has it");

    for itself in 10..13 {
        assert_eq!(claim(&[], itself % 2 == 0, itself), Ok(()));
    }
    // Where one component ends is part of the name.
    assert_eq!(claim(&["pq", "r"], false, 13), Ok(()));
    assert_eq!(claim(&["p", "qr"], false, 14), Ok(()));
    assert_eq!(claim(&["pqr"], false, 15), Ok(()));
}

#[test]
fn what_the_rules_made_equal_collides() {
    let mut claims = DestinationNameClaims::new(WINDOWS);
    for (ordinal, name) in ["a?b", "a*b", "a_b", "a_B"].into_iter().enumerate() {
        let claimed = claims.claim(&destination_name(&entry(name), &WINDOWS).unwrap(), false, ordinal as u64);
        let expected = match ordinal {
            0 => Ok(()),
            3 => Err(DestinationNameCollision { with_ordinal: 0, only_because: Some(CaseFoldCollision) }),
            _ => Err(DestinationNameCollision { with_ordinal: 0, only_because: None }),
        };
        assert_eq!(claimed, expected, "{name:?}");
    }
}

/// Against the obvious way to do it: keep every name, and look at them all.
#[test]
fn claims_answer_as_a_list_of_all_names_would() {
    // Two spellings are one name here if their numbers are.
    let spellings = [("a", [0, 0, 0]), ("A", [1, 0, 0]), ("\u{e9}", [2, 2, 2]), ("\u{c9}", [3, 2, 2]), ("e\u{301}", [4, 2, 4]), ("E\u{301}", [5, 2, 4])];
    let mut dice = Dice(0xacce55);
    let (mut free, mut taken) = (0, 0);
    for (which, rules) in [UNIX, MACOS, WINDOWS].into_iter().enumerate() {
        for _ in 0..3_000 {
            let mut claims = DestinationNameClaims::new(rules);
            let mut list: Vec<(Vec<i32>, bool, u64)> = Vec::new();
            for ordinal in 0..12 {
                let picked: Vec<_> = (0..1 + dice.below(3)).map(|_| dice.one_of(&spellings)).collect();
                let is_folder = dice.below(3) == 0;
                let name = named(&picked.iter().map(|(spelling, _)| *spelling).collect::<Vec<_>>());
                let numbers: Vec<i32> = picked.iter().map(|(_, numbers)| numbers[which]).collect();

                let mut expected = Ok(());
                for depth in 1..=numbers.len() {
                    let folder_here = is_folder || depth < numbers.len();
                    match list.iter().find(|(other, ..)| *other == numbers[..depth]) {
                        None => list.push((numbers[..depth].to_vec(), folder_here, ordinal)),
                        Some((_, true, _)) if folder_here => {}
                        Some((.., first)) => {
                            expected = Err(*first);
                            break;
                        }
                    }
                }
                assert_eq!(claims.claim(&name, is_folder, ordinal).map_err(|collision| collision.with_ordinal), expected, "{name:?} in {list:?}");
                *if expected.is_ok() { &mut free } else { &mut taken } += 1;
            }
        }
    }
    assert!(free > 10_000 && taken > 10_000, "{free} free, {taken} taken");
}

#[test]
fn many_names_do_not_collide_by_themselves() {
    let mut claims = DestinationNameClaims::new(MACOS);
    for ordinal in 0..200_000_u64 {
        let folder = format!("folder {}", ordinal % 1_000);
        assert_eq!(claims.claim(&named(&[&folder, &ordinal.to_string()]), false, ordinal), Ok(()));
    }
    assert_eq!(format!("{claims:?}"), format!("DestinationNameClaims {{ rules: {MACOS:?}, claimed: 201000, .. }}"));
}
