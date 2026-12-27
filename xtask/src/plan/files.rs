//! What is under `plans/<platform>/`: what should be there, what is, and making
//! the two agree.
//!
//! Every file is written with `\n` at its line ends on every host, and compared
//! byte for byte. `plans/.gitattributes` keeps git from turning them into `\r\n` on
//! a Windows checkout: a digest covers the bytes, and a plan that was stale on one
//! host and fresh on another would be no check.

use std::path::{Path, PathBuf};

use archiver_definition::ARCHIVER;

use super::outline::outline;
use super::platforms::{PlannedArtifact, ResolvedPlatform};
use super::source::{DigestConstant, plan_source};
use crate::failure::CommandFailure;

/// A file of `plans/`, as it should be.
#[derive(Debug)]
pub struct PlannedFile {
    pub path: PathBuf,
    pub text: String,
}

/// How a file differs from what it should be.
#[derive(Debug)]
pub enum FileState {
    Current,
    Missing,
    Stale { difference: String },
}

/// `plans/`, at the root of the workspace this was built from.
pub fn plans_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask's manifest directory has a parent: the workspace root")
        .join("plans")
}

/// Every file of one platform, as `--write` leaves them in `plans`.
///
/// It reads one: the version of the checked-in `.rc` is in that file alone.
pub fn planned_files(resolved: &ResolvedPlatform, plans: &Path) -> Result<Vec<PlannedFile>, CommandFailure> {
    let directory = plans.join(resolved.key);
    let mut digests = Vec::new();
    let mut artifacts = Vec::new();

    for artifact in &resolved.artifacts {
        match artifact {
            PlannedArtifact::KdeXmlGuiRc { file, emit } => {
                let path = directory.join(file);
                let checked_in = read(&path)?;
                let sealed = match &checked_in {
                    None => emit(FIRST_RC_VERSION),
                    Some(text) => {
                        let version = rc_version(text).ok_or_else(|| unreadable_rc(&path))?;
                        let same_version = emit(version);
                        // With the versions equal, all that can differ is the body (0018 item 3).
                        if same_version.text == *text { same_version } else { emit(version + 1) }
                    }
                };
                digests.push(DigestConstant { name: "KDE_XMLGUI_RC_DIGEST", file: file.clone(), digest: sealed.digest });
                artifacts.push(PlannedFile { path, text: sealed.text });
            }
            PlannedArtifact::KdeLoggingCategories { file, text } => artifacts.push(PlannedFile { path: directory.join(file), text: text.clone() }),
            PlannedArtifact::GnomeGsettingsSchema { file, sealed } => {
                digests.push(DigestConstant { name: "GNOME_GSETTINGS_SCHEMA_DIGEST", file: file.clone(), digest: sealed.digest.clone() });
                artifacts.push(PlannedFile { path: directory.join(file), text: sealed.text.clone() });
            }
        }
    }

    let app = ARCHIVER.identity.display_name;
    let source = plan_source(app, resolved.name, resolved.static_name, resolved.type_name, &resolved.written, &digests);
    let mut files = vec![
        PlannedFile { path: directory.join("plan.rs"), text: source },
        PlannedFile { path: directory.join("outline.txt"), text: outline(resolved, &ARCHIVER) },
    ];
    files.append(&mut artifacts);
    Ok(files)
}

impl PlannedFile {
    pub fn state(&self) -> Result<FileState, CommandFailure> {
        let Some(found) = read(&self.path)? else { return Ok(FileState::Missing) };
        if found == self.text {
            return Ok(FileState::Current);
        }
        if found.replace("\r\n", "\n") == self.text {
            let difference = "only its line ends differ, `\\r\\n` for `\\n`: git or an editor changed them, against `plans/.gitattributes`";
            return Ok(FileState::Stale { difference: difference.to_owned() });
        }

        let at = found.lines().zip(self.text.lines()).position(|(found, wanted)| found != wanted);
        let at = at.unwrap_or_else(|| found.lines().count().min(self.text.lines().count()));
        let line = |text: &str| text.lines().nth(at).map_or("(the file ends)", str::trim).to_owned();
        Ok(FileState::Stale {
            difference: format!("from line {} on\n      checked in: {}\n      should be:  {}", at + 1, line(&found), line(&self.text)),
        })
    }

    pub fn write(&self) -> Result<(), CommandFailure> {
        let written = self.path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&self.path, &self.text));
        written.map_err(|error| CommandFailure::CouldNotRun {
            doing: format!("writing {}", self.path.display()),
            problem: error.to_string(),
            remedy: "make the path writable, and run the command again".to_owned(),
        })
    }
}

/// What is in a platform's directory and is not one of its files: left there by a
/// renamed component, or put there by hand, where nobody would look for it.
pub fn strangers(resolved: &ResolvedPlatform, plans: &Path, files: &[PlannedFile]) -> Result<Vec<PathBuf>, CommandFailure> {
    let directory = plans.join(resolved.key);
    let could_not_list = |error: std::io::Error| CommandFailure::CouldNotRun {
        doing: format!("listing {}", directory.display()),
        problem: error.to_string(),
        remedy: "make the directory readable".to_owned(),
    };
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut strangers = Vec::new();
    for entry in std::fs::read_dir(&directory).map_err(could_not_list)? {
        let path = entry.map_err(could_not_list)?.path();
        if !files.iter().any(|file| file.path == path) {
            strangers.push(path);
        }
    }
    strangers.sort(); // A directory lists in an order of its own.
    Ok(strangers)
}

fn read(path: &Path) -> Result<Option<String>, CommandFailure> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(CommandFailure::CouldNotRun {
            doing: format!("reading {}", path.display()),
            problem: error.to_string(),
            remedy: "make it readable UTF-8, or restore it from git".to_owned(),
        }),
    }
}

/// 0001 D6.4.
const FIRST_RC_VERSION: u32 = 1;

/// The `version` of a KXMLGUI file's `<gui>`. `None` if it has none, or two: a file
/// with both sides of a merge conflict in it.
fn rc_version(text: &str) -> Option<u32> {
    let mut elements = text.split("<gui ").skip(1);
    let element = elements.next()?;
    if elements.next().is_some() {
        return None;
    }
    let (attributes, _) = element.split_once('>')?;
    let (_, after) = attributes.split_once("version=\"")?;
    after.split_once('"')?.0.parse().ok()
}

fn unreadable_rc(path: &Path) -> CommandFailure {
    CommandFailure::CouldNotRun {
        doing: format!("reading the version of {}", path.display()),
        problem: "it has no single `<gui … version=\"N\">`, and the version is kept nowhere else. \
                  An unresolved merge conflict looks like this"
            .to_owned(),
        remedy: "take either side of the file whole (`git checkout --ours -- <path>`, or `--theirs`) and run \
                 `cargo xtask plan --write`. Do not delete it: the version would begin at 1 again, and KDE ignores \
                 our file where the user has a copy with a higher one"
            .to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::platforms::ResolvedPlatform;
    use super::*;
    use diogenes_ui_model::Platform;

    /// A `plans/` of a test's own.
    #[derive(Debug)]
    struct ScratchPlans(PathBuf);

    impl ScratchPlans {
        fn new(test: &str) -> Self {
            let path = std::env::temp_dir().join(format!("diogenes-xtask-plan-{}-{test}", std::process::id()));
            std::fs::create_dir_all(&path).expect("a scratch directory can be made");
            Self(path)
        }

        fn write(&self, resolved: &ResolvedPlatform) {
            planned_files(resolved, &self.0).expect("the files can be planned").iter().for_each(|file| file.write().expect("a file can be written"));
        }

        fn rc(&self) -> PathBuf {
            self.0.join("kde/diogenesui.rc")
        }

        fn rc_version(&self) -> Option<u32> {
            rc_version(&std::fs::read_to_string(self.rc()).expect("the .rc was written"))
        }
    }

    impl Drop for ScratchPlans {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_rc_version_starts_at_1_and_goes_up_only_with_the_body() {
        let kde = ResolvedPlatform::of(Platform::Kde);
        let plans = ScratchPlans::new("rc-version");

        plans.write(&kde);
        assert_eq!(plans.rc_version(), Some(1));
        plans.write(&kde);
        assert_eq!(plans.rc_version(), Some(1), "nothing changed");

        let other_body = std::fs::read_to_string(plans.rc()).expect("it was written").replace("hamburger_menu", "something_else");
        std::fs::write(plans.rc(), other_body).expect("it can be written");
        plans.write(&kde);
        assert_eq!(plans.rc_version(), Some(2));
        plans.write(&kde);
        assert_eq!(plans.rc_version(), Some(2));
    }

    #[test]
    fn an_rc_in_conflict_is_refused_and_not_begun_again() {
        let kde = ResolvedPlatform::of(Platform::Kde);
        let plans = ScratchPlans::new("rc-conflict");
        plans.write(&kde);
        let conflict = "<<<<<<< ours\n<gui name=\"diogenes\" version=\"4\">\n=======\n<gui name=\"diogenes\" version=\"5\">\n>>>>>>> theirs\n";
        std::fs::write(plans.rc(), conflict).expect("it can be written");

        let said = planned_files(&kde, &plans.0).expect_err("the version cannot be known").to_string();
        assert!(said.contains("merge conflict") && said.contains("Do not delete it"), "{said}");
    }

    #[test]
    fn writing_twice_changes_nothing_and_line_ends_count() {
        let plans = ScratchPlans::new("twice");
        for resolved in ResolvedPlatform::all() {
            plans.write(&resolved);
            for file in planned_files(&resolved, &plans.0).expect("the files can be planned") {
                assert!(matches!(file.state(), Ok(FileState::Current)), "{} is not what a second run writes", file.path.display());
                assert!(!file.text.contains('\r'));

                std::fs::write(&file.path, file.text.replace('\n', "\r\n")).expect("it can be written");
                let Ok(FileState::Stale { difference }) = file.state() else { panic!("a file with other line ends is stale") };
                assert!(difference.contains("line ends"), "{difference}");
            }
        }
    }
}
