//! Which files somebody wants opened: a command line's, or a file manager's URLs.

use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};

use crate::wording::report;

/// The files among a program's arguments, program name first, as paths that mean the
/// same from any directory. What begins with `-` is an option, until `--`; there are
/// none, and one that is given is reported.
pub(crate) fn files_among(arguments: impl IntoIterator<Item = OsString>, working_directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut only_files_follow = false;
    for argument in arguments.into_iter().skip(1) {
        let bytes = argument.as_bytes();
        match bytes {
            _ if only_files_follow || !bytes.starts_with(b"-") => {}
            b"--" => {
                only_files_follow = true;
                continue;
            }
            _ => {
                report(format_args!("there is no option {argument:?}; to open a file of that name, write `--` before it"));
                continue;
            }
        }
        // A menu's command line may give URLs (`%U`).
        let path = match argument.to_str() {
            Some(text) if text.contains("://") => path_of_url(text),
            _ => Some(PathBuf::from(argument)),
        };
        // `absolute` asks the disk nothing: it is told where a relative path begins.
        let absolute = path.map(|path| std::path::absolute(working_directory.join(path)));
        match absolute {
            Some(Ok(path)) => files.push(path),
            Some(Err(problem)) => report(format_args!("an argument is not a path that can be opened: {problem}")),
            None => {}
        }
    }
    files
}

/// The file a percent-encoded URL is about, byte for byte. `None`, and a report, for
/// what is not on this machine.
pub(crate) fn path_of_url(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://").map(|rest| rest.strip_prefix("localhost").unwrap_or(rest));
    let path = rest.filter(|rest| rest.starts_with('/')).and_then(percent_decoded);
    if path.is_none() {
        report(format_args!("“{url}” has no path on this machine, and only what has one can be opened. Copy it here first."));
    }
    path.map(|path| PathBuf::from(OsString::from_vec(path)))
}

/// `None`: a `%` without two hexadecimal digits after it, or a NUL, which no path holds.
fn percent_decoded(text: &str) -> Option<Vec<u8>> {
    let mut decoded = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        decoded.push(match byte {
            b'%' => {
                let digit = |byte: Option<u8>| char::from(byte?).to_digit(16);
                u8::try_from(digit(bytes.next())? * 16 + digit(bytes.next())?).ok().filter(|&byte| byte != 0)?
            }
            byte => byte,
        });
    }
    Some(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn among(arguments: &[&str]) -> Vec<PathBuf> {
        files_among(arguments.iter().map(OsString::from), Path::new("/shore"))
    }

    #[test]
    fn files_are_found_among_arguments_and_made_absolute() {
        assert_eq!(among(&["app"]), Vec::<PathBuf>::new());
        assert_eq!(among(&["app", "a.zip", "/b.zip", "--odd", "--", "-c.zip"]), [Path::new("/shore/a.zip"), Path::new("/b.zip"), Path::new("/shore/-c.zip")]);
        assert_eq!(among(&["app", "file:///a%20b.zip", "https://example.org/c.zip"]), [Path::new("/a b.zip")]);
    }

    #[test]
    fn a_url_gives_the_very_bytes_of_the_name() {
        assert_eq!(path_of_url("file:///a%FFb"), Some(PathBuf::from(OsString::from_vec(b"/a\xffb".to_vec()))));
        assert_eq!(path_of_url("file://localhost/a"), Some("/a".into()));
        for not_here in ["file://elsewhere/a", "sftp://host/a", "file:///a%", "file:///a%zz", "file:///a%00b", ""] {
            assert_eq!(path_of_url(not_here), None, "{not_here}");
        }
    }
}
