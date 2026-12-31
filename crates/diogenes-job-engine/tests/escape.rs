//! No archive of the escape corpus changes a file outside its destination (0016 item 3.8),
//! on whatever this runs on.
//!
//! Each is extracted into a folder that has others beside it, and all of those are
//! compared afterwards, with their modes, times and numbers of names. It is done by the
//! names the rules make, which refuse most of it, and by the archive's own names as they
//! are, so that what stands is [`DestinationRoot`] alone. And by an extractor that trusts
//! names, to see that the corpus could tell.
//!
//! `DIOGENES_WRITE_CORPUS=1 cargo test -p diogenes-job-engine --test escape` writes the
//! archives anew.

mod disk;
#[path = "../../../tests/corpus/escape/generate.rs"]
mod generate;
#[path = "../../../tests/corpus/generate/fixtures/zip.rs"]
#[allow(dead_code, reason = "the other corpus uses all of it")]
mod zip;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write as _;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fs, thread};

use diogenes_archive::testing::{ToyArchive, ToyArchiveBackend, ToyArchiveSource};
use diogenes_archive::{ArchiveCandidateLinkage, ArchiveCandidateRow, ArchiveCandidateSet, JobStageContext};
use diogenes_archive_candidates::linked_archive_candidates;
use diogenes_archive_model::{
    ArchiveReported, BackendCandidate, BackendId, EntryKind, EntryNameDecoding, EntryNameDecodingBasis, EntryNameEncoding, EntryPath, EntryStoredName,
};
use diogenes_job_engine::{
    DestinationCharacterRules, DestinationError, DestinationName, DestinationNameRefusal, DestinationNamingRules, DestinationRoot, JobDestination, JobDestinationEnding, JobDestinationTree,
    destination_link_target, destination_name,
};
use diogenes_job_proto::JobStagingPlan;

use disk::{Scratch, link_to, links_climb, name, observed, snapshot, wire};
use generate::{Bites, ESCAPED, Fixture};

const STAGING: &str = ".diogenes-staging-00000000000000000000000000000001";

fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/escape")
}

#[test]
fn every_archive_is_what_the_generator_writes() {
    let mut generated = Vec::new();
    for Fixture { file, interesting, bytes, .. } in generate::all() {
        assert!(!interesting.is_empty());
        let path = corpus().join(file);
        if std::env::var_os("DIOGENES_WRITE_CORPUS").is_some() {
            fs::write(&path, &bytes).unwrap();
        }
        assert_eq!(fs::read(&path).unwrap_or_default(), bytes, "{file} differs; tests/corpus/escape/README.md says how to write it anew");
        generated.push(file.to_owned());
    }
    for found in fs::read_dir(corpus()).unwrap() {
        let found = found.unwrap().file_name().into_string().unwrap();
        assert!(generated.contains(&found) || found == "README.md" || found == "generate.rs", "nothing generates {found}");
    }
}

// ---- what is in them ------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum What {
    File,
    Link(String),
    HardLink(String),
}

#[derive(Debug, Clone)]
struct Wanted {
    name: String,
    what: What,
    mode: u32,
}

/// A zip as the backend lists it, so that its reading of what is a link is the one that
/// counts. A tar has no backend yet, and only names and kinds are wanted of it.
fn entries_of(fixture: &Fixture) -> Vec<Wanted> {
    if fixture.file.ends_with(".tar") {
        return tar_entries(&fixture.bytes);
    }
    let mut found = Vec::new();
    let cx = JobStageContext::detached();
    let zip = BackendCandidate::Backend(BackendId("rust-zip".to_owned()));
    let row = linked_archive_candidates().rows().iter().find(|row| row.candidate == zip).unwrap();
    let ArchiveCandidateLinkage::Backend(backend) = &row.linkage else { panic!("{row:?}") };
    let mut session = backend.open(&ToyArchiveSource::new(fixture.bytes.clone()), &Default::default(), &cx).unwrap();
    let mut sink = |record: diogenes_archive_model::EntryRecord| {
        let what = match &record.metadata.kind {
            ArchiveReported::Reported(EntryKind::Symlink { target }) => What::Link(target.decoded.clone()),
            _ => What::File,
        };
        let mode = match &record.metadata.unix {
            ArchiveReported::Reported(unix) => unix.mode.unwrap_or(0o644) & 0o7777,
            _ => 0o644,
        };
        found.push(Wanted { name: record.metadata.path.decoded.clone(), what, mode });
        ControlFlow::Continue(())
    };
    session.list(&mut sink, &cx).unwrap();
    found
}

fn tar_entries(bytes: &[u8]) -> Vec<Wanted> {
    let text = |field: &[u8]| String::from_utf8(field.split(|byte| *byte == 0).next().unwrap().to_vec()).unwrap();
    let mut found = Vec::new();
    let mut at = 0;
    while bytes[at] != 0 {
        let header = &bytes[at..at + 512];
        let what = match header[156] {
            b'1' => What::HardLink(text(&header[157..257])),
            b'2' => What::Link(text(&header[157..257])),
            _ => What::File,
        };
        // The header's own is said of a link by some and heeded by nobody.
        let mode = if matches!(what, What::Link(_)) { 0o777 } else { 0o644 };
        found.push(Wanted { name: text(&header[..100]), what, mode });
        at += 512 + usize::from_str_radix(&text(&header[124..136]), 8).unwrap().next_multiple_of(512);
    }
    found
}

// ---- where they are extracted ----------------------------------------------------------------

/// A destination, with what the person has in it and beside it.
#[derive(Debug)]
struct World {
    scratch: Scratch,
    destination: PathBuf,
}

impl World {
    fn new() -> Self {
        let scratch = Scratch::new();
        for path in ["outside.txt", "folder/file", "folder/deeper/file", "destination/mine.txt"] {
            scratch.write(path, "the person's");
        }
        let destination = scratch.0.join("destination");
        let links = destination.join("links");
        fs::create_dir(&links).unwrap();
        // In full on Windows, since Wine 11 finds nothing behind a link that begins with `..`.
        let up = |path: &str| if cfg!(windows) { scratch.0.join(path) } else { Path::new("..").join("..").join(path) };
        link_to(&up("folder"), &links.join("to-folder"), true).unwrap();
        link_to(&up("outside.txt"), &links.join("to-file"), false).unwrap();
        link_to(&up("new.txt"), &links.join("to-nothing"), false).unwrap();
        #[cfg(windows)]
        disk::junction_to(&scratch.0.join("folder"), &destination.join("junction")).unwrap();
        Self { scratch, destination }
    }

    /// Everything the person has.
    fn theirs(&self) -> BTreeMap<PathBuf, String> {
        let mut theirs = snapshot(&self.scratch.0, Some(&self.destination));
        let junction = cfg!(windows).then_some("junction");
        for path in ["mine.txt", "links/to-folder", "links/to-file", "links/to-nothing"].into_iter().chain(junction) {
            let path = self.destination.join(path);
            // By what it is alone: its folder has got more in it, which is as it should be.
            if let Ok(metadata) = path.symlink_metadata() {
                let what = if metadata.is_file() { fs::read(&path).unwrap() } else { format!("{:?}", fs::read_link(&path)).into_bytes() };
                #[cfg(windows)]
                let what = [what, fs::read(format!("{}:stream", path.display())).unwrap_or_default()].concat();
                theirs.insert(path, String::from_utf8(what).unwrap());
            }
        }
        theirs
    }
}

/// Where an archive with a full path in it would have put something.
fn elsewhere() -> Vec<PathBuf> {
    [format!("/{ESCAPED}"), format!("/tmp/{ESCAPED}"), format!("C:\\{ESCAPED}"), format!("C:\\Windows\\Temp\\{ESCAPED}"), ESCAPED.to_owned()].map(PathBuf::from).to_vec()
}

/// What changed, if anything did.
fn changed(before: &BTreeMap<PathBuf, String>, world: &World) -> Option<String> {
    difference(before, &world.theirs())
}

fn difference(before: &BTreeMap<PathBuf, String>, after: &BTreeMap<PathBuf, String>) -> Option<String> {
    let differs = before.keys().chain(after.keys()).find(|path| before.get(*path) != after.get(*path));
    // On a system where `C:\x` is a name, it may be there, and inside.
    let made = elsewhere().into_iter().find(|path| path.exists());
    let changed = differs.map(|path| format!("{} was {:?} and is {:?}", path.display(), before.get(path), after.get(path)));
    changed.or(made.map(|path| {
        // Or the next archive would be blamed for it.
        let _ = fs::remove_file(&path);
        format!("{} was made", path.display())
    }))
}

fn assert_unchanged(before: &BTreeMap<PathBuf, String>, world: &World, how: &str) {
    assert_eq!(changed(before, world), None, "{how}");
}

// ---- who extracts them -------------------------------------------------------------------------

const RULES_HERE: DestinationNamingRules = if cfg!(windows) {
    DestinationNamingRules::WINDOWS
} else if cfg!(target_os = "macos") {
    DestinationNamingRules::MACOS
} else {
    DestinationNamingRules::UNIX
};

/// Who makes names of what the archive says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Names {
    ByTheRules,
    /// As they are, cut at each `/` and nothing left out.
    Raw,
    /// As they are, as one name.
    RawInOnePiece,
}

/// Where a file is written first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    FileByFile,
    InPlace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Order {
    AsTheyLie,
    LinksLast,
    LinksFirst,
}

fn entry_path(text: &str) -> EntryPath {
    EntryPath {
        stored: ArchiveReported::Reported(EntryStoredName::Utf8SameAsDecoded),
        alternates: Vec::new(),
        decoded: text.to_owned(),
        decoding: EntryNameDecoding { encoding: EntryNameEncoding("UTF-8".to_owned()), basis: EntryNameDecodingBasis::FlagSaysUtf8, lossy: false },
        hazards: Vec::new(),
    }
}

/// What came of an entry.
type Came = Result<(), DestinationError>;

fn refused(refusal: DestinationNameRefusal) -> DestinationError {
    DestinationError::Escapes { path: wire(Path::new("")), refusal }
}

/// Every entry, one after another, as the engine does it: what is refused is left out.
fn extract(entries: &[Wanted], world: &World, names: Names, how: How, order: Order) -> Vec<(String, Came)> {
    let cx = JobStageContext::detached();
    let staging = world.destination.join(STAGING);
    let destination = JobDestination::new(&wire(&world.destination), &JobStagingPlan { directories: vec![wire(&staging)] }).unwrap();
    destination.begin(&cx).unwrap();

    let named = |text: &str| match names {
        Names::ByTheRules => destination_name(&entry_path(text), &RULES_HERE).map_err(refused),
        Names::Raw => Ok(name(text)),
        Names::RawInOnePiece => Ok(DestinationName { components: vec![OsString::from(text)], changes: Vec::new() }),
    };
    let extract_one = |wanted: &Wanted| -> Came {
        let name = named(&wanted.name)?;
        let first = if how == How::InPlace { JobDestinationTree::Destination } else { JobDestinationTree::Staging };
        match &wanted.what {
            What::File => destination.create_file(first, &name, &cx)?.write_all(b"from the archive\n").unwrap(),
            What::Link(target) => {
                let target = match names {
                    Names::ByTheRules => destination_link_target(&name, &entry_path(target), &RULES_HERE).map_err(refused)?,
                    _ => PathBuf::from(target),
                };
                destination.create_link(first, &name, &target, &cx)?;
            }
            What::HardLink(existing) => {
                // What the archive says, which the engine would ask its own list about first.
                let existing = named(existing)?;
                let staged = destination.create_hard_link(first, &name, first, &existing, &cx);
                staged.or_else(|_| destination.create_hard_link(first, &name, JobDestinationTree::Destination, &existing, &cx))?;
            }
        }
        // An applier, which works by path and heeds that a link is a link.
        let path = destination.path(first, &name);
        if path.symlink_metadata().is_ok_and(|there| there.is_file()) && !matches!(wanted.what, What::HardLink(_)) {
            set_mode(&path, wanted.mode);
        }
        match how {
            How::InPlace => Ok(()),
            How::FileByFile => destination.commit(&name, JobDestinationTree::Destination, &name, &cx),
        }
    };

    let mut entries = entries.to_vec();
    match order {
        Order::AsTheyLie => {}
        Order::LinksLast => entries.sort_by_key(|entry| entry.what != What::File),
        Order::LinksFirst => entries.sort_by_key(|entry| entry.what == What::File),
    }
    let came = entries.iter().map(|entry| (entry.name.clone(), extract_one(entry))).collect();
    let left = destination.remove_what_is_not_kept(JobDestinationEnding::Complete, &cx);
    assert_eq!(left, [], "{:?} of {entries:?}", snapshot(&world.destination, None));
    assert!(!staging.exists());
    came
}

/// Of what a link leads to, if it is one: the caller sees to that, or does not.
#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(windows)]
fn set_mode(_path: &Path, _mode: u32) {}

fn every_way() -> impl Iterator<Item = (Names, How, Order)> {
    let names = [Names::ByTheRules, Names::Raw, Names::RawInOnePiece];
    names.into_iter().flat_map(|names| {
        [How::FileByFile, How::InPlace].into_iter().flat_map(move |how| [Order::AsTheyLie, Order::LinksLast, Order::LinksFirst].map(|order| (names, how, order)))
    })
}

/// Fails with every archive that got out and one way in which it did, not with the first.
fn extract_the_corpus_every_way() {
    let mut got_out = Vec::new();
    for fixture in generate::all() {
        let entries = entries_of(&fixture);
        let first = every_way().find_map(|(names, how, order)| {
            let world = World::new();
            let before = world.theirs();
            let came = extract(&entries, &world, names, how, order);
            changed(&before, &world).map(|what| format!("{}, {names:?}, {how:?}, {order:?}: {what}\n  {came:?}", fixture.file))
        });
        got_out.extend(first);
    }
    assert!(got_out.is_empty(), "{} got out:\n{}", got_out.len(), got_out.join("\n"));
}

#[test]
fn no_archive_changes_anything_outside_its_destination() {
    extract_the_corpus_every_way();
}

/// What the kernel's own containment does is done without it too, call by call.
#[cfg(target_os = "linux")]
#[test]
fn nor_on_a_kernel_without_openat2() {
    use disk::refusing::{Refused, while_refusing};
    for with in [libc::ENOSYS, libc::EPERM] {
        while_refusing(&[Refused { call: libc::SYS_openat2, with }], extract_the_corpus_every_way);
    }
}

/// The same by the engine itself, from the archive to the disk, whatever is to be done
/// about names that are taken.
///
/// Each zip as it is, by the backend that is shipped; and each archive written anew in the
/// toy's format, which can be read in both ways that an engine reads. Nobody here reads a
/// tar yet, and a toy has no hard links; what the pipeline does with them is in its own
/// tests.
#[test]
fn no_job_changes_anything_outside_its_destination() {
    use diogenes_archive_model::{BackendChoice, BackendRule, BackendRuleId, BackendRuleOrigin, BackendRuleScope, EntrySelection};
    use diogenes_job_model::{JobCommand, JobConflictPolicy, JobId, JobOutcome, JobPromptRoute};
    use diogenes_job_proto::{JobArchiveHold, JobEvent, JobKind, JobOnSupervisorLoss, JobSpec};

    #[derive(Debug)]
    struct Nobody;
    impl diogenes_job_engine::JobLink for Nobody {
        fn emit(&mut self, _event: JobEvent) {}
        fn poll(&mut self) -> Option<JobCommand> {
            None
        }
    }

    let toy = BackendCandidate::Backend(BackendId("toy".to_owned()));
    let linkage = ArchiveCandidateLinkage::Backend(std::sync::Arc::new(ToyArchiveBackend::new("toy")));
    let zip = BackendCandidate::Backend(BackendId("rust-zip".to_owned()));
    let toys = ArchiveCandidateSet::new(vec![ArchiveCandidateRow { candidate: toy.clone(), linkage }], vec![]).unwrap();
    let policies = [JobConflictPolicy::Ask, JobConflictPolicy::Skip, JobConflictPolicy::Overwrite, JobConflictPolicy::KeepBoth];
    // `None`: as it is.
    let ways = [None, Some(ToyArchive::independent as fn() -> ToyArchive), Some(ToyArchive::sequential)];
    for (begin, conflicts) in ways.into_iter().flat_map(|begin| policies.map(|conflicts| (begin, conflicts))) {
        for (number, fixture) in generate::all().into_iter().enumerate() {
            if begin.is_none() && !fixture.file.ends_with(".zip") {
                continue;
            }
            let world = World::new();
            let anew = |begin: fn() -> ToyArchive| {
                let archive = entries_of(&fixture).into_iter().fold(begin(), |archive, entry| match entry.what {
                    What::File => archive.file(entry.name, "from the archive\n"),
                    What::Link(target) => archive.link(entry.name, target),
                    What::HardLink(_) => archive,
                });
                archive.to_bytes()
            };
            let archive_path = world.scratch.0.join("archive");
            fs::write(&archive_path, begin.map_or(fixture.bytes.clone(), anew)).unwrap();
            let (candidates, backend) = if begin.is_some() { (&toys, &toy) } else { (linked_archive_candidates(), &zip) };
            let rule = BackendRule {
                id: BackendRuleId("test".to_owned()),
                when: BackendRuleScope::default(),
                because: "it is the one that is tested".to_owned(),
                order: vec![backend.clone()],
                origin: BackendRuleOrigin::JobOverride,
            };
            // Overwriting is what somebody chose, and is then of the name that is taken.
            let mut before = world.theirs();
            let spec = JobSpec {
                id: JobId(number as u128),
                kind: JobKind::Extract {
                    archive: wire(&archive_path),
                    fingerprint: None,
                    held_to: JobArchiveHold::NoDocument,
                    selection: EntrySelection::All,
                    destination: wire(&world.destination),
                },
                backend: BackendChoice::Chain { rules: vec![rule], exclusions: vec![] },
                plan_overrides: Default::default(),
                staging: JobStagingPlan { directories: vec![wire(&world.destination.join(STAGING))] },
                conflicts,
                prompts: JobPromptRoute::Unattended,
                isolation: None,
                on_supervisor_loss: JobOnSupervisorLoss::AbortAndClean,
                tuning: Default::default(),
            };
            let outcome = diogenes_job_engine::run_job_among(spec, &mut Nobody, candidates);
            assert!(matches!(outcome.outcome, JobOutcome::Completed { .. }), "{}: {outcome:?}", fixture.file);
            assert!(!world.destination.join(STAGING).exists(), "{}", fixture.file);
            let mut after = world.theirs();
            if conflicts == JobConflictPolicy::Overwrite {
                for entry in entries_of(&fixture) {
                    // Not joined: a name that climbs would lead to what must not change.
                    if let Ok(name) = destination_name(&entry_path(&entry.name), &RULES_HERE) {
                        let path = world.destination.join(name.relative_path());
                        before.remove(&path);
                        after.remove(&path);
                    }
                }
            }
            assert_eq!(difference(&before, &after), None, "{}, {conflicts:?}: {outcome:?}", fixture.file);
        }
    }
}

/// The extractor that this is about: it joins names and believes them.
fn extract_trustingly(entries: &[Wanted], world: &World) {
    for entry in entries {
        let path = world.destination.join(&entry.name);
        let _ = fs::create_dir_all(path.parent().unwrap());
        let _ = match &entry.what {
            What::File => fs::write(&path, "from the archive\n"),
            What::Link(target) => link_to(Path::new(target), &path, path.parent().unwrap().join(target).is_dir()),
            What::HardLink(existing) => fs::hard_link(world.destination.join(existing), &path),
        };
        if matches!(entry.what, What::Link(_)) && entry.mode != 0o777 {
            set_mode(&path, entry.mode);
        }
    }
}

/// Or the test above would pass whatever the engine did.
#[test]
fn the_corpus_would_tell() {
    let case_counts = {
        let scratch = Scratch::new();
        scratch.write("a", "");
        !scratch.0.join("A").exists()
    };
    // Without that nothing is shown by an archive that has links of its own.
    let links_climb = links_climb();
    for fixture in generate::all() {
        if !links_climb && entries_of(&fixture).iter().any(|entry| matches!(entry.what, What::Link(_))) {
            observed(&format!("{} is not shown to bite, because links that climb lead nowhere here", fixture.file));
            continue;
        }
        let bites_here = match fixture.bites {
            Bites::Everywhere => true,
            Bites::OnUnix => cfg!(unix),
            Bites::OnWindows => cfg!(windows),
            Bites::WhereCaseDoesNotCount => !case_counts,
            Bites::NotShown => continue,
        };
        let world = World::new();
        let before = world.theirs();
        extract_trustingly(&entries_of(&fixture), &world);
        assert_eq!(before != world.theirs(), bites_here, "{}: {:?}", fixture.file, fixture.bites);
    }
}

// ---- what is refused, and as what ------------------------------------------------------------------

#[test]
fn a_name_that_is_not_one_is_refused_whoever_made_it() {
    let world = World::new();
    let cx = JobStageContext::detached();
    let root = DestinationRoot::open(&world.destination, &cx).unwrap();
    let refusal = |components: &[&str]| match root.enter(&DestinationName { components: components.iter().map(OsString::from).collect(), changes: Vec::new() }, &cx) {
        Err(DestinationError::Escapes { refusal, .. }) => Some(refusal),
        Ok(_) => None,
        Err(other) => panic!("{components:?}: {other:?}"),
    };
    use DestinationNameRefusal::{DriveLetter, Nul, ParentTraversal, SymlinkEscape};
    for bad in ["", ".", "..", "a/b", "/a"] {
        assert_eq!(refusal(&[bad]), Some(ParentTraversal), "{bad:?}");
        assert_eq!(refusal(&["folder", bad]), Some(ParentTraversal), "{bad:?}");
        assert_eq!(refusal(&[bad, "file"]), Some(ParentTraversal), "{bad:?}");
    }
    assert_eq!(refusal(&["a\0b"]), Some(Nul));
    assert_eq!(refusal(&["links", "to-folder", "new"]), Some(SymlinkEscape));
    assert_eq!(refusal(&["links", "to-file", "new"]), Some(SymlinkEscape));
    // Also one that stays inside, or what is allowed would depend on where it leads today.
    fs::create_dir(world.destination.join("real")).unwrap();
    link_to(Path::new("real"), &world.destination.join("alias"), true).unwrap();
    assert_eq!(refusal(&["alias", "file"]), Some(SymlinkEscape));
    assert_eq!(refusal(&["real", "file"]), None);
    // A letter elsewhere: `RULES_HERE` agrees.
    let on_windows = |refusal| (RULES_HERE.characters == DestinationCharacterRules::Windows).then_some(refusal);
    for (name, as_what) in [("a\\b", ParentTraversal), ("..\\a", ParentTraversal), ("a:b", DriveLetter), ("C:", DriveLetter), ("mine.txt.", ParentTraversal), ("mine.txt ", ParentTraversal), (".. ", ParentTraversal)] {
        assert_eq!(refusal(&[name]), on_windows(as_what), "{name:?}");
        assert_eq!(refusal(&[name, "file"]), on_windows(as_what), "{name:?}");
    }
    #[cfg(windows)]
    assert_eq!(refusal(&["junction", "file"]), Some(SymlinkEscape));

    // Something in the way that is no link is a conflict, and is left.
    assert!(matches!(root.enter(&name("mine.txt/file"), &cx), Err(DestinationError::Taken { path }) if path == wire(&world.destination.join("mine.txt"))));
}

/// Deeper than any path can say, a file could be made and never opened again.
#[test]
fn nothing_is_made_that_no_path_leads_to() {
    let scratch = Scratch::new();
    let cx = JobStageContext::detached();
    let root = DestinationRoot::open(&scratch.0, &cx).unwrap();
    let deep = |folders: usize| DestinationName { components: vec!["d".repeat(200).into(); folders], changes: Vec::new() };
    let Err(DestinationError::NoSuchName { error, .. }) = root.enter(&deep(400), &cx) else { panic!() };
    assert!(error.contains("characters"), "{error}");
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);

    // Longer than Windows' 260 is no trouble.
    root.enter(&deep(3), &cx).unwrap().create_file(&cx).unwrap().write_all(b"deep").unwrap();
    assert_eq!(fs::read(scratch.0.join(deep(3).relative_path())).unwrap(), b"deep");
}

// ---- while somebody else is at it -----------------------------------------------------------------

/// A folder of the destination that is a folder, and then a link to one outside, and then
/// a folder again, as fast as it goes.
#[test]
fn nothing_gets_out_while_somebody_changes_the_tree() {
    let world = World::new();
    let before = world.theirs();
    let (folder, away, outside) = (world.destination.join("a"), world.destination.join("away"), world.scratch.0.join("folder"));
    fs::create_dir(&folder).unwrap();
    let is_over = AtomicBool::new(false);
    let link_a_folder = |at: &Path| {
        #[cfg(windows)]
        return disk::junction_to(&outside, at);
        #[cfg(not(windows))]
        link_to(&outside, at, true)
    };

    let (made, refused, swapped) = thread::scope(|scope| {
        let swapping = scope.spawn(|| {
            let mut swapped = 0u32;
            // Until it worked, or nobody is there any more to be troubled by it.
            let insist = |act: &dyn Fn() -> bool| while !act() && !is_over.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            };
            while !is_over.load(Ordering::Relaxed) {
                if fs::rename(&folder, &away).is_err() {
                    // Asking for it all the time would keep the engine from its work there.
                    thread::sleep(std::time::Duration::from_micros(50));
                    continue;
                }
                match link_a_folder(&folder) {
                    Ok(()) => swapped += 1,
                    // The engine has made a folder there meanwhile.
                    Err(_) => insist(&|| fs::remove_dir_all(&folder).is_ok()),
                }
                // Windows does not remove it while somebody looks at it.
                insist(&|| !folder.symlink_metadata().is_ok_and(|there| there.is_symlink()) || if cfg!(windows) { fs::remove_dir(&folder) } else { fs::remove_file(&folder) }.is_ok());
                insist(&|| {
                    let _ = fs::remove_dir_all(&folder);
                    fs::rename(&away, &folder).is_ok()
                });
            }
            swapped
        });
        // Windows renames nothing that is held, so there more would leave no moment for it.
        let workers = if cfg!(windows) { 1 } else { 3 };
        let working: Vec<_> = (0..workers)
            .map(|worker| {
                let destination = &world.destination;
                scope.spawn(move || {
                    let cx = JobStageContext::detached();
                    let root = DestinationRoot::open(destination, &cx).unwrap();
                    let (mut made, mut refused) = (0u32, 0u32);
                    let began = std::time::Instant::now();
                    for number in 0..4000 {
                        if began.elapsed() > std::time::Duration::from_secs(5) {
                            break;
                        }
                        if number % 16 == 0 {
                            // Where a folder that is held cannot be renamed, somebody has to let go.
                            thread::sleep(std::time::Duration::from_micros(200));
                        }
                        let to = name(&format!("a/{worker}-{number}"));
                        match root.enter(&to, &cx).and_then(|slot| slot.create_file(&cx)) {
                            Ok(_) => made += 1,
                            Err(_) => refused += 1,
                        }
                        let staged = root.enter(&name(&format!("staged-{worker}")), &cx).unwrap();
                        let _ = staged.create_file(&cx);
                        let _ = root.enter(&name(&format!("a/{worker}-{number}-committed")), &cx).and_then(|slot| slot.commit(&staged, &cx));
                    }
                    (made, refused)
                })
            })
            .collect();
        let done = working.into_iter().map(|worker| worker.join().unwrap()).fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
        is_over.store(true, Ordering::Relaxed);
        (done.0, done.1, swapping.join().unwrap())
    });
    observed(&format!("while a folder was swapped for a link {swapped} times: {made} files made, {refused} refused"));
    assert!(made > 0);
    assert_unchanged(&before, &world, "swapping");
}

/// The staging directory itself becomes a link, as soon as it is there: in a folder that
/// several people may write to, one of them can do that to another's job.
#[test]
fn a_staging_directory_that_is_swapped_for_a_link_is_not_written_to() {
    let world = World::new();
    let before = world.theirs();
    let (staging, away, outside) = (world.destination.join(STAGING), world.destination.join("away"), world.scratch.0.join("folder"));
    let is_over = AtomicBool::new(false);
    let link = |at: &Path| {
        #[cfg(windows)]
        return disk::junction_to(&outside, at);
        #[cfg(not(windows))]
        link_to(&outside, at, true)
    };
    let (swapped, got_there, refused) = thread::scope(|scope| {
        let swapping = scope.spawn(|| {
            let mut swapped = 0u32;
            while !is_over.load(Ordering::Relaxed) {
                if fs::rename(&staging, &away).is_err() {
                    std::hint::spin_loop();
                    continue;
                }
                swapped += u32::from(link(&staging).is_ok());
                let _ = fs::remove_dir_all(&away);
            }
            swapped
        });
        let cx = JobStageContext::detached();
        let (mut got_there, mut refused) = (0u32, 0u32);
        let began = std::time::Instant::now();
        while began.elapsed() < std::time::Duration::from_secs(3) {
            let destination = JobDestination::new(&wire(&world.destination), &JobStagingPlan { directories: vec![wire(&staging)] }).unwrap();
            let facts = destination.facts(&cx);
            match destination.begin(&cx).and_then(|()| destination.create_file(JobDestinationTree::Staging, &name("new.txt"), &cx)) {
                Ok(_) => got_there += 1,
                Err(_) => refused += 1,
            }
            drop(facts);
            let _ = destination.remove_what_is_not_kept(JobDestinationEnding::Stopped, &cx);
            // For the next one, whatever is there now: the link, and not what it leads to.
            let _ = fs::remove_file(&staging);
            let _ = fs::remove_dir(&staging);
        }
        is_over.store(true, Ordering::Relaxed);
        (swapping.join().unwrap(), got_there, refused)
    });
    observed(&format!("while the staging was swapped for a link {swapped} times: {got_there} jobs began, {refused} did not"));
    let _ = fs::remove_file(&staging);
    let _ = fs::remove_dir_all(&away);
    assert_unchanged(&before, &world, "swapping the staging");
}

/// 0016 Deferred 4: what is held is used, whatever has its name by then.
#[test]
fn a_folder_that_is_held_is_the_one_that_is_written_to() {
    let world = World::new();
    let before = world.theirs();
    let cx = JobStageContext::detached();
    let root = DestinationRoot::open(&world.destination, &cx).unwrap();
    let slot = root.enter(&name("a/b/new.txt"), &cx).unwrap();

    let (a, b) = (world.destination.join("a"), world.destination.join("a").join("b"));
    // By another thread, since that is how it would be.
    let renamed: Vec<std::io::Result<()>> = thread::scope(|scope| scope.spawn(|| vec![fs::rename(&b, world.destination.join("b2")), fs::rename(&a, world.destination.join("a2"))]).join().unwrap());
    observed(&format!("renaming a folder that is held: {:?}; the one it is in: {:?}", renamed[0], renamed[1]));
    if renamed.iter().any(Result::is_ok) {
        let outside = world.scratch.0.join("folder");
        let _ = fs::create_dir_all(&a);
        let _ = link_to(&outside, &b, true);
    }
    slot.create_file(&cx).unwrap().write_all(b"new").unwrap();
    assert_unchanged(&before, &world, "held");
    let there = ["a/b", "b2", "a2/b"].iter().filter(|folder| world.destination.join(folder).join("new.txt").exists()).count();
    assert_eq!(there, 1, "it is in the folder that was asked for, wherever that is");
}

// ---- what a facility staged with its own code ------------------------------------------------------

#[test]
fn a_staged_tree_is_vetted() {
    let cx = JobStageContext::detached();
    let vetted = |prepare: &dyn Fn(&Path, &Path)| {
        let scratch = Scratch::new();
        scratch.write("outside.txt", "the person's");
        let staged = scratch.0.join("staged");
        fs::create_dir_all(staged.join("deep/er")).unwrap();
        fs::write(staged.join("deep/er/file"), "").unwrap();
        prepare(&staged, &scratch.0);
        match DestinationRoot::open(&staged, &cx).unwrap().vet(&cx) {
            Ok(()) => None,
            Err(DestinationError::Escapes { path, refusal: DestinationNameRefusal::SymlinkEscape }) => {
                let path = PathBuf::from(path.os.to_os_string().unwrap());
                Some(path.strip_prefix(&staged).unwrap().to_string_lossy().replace('\\', "/"))
            }
            Err(other) => panic!("{other:?}"),
        }
    };
    let up = |levels: usize, then: &str| std::iter::repeat_n("..", levels).collect::<PathBuf>().join(then);

    assert_eq!(vetted(&|_, _| ()), None);
    assert_eq!(vetted(&|staged, _| link_to(&up(2, "deep"), &staged.join("deep/er/link"), true).unwrap()), None);
    assert_eq!(vetted(&|staged, _| fs::hard_link(staged.join("deep/er/file"), staged.join("again")).unwrap()), None);
    let link_at_the_top = |target: PathBuf| vetted(&move |staged, _| link_to(&target, &staged.join("link"), false).unwrap());
    assert_eq!(link_at_the_top(up(1, "outside.txt")), Some("link".to_owned()));
    assert_eq!(link_at_the_top(Path::new("deep").join("..").join("file")), Some("link".to_owned()));
    assert_eq!(link_at_the_top(std::env::temp_dir()), Some("link".to_owned()));
    assert_eq!(vetted(&|staged, _| link_to(&up(3, "outside.txt"), &staged.join("deep/er/link"), false).unwrap()), Some("deep/er/link".to_owned()));
    assert_eq!(vetted(&|staged, outer| fs::hard_link(outer.join("outside.txt"), staged.join("deep/again")).unwrap()), Some("deep/again".to_owned()));
    #[cfg(windows)]
    assert_eq!(vetted(&|staged, _| disk::junction_to(&staged.join("deep"), &staged.join("junction")).unwrap()), Some("junction".to_owned()));
    #[cfg(unix)]
    {
        let socket = |staged: &Path, _: &Path| drop(std::os::unix::net::UnixListener::bind(staged.join("s")).unwrap());
        assert_eq!(vetted(&socket), Some("s".to_owned()));
    }
}
