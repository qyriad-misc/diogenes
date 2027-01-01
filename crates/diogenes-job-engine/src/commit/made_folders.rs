//! The folders that a job made in a tree, and taking back those that nothing came of
//! (0008 §4, "Directories"; 0036 §5).
//!
//! An archive of 1.5 MB can have 380,000 of them made, each 1900 deep. So what is
//! remembered of one is its name and which one it lies in, and not its path; and to remove
//! them nobody goes to each from the top. The way down is held open, folder by folder, and
//! each is removed by its name in the one above it. What is held was reached without going
//! through a link, so nothing that is done to the tree meanwhile leads a removal elsewhere.
//!
//! Only empty folders go, and the system sees to that: whoever put something into one in the
//! meantime keeps it. What nobody can tell is an *empty* folder that somebody made in the
//! very place of one that they had removed. It has nothing of its own to know it by: ext4
//! gives the number of a removed folder to the next one, and FAT numbers the same folder anew.

use std::collections::HashMap;
use std::collections::hash_map::{Entry, RandomState};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::hash::{BuildHasher as _, Hasher as _};
use std::io;
use std::path::{Path, PathBuf};

use diogenes_job_model::JobSyscall;

use super::held::{FolderStep, HeldFolder};
use super::remove::Removing;
use crate::DestinationNamingRules;
use crate::destination_name::NameDifferencesIgnored;

/// Which folder: how many were remembered before it, so that each has a greater number than
/// the one it lies in.
type FolderNumber = u32;

/// The tree itself, which is no folder in it.
const THE_TREE: FolderNumber = FolderNumber::MAX;

/// On the way down as many of the last folders are held as this, and above them each one
/// whose depth is a multiple of it. So a way of two thousand folders takes a hundred
/// descriptors, where a process may have 256 (macOS), and coming back up each folder is
/// opened once more at the most.
const HELD_AT_A_TIME: usize = 32;

/// The folders that one job has made in one tree, and what is known of those on the way.
pub(super) struct MadeFolders {
    rules: DestinationNamingRules,
    folders: Vec<MadeFolder>,
    /// By a hash of the folder it lies in and of its name, without what does not count here.
    /// Keyed anew for each job, as `DestinationNameClaims` is and for the same reason. If two
    /// are taken for one all the same, one of them stays behind.
    numbers: HashMap<u64, FolderNumber>,
    keys: RandomState,
}

#[derive(Debug)]
struct MadeFolder {
    lies_in: FolderNumber,
    name: Box<OsStr>,
    /// By this job. If not, it was there, and one of its folders lies in it.
    is_made: bool,
    /// Entries that stand for it: an archive can list a folder more than once.
    entries: u32,
    /// The job put a file or a link into it that has its name for good. Only for what is
    /// said: such a file may be gone again.
    has_something: bool,
}

impl MadeFolders {
    pub(super) fn new(rules: DestinationNamingRules) -> Self {
        Self { rules, folders: Vec::new(), numbers: HashMap::new(), keys: RandomState::new() }
    }

    /// By which rules two names are one. Nothing if a folder has been remembered already.
    pub(super) fn go_by(&mut self, rules: DestinationNamingRules) {
        if self.is_empty() {
            self.rules = rules;
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.folders.is_empty()
    }

    /// All of them. None are left here.
    pub(super) fn taken(&mut self) -> Self {
        std::mem::replace(self, Self::new(self.rules))
    }

    /// Those folders on the way to the last of `components`, and that one, that are as deep
    /// as `depths` says, the topmost being 1, were made just now. How many of them had been before: what
    /// somebody removes while the job is at work is made again.
    pub(super) fn note_made(&mut self, components: &[OsString], depths: &[usize]) -> u64 {
        let mut depths = depths.iter().peekable();
        let mut lies_in = THE_TREE;
        let mut again = 0;
        for (above, name) in components.iter().enumerate() {
            if depths.peek().is_none() {
                break;
            }
            lies_in = self.number_of(lies_in, name);
            if depths.next_if_eq(&&(above + 1)).is_some() {
                again += u64::from(std::mem::replace(&mut self.folders[lies_in as usize].is_made, true));
            }
        }
        again
    }

    /// There is an entry for this folder, so it stays also if nothing is in it. It may be
    /// said before it is said that the folder was made, by another thread.
    pub(super) fn note_listed(&mut self, components: &[OsString]) {
        let folder = components.iter().fold(THE_TREE, |lies_in, name| self.number_of(lies_in, name));
        if let Some(folder) = self.folders.get_mut(folder as usize) {
            folder.entries = folder.entries.saturating_add(1);
        }
    }

    /// Something of the job's is in this folder and has its name for good.
    pub(super) fn note_filled(&mut self, components: &[OsString]) {
        if let Some(folder) = self.find(components) {
            self.folders[folder as usize].has_something = true;
        }
    }

    pub(super) fn is_made(&self, components: &[OsString]) -> bool {
        self.find(components).is_some_and(|folder| self.folders[folder as usize].is_made)
    }

    fn find(&self, components: &[OsString]) -> Option<FolderNumber> {
        if self.is_empty() {
            return None;
        }
        let found = components.iter().try_fold(THE_TREE, |lies_in, name| self.numbers.get(&self.key(lies_in, name)).copied());
        found.filter(|folder| *folder != THE_TREE)
    }

    fn number_of(&mut self, lies_in: FolderNumber, name: &OsStr) -> FolderNumber {
        match self.numbers.entry(self.key(lies_in, name)) {
            Entry::Occupied(known) => *known.get(),
            Entry::Vacant(new) => {
                let number = FolderNumber::try_from(self.folders.len()).ok().filter(|number| *number != THE_TREE).expect("four thousand million folders do not fit into memory");
                self.folders.push(MadeFolder { lies_in, name: name.into(), is_made: false, entries: 0, has_something: false });
                *new.insert(number)
            }
        }
    }

    fn key(&self, lies_in: FolderNumber, name: &OsStr) -> u64 {
        let mut form = Vec::with_capacity(name.len());
        NameDifferencesIgnored::by(&self.rules).append_form(name.as_encoded_bytes(), &mut form);
        let mut hasher = self.keys.build_hasher();
        hasher.write_u32(lies_in);
        hasher.write(&form);
        hasher.finish()
    }

    /// Removes the folders in `tree` that this job made and that are empty, the deepest
    /// first; those that an entry stands for only if `listed_too`. Stops if `removing` says
    /// that the job is to. Returns what there is to say of those that stay.
    pub(super) fn take_back(self, tree: &HeldFolder, path: &Path, listed_too: bool, removing: &Removing<'_>) -> FoldersLeft {
        let Self { mut folders, numbers, .. } = self;
        drop(numbers);

        // Which lie in which, the other way round, without those in which there is nothing
        // to remove. From the last one up, so that whatever lies in a folder has been seen
        // before it.
        let mut inner = vec![Inner::default(); folders.len()];
        let mut topmost = None;
        for number in (0..folders.len()).rev() {
            let MadeFolder { lies_in, is_made, entries, .. } = folders[number];
            if is_made && entries > 0 && !listed_too {
                folders[number].is_made = false;
                if let Some(above) = folders.get_mut(lies_in as usize) {
                    above.has_something = true;
                }
            }
            if folders[number].is_made || inner[number].first.is_some() {
                let first = if lies_in == THE_TREE { &mut topmost } else { &mut inner[lies_in as usize].first };
                inner[number].beside = first.replace(number as FolderNumber);
            }
        }

        let the_tree = OnTheWay { number: THE_TREE, held: None, next: topmost, something_stays: false };
        let mut walk = Walk { tree, path: path.to_owned(), folders: &folders, way: vec![the_tree], is_gone: vec![false; folders.len()], left: FoldersLeft::default(), removing };
        while let Some(here) = walk.way.last_mut()
            && !removing.is_to_stop()
        {
            if let Some(number) = here.next {
                let Inner { first, beside } = inner[number as usize];
                here.next = beside;
                match first {
                    Some(first) => walk.go_into(number, first),
                    None => walk.remove(number),
                }
                continue;
            }
            let Some(OnTheWay { number, held, something_stays, .. }) = walk.way.pop() else { break };
            // Before it is removed: Windows removes nothing that is held.
            drop(held);
            if number == THE_TREE {
                break;
            }
            walk.path.pop();
            if something_stays || !folders[number as usize].is_made {
                walk.something_stays();
            } else {
                walk.remove(number);
            }
        }

        // Whatever was in a folder that is not there any more went with it, and nobody looked for it.
        let Walk { mut is_gone, mut left, .. } = walk;
        for (number, folder) in folders.iter().enumerate() {
            is_gone[number] |= is_gone.get(folder.lies_in as usize).is_some_and(|is_gone| *is_gone);
            if is_gone[number] && folder.is_made {
                left.gone += 1;
                left.entries_gone += u64::from(folder.entries);
            }
        }
        left
    }
}

/// How many, since there may be a great many.
impl fmt::Debug for MadeFolders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MadeFolders").field("rules", &self.rules).field("folders", &self.folders.len()).finish_non_exhaustive()
    }
}

/// What lies in a folder: the first, and with each the one after it.
#[derive(Debug, Clone, Copy, Default)]
struct Inner {
    first: Option<FolderNumber>,
    beside: Option<FolderNumber>,
}

/// Going through a tree from each folder into the next deeper one, and back.
#[derive(Debug)]
struct Walk<'w> {
    tree: &'w HeldFolder,
    /// Of the last on the way, for messages.
    path: PathBuf,
    folders: &'w [MadeFolder],
    /// From the tree itself down to where this is now.
    way: Vec<OnTheWay>,
    /// By number: it is not where it was made, whoever saw to that.
    is_gone: Vec<bool>,
    left: FoldersLeft,
    removing: &'w Removing<'w>,
}

#[derive(Debug)]
struct OnTheWay {
    number: FolderNumber,
    /// `None` for the tree itself, and for one that was let go of on the way down.
    held: Option<HeldFolder>,
    /// Of those in it, which has its turn after this.
    next: Option<FolderNumber>,
    /// So that it is not empty.
    something_stays: bool,
}

impl Walk<'_> {
    fn go_into(&mut self, number: FolderNumber, first: FolderNumber) {
        if !self.hold() {
            return;
        }
        let path = self.path.join(&*self.folders[number as usize].name);
        let Some(held) = self.step(self.way.len() - 1, number, &path) else { return };
        self.way.push(OnTheWay { number, held: Some(held), next: Some(first), something_stays: false });
        self.path = path;

        let depth = self.way.len() - 1;
        if let Some(above) = depth.checked_sub(HELD_AT_A_TIME)
            && above % HELD_AT_A_TIME != 0
        {
            self.way[above].held = None;
        }
    }

    /// The folder `number`, in the last on the way, if it is empty.
    fn remove(&mut self, number: FolderNumber) {
        if !self.hold() {
            return;
        }
        let MadeFolder { name, has_something, .. } = &self.folders[number as usize];
        let path = self.path.join(&**name);
        let here = self.held(self.way.len() - 1);
        let Err(error) = self.removing.remove(&path, || here.remove_folder(name)) else {
            self.is_gone[number as usize] = true;
            return;
        };
        match error.kind() {
            // Somebody was quicker, or has moved it: then it is where they want it.
            io::ErrorKind::NotFound => {
                self.is_gone[number as usize] = true;
                return;
            }
            // POSIX lets a system say the second.
            io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::AlreadyExists if *has_something => {}
            io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::AlreadyExists => self.left.filled.add(path),
            io::ErrorKind::NotADirectory => {
                self.is_gone[number as usize] = true;
                self.left.replaced.add(path);
            }
            _ => self.left.refuse(path, error),
        }
        self.something_stays();
    }

    fn something_stays(&mut self) {
        if let Some(here) = self.way.last_mut() {
            here.something_stays = true;
        }
    }

    /// Has the last on the way held. If it was let go of, it is gone into again from the next
    /// one above it that is held. `false`: it is not there any more, and the way ends above
    /// what is missing.
    fn hold(&mut self) -> bool {
        let last = self.way.len() - 1;
        let is_held = |depth: &usize| *depth == 0 || self.way[*depth].held.is_some();
        let nearest = (0..=last).rev().find(is_held).unwrap_or(0);
        for depth in nearest + 1..=last {
            let path = self.path.ancestors().nth(last - depth).unwrap_or(&self.path).to_owned();
            let Some(held) = self.step(depth - 1, self.way[depth].number, &path) else {
                self.way.truncate(depth);
                self.path = path.parent().map(Path::to_owned).unwrap_or_default();
                return false;
            };
            self.way[depth].held = Some(held);
        }
        true
    }

    /// Only after [`hold`](Self::hold), or for what is known to be held.
    fn held(&self, depth: usize) -> &HeldFolder {
        self.way[depth].held.as_ref().unwrap_or(self.tree)
    }

    /// Into the folder `number`, in the one that is held at `depth`; not through a link.
    fn step(&mut self, depth: usize, number: FolderNumber, path: &Path) -> Option<HeldFolder> {
        let above = self.held(depth);
        match self.removing.call(JobSyscall::Open, path, || above.step_to_remove(&self.folders[number as usize].name)) {
            Ok(FolderStep::Folder(folder)) => return Some(folder),
            Ok(FolderStep::Missing) => {
                self.is_gone[number as usize] = true;
                return None;
            }
            Ok(FolderStep::Link | FolderStep::NotAFolder) => {
                self.is_gone[number as usize] = true;
                self.left.replaced.add(path.to_owned());
            }
            Err(error) => self.left.refuse(path.to_owned(), error),
        }
        self.way[depth].something_stays = true;
        None
    }
}

/// Folders that a job made and could not take back, by why.
#[derive(Debug, Default)]
pub(super) struct FoldersLeft {
    /// Not empty, and the job put nothing into them.
    filled: SomeFolders,
    /// What has their name now is no folder.
    replaced: SomeFolders,
    refused: SomeFolders,
    /// Those that are not there any more, whoever removed them.
    pub(super) gone: u64,
    /// Entries that stood for those.
    pub(super) entries_gone: u64,
    first_refusal: Option<io::Error>,
}

#[derive(Debug, Default)]
struct SomeFolders {
    count: u64,
    first: PathBuf,
}

impl SomeFolders {
    fn add(&mut self, path: PathBuf) {
        self.count += 1;
        if self.count == 1 {
            self.first = path;
        }
    }

    /// "The folder “x”, which this job made," or "3 folders that this job made, “x” among them,"
    fn said(&self) -> Option<String> {
        let first = self.first.display();
        match self.count {
            0 => None,
            1 => Some(format!("The folder “{first}”, which this job made, was left where it is")),
            count => Some(format!("{count} folders that this job made, “{first}” among them, were left where they are")),
        }
    }
}

impl FoldersLeft {
    fn refuse(&mut self, path: PathBuf, error: io::Error) {
        self.refused.add(path);
        self.first_refusal.get_or_insert(error);
    }

    /// `None`: there is nothing that anybody would wonder about.
    pub(super) fn what_to_say(&self) -> Option<String> {
        let refusal = self.first_refusal.as_ref().map(io::Error::to_string).unwrap_or_default();
        let because = [
            (&self.filled, "because something was put there that is not the job's".to_owned()),
            (&self.replaced, "because something else has the name now".to_owned()),
            (&self.refused, format!("because the system does not let it be removed: {refusal}")),
        ];
        let said: Vec<String> = because.iter().filter_map(|(folders, why)| folders.said().map(|said| format!("{said}, {why}"))).collect();
        (!said.is_empty()).then(|| said.join(". "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(path: &str) -> Vec<OsString> {
        path.split('/').map(OsString::from).collect()
    }

    #[test]
    fn a_folder_is_known_by_what_the_disk_takes_for_its_name() {
        let mut made = MadeFolders::new(DestinationNamingRules::WINDOWS);
        made.note_made(&way("theirs/docs/a"), &[2, 3]);
        assert_eq!(["theirs", "theirs/docs", "Theirs/DOCS/A", "docs", "theirs/docs/b"].map(|path| made.is_made(&way(path))), [false, true, true, false, false]);
        made.note_made(&way("theirs/Docs/b"), &[3]);
        assert_eq!(made.folders.len(), 4, "`docs` is there once");
        assert_eq!(made.folders[1].name.to_str(), Some("docs"), "as it was made");

        let mut made = MadeFolders::new(DestinationNamingRules::UNIX);
        made.note_made(&way("docs"), &[1]);
        assert!(!made.is_made(&way("Docs")));
    }

    /// Entries may come in any order, and two threads may tell of one folder in any order.
    #[test]
    fn a_listed_folder_stays_whoever_was_first_and_however_it_was_written() {
        let scratch = std::env::temp_dir().join(format!("diogenes-made-{}", std::process::id()));
        for folder in ["late/unlisted", "early", "docs", "on/the/way", "on/listed"] {
            std::fs::create_dir_all(scratch.join(folder)).unwrap();
        }
        let mut made = MadeFolders::new(DestinationNamingRules::WINDOWS);
        made.note_listed(&way("early"));
        made.note_made(&way("early"), &[1]);
        made.note_made(&way("late/unlisted"), &[1, 2]);
        made.note_listed(&way("late"));
        made.note_made(&way("docs"), &[1]);
        made.note_listed(&way("Docs"));
        made.note_made(&way("on/the/way"), &[1, 2, 3]);
        made.note_made(&way("on/listed"), &[2]);
        made.note_listed(&way("on/listed"));

        let tree = HeldFolder::open(&scratch).unwrap();
        let left = made.take_back(&tree, &scratch, false, &Removing::UNHEARD);
        assert_eq!(left.what_to_say(), None);
        let names = |folder: &Path| {
            let mut names: Vec<OsString> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
            names.sort();
            names
        };
        assert_eq!(names(&scratch), ["docs", "early", "late", "on"]);
        assert_eq!((names(&scratch.join("late")), names(&scratch.join("on"))), (vec![], vec![OsString::from("listed")]));
        drop(tree);
        std::fs::remove_dir_all(&scratch).unwrap();
    }
}
