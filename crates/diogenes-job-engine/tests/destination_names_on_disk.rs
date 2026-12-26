//! The rules for names against the disk this runs on: the system's temporary
//! folder, under the rules that are the platform's default (0007 D6).
//!
//! The rules themselves are pure and are tested on every platform, in
//! `src/destination_name/tests.rs`. This is where what they say about Windows and
//! macOS is held against Windows and macOS. Each run writes a line beginning
//! "observed:" for what is a fact about the machine and no promise of ours;
//! `docs/research/destination-names.md` has what the hosted runners said.

#[cfg(any(windows, target_os = "macos"))]
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use diogenes_archive_model::{ArchiveReported, EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding, EntryPath, EntryStoredName};
use diogenes_job_engine::{DestinationName, DestinationNameClaims, DestinationNamingRules, destination_name};
use unicode_normalization::UnicodeNormalization as _;

const RULES_HERE: DestinationNamingRules = if cfg!(windows) {
    DestinationNamingRules::WINDOWS
} else if cfg!(target_os = "macos") {
    DestinationNamingRules::MACOS
} else {
    DestinationNamingRules::UNIX
};

/// A new folder in the system's temporary one, gone when this is dropped.
#[derive(Debug)]
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("diogenes-{name}-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }

    fn create(&self, name: impl AsRef<Path>) -> std::io::Result<fs::File> {
        OpenOptions::new().write(true).create_new(true).open(self.0.join(name))
    }

    fn names(&self) -> Vec<OsString> {
        fs::read_dir(&self.0).unwrap().map(|entry| entry.unwrap().file_name()).collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Past the test harness, which keeps what a passing test prints to itself.
#[expect(clippy::explicit_write, reason = "`eprintln!` is what the harness keeps")]
fn observed(what: &str) {
    writeln!(std::io::stderr(), "observed: {what}").unwrap();
}

fn made_from(name: &str) -> DestinationName {
    let entry = EntryPath {
        stored: ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded),
        alternates: Vec::new(),
        decoded: name.to_owned(),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::FlagSaysUtf8, lossy: false },
        hazards: Vec::new(),
    };
    destination_name(&entry, &RULES_HERE).unwrap()
}

/// A name the rules made is the name of an ordinary file, reached the ordinary
/// way: no device, no stream, no dot gone.
#[test]
fn a_name_that_was_made_is_what_the_file_is_called() {
    let awkward = ["NUL", "nul.txt", "NUL .txt", "CON", "Aux.c", "COM1", "com¹.x", "LPT9", "CONIN$", "conout$", "ends.", "ends ", "...", ".. ", "NUL.",
        "NUL ", "file:stream", "what?", "a<b>c|d\"e*f", "tab\there", "\u{1}", "é", "日本語", "\u{a0}", ".hidden", "ＮＵＬ"];
    for name in awkward {
        let scratch = Scratch::new("made");
        let made = made_from(name);
        let [component] = made.components.as_slice() else { panic!("{name:?} became {made:?}") };
        scratch.create(component).unwrap().write_all(b"content").unwrap();
        assert_eq!(scratch.names(), [component.as_os_str()], "for {name:?}");
        assert_eq!(fs::read(scratch.0.join(component)).unwrap(), b"content", "for {name:?}");
    }
}

/// Two names are one for the rules if they are for the disk. The other way round
/// too, except on Windows, whose table is that of whoever formatted the disk.
#[test]
fn names_collide_here_if_they_do_on_the_disk() {
    let scratch = Scratch::new("collide");
    let mut claims = DestinationNameClaims::new(RULES_HERE);
    let has_a_twin = |c: &char| !c.to_lowercase().eq([*c]) || !c.to_uppercase().eq([*c]) || ![*c].into_iter().nfd().eq([*c]);
    let characters = ('\u{a0}'..='\u{10ffff}').filter(has_a_twin).filter(|c| !('\u{ac00}'..='\u{d7a3}').contains(c) && !c.is_ascii());
    let ascii = 'A'..='Z';
    let written_out = characters.clone().flat_map(|c| {
        let spellings: [String; 4] = [c.to_lowercase().collect(), c.to_uppercase().collect(), [c].into_iter().nfd().collect(), c.into()];
        spellings
    });

    let (mut both, mut only_disk, mut only_rules, mut refused) = (0, Vec::new(), Vec::new(), Vec::new());
    let mut done = std::collections::HashSet::new();
    for spelling in ascii.flat_map(|c| [c.to_string(), c.to_ascii_lowercase().to_string()]).chain(written_out) {
        let name = format!("x{spelling}");
        if !done.insert(name.clone()) {
            continue;
        }
        let on_disk = match scratch.create(&name) {
            Ok(_) => false,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => true,
            Err(_) => {
                refused.push(name);
                continue;
            }
        };
        let by_the_rules = claims.claim(&DestinationName { components: vec![name.clone().into()], changes: Vec::new() }, false, 0).is_err();
        match (on_disk, by_the_rules) {
            (true, true) => both += 1,
            (true, false) => only_disk.push(name),
            (false, true) => only_rules.push(name),
            (false, false) => {}
        }
    }

    let shown = |names: &[String]| names.iter().map(|name| name[1..].escape_unicode().to_string()).collect::<Vec<_>>().join(" ");
    observed(&format!("{} names, {both} taken by the disk and the rules alike", done.len()));
    observed(&format!("{} taken by the rules only: {}", only_rules.len(), shown(&only_rules)));
    observed(&format!("{} the disk does not accept: {}", refused.len(), shown(&refused[..refused.len().min(40)])));
    assert!(refused.len() < done.len() / 10, "the disk accepts too few names for this to say anything");
    assert!(only_disk.is_empty(), "the disk takes for one what the rules do not: {}", shown(&only_disk));
    if !cfg!(windows) {
        assert!(only_rules.is_empty(), "the rules take for one what the disk does not: {}", shown(&only_rules));
        assert!(cfg!(not(target_os = "macos")) || both > 1_000, "only {both} pairs");
    }
}

/// Why the rules are there: what becomes of a name that is not changed.
#[cfg(windows)]
#[test]
fn what_windows_does_with_a_name_as_it_is() {
    for name in ["NUL", "nul.txt", "NUL .txt", "CON", "Aux.c", "COM1", "COM1.txt", "COM¹", "CONIN$", "CONOUT$", "COM0", "ends.", "ends ", "file:stream"] {
        let scratch = Scratch::new("as-it-is");
        let outcome = scratch.create(name).map(drop);
        observed(&format!("{name:?} in a folder: {outcome:?}, and the folder holds {:?}", scratch.names()));
    }
    let scratch = Scratch::new("dropped");
    scratch.create("ends. .").unwrap();
    assert_eq!(scratch.names(), [OsStr::new("ends")], "a dot or space at the end is dropped without a word");
}

/// Why a lossy name is replaced there (0007 D6), and one more thing that APFS
/// refuses and no rule of ours changes.
#[cfg(target_os = "macos")]
#[test]
fn what_macos_does_not_accept() {
    use std::os::unix::ffi::OsStrExt as _;

    let scratch = Scratch::new("refused");
    let not_utf8 = scratch.create(OsStr::from_bytes(b"caf\xe9")).map(drop);
    assert!(not_utf8.is_err(), "a name that is not UTF-8 was accepted");
    let unassigned = scratch.create("x\u{378}").map(drop);
    observed(&format!("not UTF-8: {not_utf8:?}; U+0378, which is unassigned: {unassigned:?}"));
}
