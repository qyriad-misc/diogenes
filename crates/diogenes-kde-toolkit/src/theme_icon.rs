//! The picture of a sort of file: the one place that turns names of the icon theme into an icon.

use std::cell::RefCell;
use std::collections::HashSet;

use diogenes_kde_qt6c_sys as sys;

use crate::ownership::KdeQtOwned;
use crate::string::{KdeReturnedString, lent};

/// What is shown for a type that the theme has no picture of. Without one the name would stand where the pictures of the others are. As Dolphin
/// (`KStandardItemListWidget::pixmapForIcon`,
/// <https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/kitemviews/kstandarditemlistwidget.cpp#L1760>).
const FOR_ANY_FILE: &str = "unknown";

/// The names that a theme has turned out not to have. `KIconLoader` tries thousands of files before it says so, for every row and every time it is
/// painted (`docs/research/kde-collections-at-scale.md`). A theme that gets a picture while the app runs is seen by the next app.
#[derive(Debug, Default)]
struct NamesNotFound {
    theme: String,
    names: HashSet<String>,
}

thread_local! {
    static NOT_FOUND: RefCell<NamesNotFound> = RefCell::default();
}

impl NamesNotFound {
    /// The first of `names` that `look_up` finds something for, and failing all of them what it says of [`FOR_ANY_FILE`].
    fn first_found<I>(&mut self, theme: &str, names: [&str; 2], look_up: impl Fn(&str) -> Option<I>) -> Option<I> {
        if self.theme != theme {
            *self = Self { theme: theme.to_owned(), names: HashSet::new() };
        }
        names.into_iter().chain([FOR_ANY_FILE]).filter(|name| !name.is_empty()).find_map(|name| {
            if self.names.contains(name) {
                return None;
            }
            let found = look_up(name);
            if found.is_none() {
                self.names.insert(name.to_owned());
            }
            found
        })
    }
}

/// The icon of the first of these that the user's theme has, and otherwise [`FOR_ANY_FILE`]. Empty if the theme does not have that either.
///
/// # Safety
///
/// There is an application, and this is its thread.
pub(crate) unsafe fn icon_of_a_type(name: &str, otherwise: &str) -> KdeQtOwned<sys::QIcon> {
    // SAFETY: the caller's promise; every string is copied or read during the call, and each returned value is ours to delete.
    unsafe {
        let nothing: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_New());
        let theme = KdeReturnedString::from_raw(sys::QIcon_ThemeName());
        let look_up = |name: &str| {
            // Which gives the fallback also for a name whose icon has no size, that is, no file.
            let icon: KdeQtOwned<sys::QIcon> = KdeQtOwned::from_raw(sys::QIcon_FromTheme2(lent(name), nothing.as_ptr()));
            (!sys::QIcon_IsNull(icon.as_ptr())).then_some(icon)
        };
        let found = NOT_FOUND.with_borrow_mut(|not_found| not_found.first_found(&theme.as_str(), [name, otherwise], look_up));
        found.unwrap_or(nothing)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::NamesNotFound;

    #[test]
    fn a_type_without_a_picture_has_the_one_for_any_file_and_is_looked_up_once() {
        let (mut not_found, asked) = (NamesNotFound::default(), RefCell::new(Vec::new()));
        let mut first_found = |theme: &str, there: &[&str]| {
            not_found.first_found(theme, ["application-vnd.efi.img", "application-x-generic"], |name| {
                asked.borrow_mut().push(name.to_owned());
                there.contains(&name).then(|| name.to_owned())
            })
        };
        assert_eq!(first_found("breeze", &["unknown"]).as_deref(), Some("unknown"));
        assert_eq!(asked.take(), ["application-vnd.efi.img", "application-x-generic", "unknown"]);
        assert_eq!(first_found("breeze", &["unknown"]).as_deref(), Some("unknown"));
        assert_eq!(asked.take(), ["unknown"], "looking for the others is slow, and they are painted often");

        assert_eq!(first_found("another", &["application-x-generic", "unknown"]).as_deref(), Some("application-x-generic"), "another theme may have it");
        assert_eq!(first_found("another", &[]), None);
    }
}
