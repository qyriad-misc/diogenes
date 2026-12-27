//! File names as they cross a process boundary: the operating system's own
//! units, never text.

#[cfg(any(unix, windows))]
use std::ffi::{OsStr, OsString};
use std::fmt;

use serde::{Deserialize, Serialize};

/// A path on this machine, and what a sandboxed process needs to be let
/// through to it (0008 §3).
///
/// "Lossless on every platform; never a lossy `String`" (0008 §3): a file
/// whose name is not valid Unicode must still be the file that is opened.
/// This is a *file system* path. A name inside an archive is
/// `diogenes-archive-model`'s `EntryPath`, and is never used as one of these
/// without passing through `destination_name` (0007 D6).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobWirePath {
    pub os: JobWireOsString,
    /// `None` wherever the platform needs no grant, which is everywhere but a
    /// sandboxed macOS app.
    pub access_grant: Option<JobAccessGrant>,
}

impl JobWirePath {
    /// The folder that it is in. `None` if it is of the other family of operating systems, so that it is
    /// in no folder here, or does not say. No grant goes with it: one is for a place and not for what is
    /// around that.
    #[cfg(any(unix, windows))]
    pub fn folder_around(&self) -> Option<Self> {
        let path = std::path::PathBuf::from(self.os.to_os_string()?);
        let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty())?;
        Some(Self { os: JobWireOsString::from_os_str(folder.as_os_str()), access_grant: None })
    }

    /// What a person calls the file or folder: its last name, for a sentence. Of a disk itself, which
    /// has none, the path. It comes from outside, so whoever shows it makes it legible.
    pub fn last_name_lossy(&self) -> String {
        let path = self.os.to_string_lossy();
        let is_separator = |character: char| character == '/' || (character == '\\' && matches!(self.os, JobWireOsString::Windows(_)));
        path.rsplit(is_separator).find(|name| !name.is_empty()).unwrap_or(&path).to_owned()
    }
}

/// An OS string in the units its operating system uses (0008 §3).
///
/// Unix names are arbitrary bytes and Windows names arbitrary 16-bit units;
/// neither has to be valid Unicode, and each can hold what the other cannot
/// say. So the units are kept, and the variant says which they are, rather
/// than converting to a common form that would lose one or the other.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JobWireOsString {
    /// Bytes, in no stated encoding. macOS is here too.
    Unix(Vec<u8>),
    /// UTF-16 code units, in which a surrogate may stand alone.
    Windows(Vec<u16>),
}

/// The platform's own token for "this process may touch that path": macOS
/// security-scoped bookmark data (0008 §3 and Deferred 1). Opaque: it is
/// resolved by the platform and never read by us.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobAccessGrant(pub Vec<u8>);

/// The way in from this machine's strings and the way back. No ruling writes
/// these down; they are here so that "lossless" is implemented once.
impl JobWireOsString {
    /// Keeps every unit of `name`, valid Unicode or not.
    #[cfg(unix)]
    pub fn from_os_str(name: &OsStr) -> Self {
        use std::os::unix::ffi::OsStrExt as _;
        Self::Unix(name.as_bytes().to_vec())
    }

    /// Keeps every unit of `name`, valid Unicode or not.
    #[cfg(windows)]
    pub fn from_os_str(name: &OsStr) -> Self {
        use std::os::windows::ffi::OsStrExt as _;
        Self::Windows(name.encode_wide().collect())
    }

    /// The string `from_os_str` was given, unit for unit. `None` if this name
    /// came from the other family of operating system (a recorded job
    /// replayed elsewhere): it names no file here, and guessing one could
    /// name the wrong file.
    #[cfg(unix)]
    pub fn to_os_string(&self) -> Option<OsString> {
        use std::os::unix::ffi::OsStringExt as _;
        match self {
            Self::Unix(bytes) => Some(OsString::from_vec(bytes.clone())),
            Self::Windows(_) => None,
        }
    }

    /// The string `from_os_str` was given, unit for unit. `None` if this name
    /// came from the other family of operating system (a recorded job
    /// replayed elsewhere): it names no file here, and guessing one could
    /// name the wrong file.
    #[cfg(windows)]
    pub fn to_os_string(&self) -> Option<OsString> {
        use std::os::windows::ffi::OsStringExt as _;
        match self {
            Self::Windows(units) => Some(OsString::from_wide(units)),
            Self::Unix(_) => None,
        }
    }

    /// For a person to read, with U+FFFD where the name is not Unicode. Never
    /// for opening a file: two different names can look the same here.
    pub fn to_string_lossy(&self) -> String {
        match self {
            Self::Unix(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            Self::Windows(units) => String::from_utf16_lossy(units),
        }
    }
}

/// Shows the name as text, with each unit that is not Unicode escaped
/// (`\xff`, `\u{d800}`), so that a log line is legible and still tells two
/// ill-formed names apart. A derived `Debug` would print a list of numbers.
impl fmt::Debug for JobWireOsString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unix(bytes) => {
                f.write_str("Unix(\"")?;
                for chunk in bytes.utf8_chunks() {
                    write!(f, "{}", chunk.valid().escape_debug())?;
                    for byte in chunk.invalid() {
                        write!(f, "\\x{byte:02x}")?;
                    }
                }
            }
            Self::Windows(units) => {
                f.write_str("Windows(\"")?;
                for decoded in char::decode_utf16(units.iter().copied()) {
                    match decoded {
                        Ok(c) => write!(f, "{}", c.escape_debug())?,
                        Err(lone) => write!(f, "\\u{{{:x}}}", lone.unpaired_surrogate())?,
                    }
                }
            }
        }
        f.write_str("\")")
    }
}

/// Shows the size only. The bytes are opaque, long, and a capability: a log
/// is no place for them.
impl fmt::Debug for JobAccessGrant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JobAccessGrant({} bytes)", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_called_by_its_last_name_and_a_disk_by_its_path() {
        let unix = |path: &str| JobWirePath { os: JobWireOsString::Unix(path.as_bytes().to_vec()), access_grant: None }.last_name_lossy();
        assert_eq!(["/mnt/Backup", "/mnt/Backup//", "/a\\b", "/", "x"].map(unix), ["Backup", "Backup", "a\\b", "/", "x"]);
        let windows = |path: &str| JobWirePath { os: JobWireOsString::Windows(path.encode_utf16().collect()), access_grant: None }.last_name_lossy();
        assert_eq!(["C:\\Users\\me\\Desktop", "C:\\", r"\\server\share\", "C:/x/y"].map(windows), ["Desktop", "C:", "share", "y"]);
    }
}
