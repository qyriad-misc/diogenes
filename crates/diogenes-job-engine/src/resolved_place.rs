//! Where a path leads: what an open document is known by, and what a job is held to (0066 section 4; 0068
//! section 2).
//!
//! The app asks when a file is opened, and its worker once more when the job opens it. If the two did not
//! resolve alike, jobs would stop for nothing, so there is this one function and both call it.

use std::io;
use std::path::{Path, PathBuf};

/// The file that `path` leads to, as the system resolves and spells it: no link, no `..`, and the capitals
/// that are stored, where the disk does not mind which are written. For comparing with another answer of
/// this function, and for nothing else: on Windows it has the form `\\?\`, and on macOS it is not a path
/// that a file which Shortcuts has handed over may be opened by.
///
/// It asks the disk, which may be one that never answers. Whoever cannot wait for that asks on a thread that
/// nobody waits for.
///
/// # Errors
///
/// What the system says, if nothing is there, or if it does not let us see where it leads.
pub fn resolved_place(path: &Path) -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    return macos::resolved_place(path);
    #[cfg(not(target_os = "macos"))]
    std::fs::canonicalize(path)
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{OsStr, OsString};
    use std::fs::File;
    use std::io;
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
    use std::os::unix::fs::OpenOptionsExt as _;
    use std::path::{Path, PathBuf};

    /// The kernel takes this off the head of a whole path, and refuses every link in the rest. Shortcuts hands
    /// files over with it. `realpath` keeps it, so that a file would have two places, one with it and one without
    /// (`docs/research/one-file-by-two-paths.md`).
    const NO_LINKS: &[u8] = b"/.nofollow/";

    pub(super) fn resolved_place(path: &Path) -> io::Result<PathBuf> {
        let refused = match std::fs::canonicalize(without_its_prefix(path)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => error,
            answer => return answer,
        };
        // It may be that the file was given to us and the folders above it were not. Second, because of a file with
        // several names this can give another one than it was opened by.
        opened_as_given(path).map_err(|_| refused)
    }

    pub(super) fn without_its_prefix(path: &Path) -> &Path {
        match path.as_os_str().as_bytes().strip_prefix(NO_LINKS) {
            // With the `/` that the rest begins with.
            Some(_) => Path::new(OsStr::from_bytes(&path.as_os_str().as_bytes()[NO_LINKS.len() - 1..])),
            None => path,
        }
    }

    pub(super) fn opened_as_given(path: &Path) -> io::Result<PathBuf> {
        // Something that is no file, and that nobody writes to, would never open otherwise.
        let file = File::options().read(true).custom_flags(libc::O_NONBLOCK).open(path)?;
        let place = rustix::fs::getpath(&file)?;
        Ok(PathBuf::from(OsString::from_vec(place.into_bytes())))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;

    /// Past the test harness, which keeps what a passing test prints to itself: what a system does that nobody here can use is read
    /// in the log of its runner.
    fn observed(what: &str) {
        writeln!(std::io::stderr(), "observed: {what}").unwrap();
    }

    /// Goes with the test.
    #[derive(Debug)]
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("diogenes-place-{name}-{}", std::process::id()));
            std::fs::create_dir_all(folder.join("sub")).unwrap();
            std::fs::write(folder.join("Set.zip"), "one").unwrap();
            Self(folder)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// `false`: this Windows lets nobody but an administrator make one.
    fn link(to: &Path, at: &Path) -> bool {
        #[cfg(unix)]
        std::os::unix::fs::symlink(to, at).unwrap();
        #[cfg(windows)]
        match std::os::windows::fs::symlink_file(to, at) {
            Err(error) if error.raw_os_error() == Some(1314) => {
                observed(&format!("no link could be made here, so none was looked at: {error}"));
                return false;
            }
            made => made.unwrap(),
        }
        true
    }

    #[test]
    fn every_way_to_one_file_leads_to_one_place() {
        let folder = Folder::new("ways");
        let place = resolved_place(&folder.path("Set.zip")).unwrap();
        observed(&format!("{} is at {}", folder.path("Set.zip").display(), place.display()));
        assert_eq!(resolved_place(&place).unwrap(), place, "and so does the place itself");
        assert_eq!(resolved_place(&folder.path("sub").join("..").join("Set.zip")).unwrap(), place);

        if link(&folder.path("Set.zip"), &folder.path("latest.zip")) {
            assert_eq!(resolved_place(&folder.path("latest.zip")).unwrap(), place);
            // Another file under the same name is at the same place, and a link that was moved is not.
            std::fs::write(folder.path("new"), "two").unwrap();
            std::fs::rename(folder.path("new"), folder.path("Set.zip")).unwrap();
            assert_eq!(resolved_place(&folder.path("latest.zip")).unwrap(), place);
            std::fs::write(folder.path("Other.zip"), "three").unwrap();
            std::fs::remove_file(folder.path("latest.zip")).unwrap();
            link(&folder.path("Other.zip"), &folder.path("latest.zip"));
            assert_eq!(resolved_place(&folder.path("latest.zip")).unwrap(), resolved_place(&folder.path("Other.zip")).unwrap());
        }

        // On purpose: an edit replaces one of the two names.
        std::fs::hard_link(folder.path("Set.zip"), folder.path("Twin.zip")).unwrap();
        assert_ne!(resolved_place(&folder.path("Twin.zip")).unwrap(), resolved_place(&folder.path("Set.zip")).unwrap());
    }

    #[test]
    fn what_is_not_there_is_said_to_be_not_there() {
        let folder = Folder::new("missing");
        for name in ["gone.zip", "gone/Set.zip"] {
            assert_eq!(resolved_place(&folder.path(name)).unwrap_err().kind(), io::ErrorKind::NotFound, "{name}");
        }
        if link(&folder.path("gone.zip"), &folder.path("dangling.zip")) {
            assert_eq!(resolved_place(&folder.path("dangling.zip")).unwrap_err().kind(), io::ErrorKind::NotFound);
        }
    }

    /// If the disk takes one for the other, which the hosted runners' do on both systems. A Mac can have a disk that does not.
    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn the_capitals_are_those_that_are_stored() {
        let folder = Folder::new("capitals");
        let place = resolved_place(&folder.path("Set.zip")).unwrap();
        if std::fs::metadata(folder.path("sET.ZIP")).is_err() {
            return observed("this disk tells capitals apart, so there is nothing to look at");
        }
        observed(&format!("asked for sET.ZIP, the system spells it {:?}", resolved_place(&folder.path("sET.ZIP"))));
        assert!(place.ends_with("Set.zip"), "{place:?}");
        assert_eq!(resolved_place(&folder.path("sET.ZIP")).unwrap(), place);
        assert_eq!(resolved_place(&folder.path("SUB").join("..").join("SET.zip")).unwrap(), place);
    }

    /// As far as one can go without Shortcuts (0066 Deferred 1).
    #[cfg(target_os = "macos")]
    #[test]
    fn a_path_that_shortcuts_would_write_leads_to_the_same_place() {
        let folder = Folder::new("nofollow");
        let place = resolved_place(&folder.path("Set.zip")).unwrap();
        // The kernel takes no link behind the prefix, and the folder for temporary files is behind one.
        let prefixed = PathBuf::from(format!("/.nofollow{}", place.display()));
        assert_eq!(std::fs::read(&prefixed).unwrap(), b"one", "the kernel opens it");
        observed(&format!("realpath of {} says {:?}", prefixed.display(), std::fs::canonicalize(&prefixed)));
        observed(&format!("F_GETPATH says {:?}", macos::opened_as_given(&prefixed)));
        assert_eq!(resolved_place(&prefixed).unwrap(), place);
        assert_eq!(macos::opened_as_given(&prefixed).unwrap(), place, "the fallback gives the same");
        assert_eq!(macos::opened_as_given(&folder.path("sET.ZIP")).unwrap(), place, "with the capitals that are stored");
        assert_eq!(macos::without_its_prefix(Path::new("/.nofollow")), Path::new("/.nofollow"));
        assert_eq!(macos::without_its_prefix(Path::new("/tmp/.nofollow/a")), Path::new("/tmp/.nofollow/a"));
    }

    /// A loop, a name that no disk takes, and one that is not text.
    #[cfg(unix)]
    #[test]
    fn a_hostile_path_is_an_error_or_a_place_and_nothing_else() {
        use std::os::unix::ffi::OsStrExt as _;

        let folder = Folder::new("hostile");
        link(&folder.path("b.zip"), &folder.path("a.zip"));
        link(&folder.path("a.zip"), &folder.path("b.zip"));
        let error = resolved_place(&folder.path("a.zip")).unwrap_err();
        assert_ne!(error.kind(), io::ErrorKind::NotFound, "{error}");
        let error = resolved_place(&folder.path(&"x".repeat(5000))).unwrap_err();
        assert_ne!(error.kind(), io::ErrorKind::NotFound, "{error}");

        // Not a name that a Mac's disk takes.
        #[cfg(target_os = "linux")]
        {
            let odd = folder.0.join(std::ffi::OsStr::from_bytes(b"caf\xe9.zip"));
            std::fs::write(&odd, "x").unwrap();
            assert!(resolved_place(&odd).unwrap().as_os_str().as_bytes().ends_with(b"caf\xe9.zip"));
        }
        #[cfg(not(target_os = "linux"))]
        observed(&format!("{:?}", resolved_place(&folder.0.join(std::ffi::OsStr::from_bytes(b"caf\xe9.zip")))));
    }
}
