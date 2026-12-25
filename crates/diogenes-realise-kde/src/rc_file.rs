//! Is the `.rc` file that is installed the one this program was built with?
//! (0001 D4.5; 0018 item 5.)

use std::path::PathBuf;

use diogenes_plan::PlanDigest;

use crate::wording::report;

/// Compares the installed file with what the plan emitted, and says so if they differ.
/// KXmlGui makes the best of whatever it finds, and would say nothing.
///
/// The user's own edited copy, which KXmlGui prefers, is not looked at: it keeps the
/// comment of the file it was made from. It is in the user's directory, and this looks
/// in the system's.
pub(crate) fn check_installed(component: &str, xml_file: &str, expected: &PlanDigest) {
    let relative = PathBuf::from("kxmlgui5").join(component).join(xml_file);
    // Directories as the XDG base directory specification has them, with its default.
    let directories = std::env::var_os("XDG_DATA_DIRS").filter(|list| !list.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let Some(installed) = std::env::split_paths(&directories).map(|directory| directory.join(&relative)).find(|file| file.is_file()) else {
        return report(format_args!(
            "`{}` is in none of the directories of XDG_DATA_DIRS, so the menus and toolbars have only what KDE puts there. The app is not \
             completely installed: `cargo xtask stage kde` puts the file in its place, and so does a package.",
            relative.display()
        ));
    };
    match std::fs::read_to_string(&installed) {
        Ok(text) => match PlanDigest::found_in_xml(&text) {
            Some(found) if found == *expected => {}
            found => report(format_args!(
                "`{}` belongs to another version of this program: its digest is {}, and {} was expected. Menus and toolbars may be wrong. \
                 Install both together.",
                installed.display(),
                found.map_or_else(|| "missing".to_owned(), |found| found.0.into_owned()),
                expected.0
            )),
        },
        Err(problem) => report(format_args!("`{}` cannot be read, so the menus and toolbars may lack what the app puts there: {problem}", installed.display())),
    }
}
