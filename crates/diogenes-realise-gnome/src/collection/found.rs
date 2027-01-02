//! What a search found, side by side wherever it is (`GnomeFoundRowsPlan`; 0061 section 6): the line under a name that says where
//! that is, and the headings over what is near and what is elsewhere.

use diogenes_plan::PlanArgument;
use diogenes_store::{CellValue, CollectionSnapshot, EntryId, legible_text};
use diogenes_ui_model::ColumnId;
use gtk::glib;
use gtk::pango;
use gtk::prelude::*;

use super::GnomeCollectionModel;
use crate::tooltip::has_tooltip;
use crate::wording::fill;

/// Of a way that is longer only its end is said. An archive can put a folder into ten thousand others, and each row on the screen would go
/// up all of them; and what is said is cut at its start anyway.
const LONGEST_WAY: usize = 1000;

/// The way to `entry` from the top, "docs/deep/"; or what the document is called, for what is at the top, so that all rows are equally high.
/// `None`: the rows of `snapshot` are those of a folder, and one sees where they are.
pub(super) fn place_of(snapshot: &CollectionSnapshot, entry: EntryId, named_by: ColumnId, document: &str) -> Option<String> {
    if !snapshot.filter().is_one_list() {
        return None;
    }
    let mut names = Vec::new();
    let mut length = 0;
    for folder in std::iter::successors(snapshot.folder_of(entry), |folder| snapshot.folder_of(*folder)) {
        if length > LONGEST_WAY {
            names.push("…".into());
            break;
        }
        let name = match snapshot.cell(folder, named_by) {
            CellValue::Text(name) => legible_text(name),
            _ => "".into(),
        };
        length += name.len() + 1;
        names.push(name);
    }
    if names.is_empty() {
        return Some(document.to_owned());
    }
    names.reverse();
    Some(names.into_iter().flat_map(|name| [name, "/".into()]).collect())
}

/// What the plan has for the headings, with "{folder}" and "{document}" in them.
#[derive(Debug, Clone)]
pub(super) struct GnomeFoundHeadingWords {
    pub near: String,
    pub elsewhere: String,
}

/// The headings as they read now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GnomeFoundHeadings {
    near: String,
    elsewhere: String,
}

impl GnomeFoundHeadings {
    /// `None`: the list is not divided.
    pub fn of(words: &GnomeFoundHeadingWords, snapshot: &CollectionSnapshot, folder: Option<EntryId>, named_by: ColumnId, document: &str) -> Option<Self> {
        snapshot.nearest_rows()?;
        let folder = match folder.map(|folder| snapshot.cell(folder, named_by)) {
            Some(CellValue::Text(name)) => legible_text(name),
            _ => "".into(),
        };
        Some(Self::filled(words, &folder, document))
    }

    fn filled(words: &GnomeFoundHeadingWords, folder: &str, document: &str) -> Self {
        Self { near: fill(&words.near, &[(PlanArgument::Folder, folder)]), elsewhere: fill(&words.elsewhere, &[(PlanArgument::Document, document)]) }
    }

    /// Makes them, each when GTK shows it. Its text is always that of the part whose rows are under it: a part that comes to begin elsewhere
    /// has the same heading.
    pub fn factory(self, model: &GnomeCollectionModel) -> gtk::SignalListItemFactory {
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, header| {
            // It can be longer than the window is wide.
            let label = gtk::Label::builder().xalign(0.0).single_line_mode(true).ellipsize(pango::EllipsizeMode::Middle).build();
            // The name of a folder is in it, which the archive has a say in.
            has_tooltip(&label, |label| Some(label.text().into()));
            header_of(header).set_child(Some(&label));
        });
        let model = model.downgrade();
        factory.connect_bind(move |_, header| {
            let header = header_of(header);
            let nearest = model.upgrade().and_then(|model| model.shown_snapshot()).and_then(|shown| shown.nearest_rows()).unwrap_or(0);
            if let Some(label) = header.child().and_downcast::<gtk::Label>() {
                let text = if header.start() < nearest { &self.near } else { &self.elsewhere };
                label.set_text(text);
            }
        });
        factory
    }
}

fn header_of(header: &glib::Object) -> &gtk::ListHeader {
    header.downcast_ref().expect("a header factory is given GtkListHeaders")
}

/// What a splice has to cover, so that GTK has a heading where a part begins and none elsewhere: a change of the sections "must cover all
/// positions that used to be a section start or that are now a section start" (`gtk_section_model_sections_changed`). Of the rows that stay only the one
/// after the splice can become the first of its part, or be it no longer; then it is told of as well, as taken out and put back.
/// `near` is how many rows are near before and after.
pub(super) fn with_the_border((at, removed, inserted): (u32, u32, u32), near: (Option<u32>, Option<u32>), rows_before: u32) -> (u32, u32, u32) {
    let (Some(before), Some(after)) = near else { return (at, removed, inserted) };
    let (was, is) = (at + removed, at + inserted);
    let begins = |row: u32, near: u32| row == 0 || row == near;
    if (removed, inserted) != (0, 0) && was < rows_before && begins(was, before) != begins(is, after) {
        return (at, removed + 1, inserted + 1);
    }
    (at, removed, inserted)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every list of up to three near rows and three others, and every one it can become.
    #[test]
    fn a_splice_covers_every_row_that_comes_to_begin_a_part_or_no_longer_does() {
        // Rows are bits: the first three are near.
        let rows = |set: u32| (0..6).filter(|row| set & (1 << row) != 0).collect::<Vec<u32>>();
        let near = |rows: &[u32]| rows.iter().filter(|row| **row < 3).count();
        let mut wider = 0;
        for (before, after) in (0..64).flat_map(|before| (0..64).map(move |after| (rows(before), rows(after)))) {
            let same = before.iter().zip(&after).take_while(|(one, other)| one == other).count();
            let (rest, new) = (&before[same..], &after[same..]);
            let end = rest.iter().rev().zip(new.iter().rev()).take_while(|(one, other)| one == other).count();
            let least = (same as u32, (rest.len() - end) as u32, (new.len() - end) as u32);
            let (near_before, near_after) = (near(&before), near(&after));
            let told = with_the_border(least, (Some(near_before as u32), Some(near_after as u32)), before.len() as u32);
            wider += u32::from(told != least);

            let (at, removed, inserted) = (told.0 as usize, told.1 as usize, told.2 as usize);
            assert_eq!(before[at + removed..], after[at + inserted..], "{before:?} to {after:?}: {told:?}");
            let starts = |rows: &[u32], near: usize| -> Vec<u32> { rows.iter().enumerate().filter(|(at, _)| *at == 0 || *at == near).map(|(_, row)| *row).collect() };
            let (was, is) = (starts(&before, near_before), starts(&after, near_after));
            for stays in before[..at].iter().chain(&before[at + removed..]) {
                assert_eq!(was.contains(stays), is.contains(stays), "{before:?} to {after:?}: {stays} is not covered by {told:?}");
            }
        }
        assert!(wider > 0);
        assert_eq!(with_the_border((2, 1, 0), (None, None), 6), (2, 1, 0), "a list in one piece has no border");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_headings_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use crate::wording::in_slots::assert_filled;

        let words = GnomeFoundHeadingWords { near: Slot::GNOME_FINDS_IN_THIS_FOLDER.text_with_all(), elsewhere: Slot::GNOME_FINDS_ELSEWHERE.text_with_all() };
        let GnomeFoundHeadings { near, elsewhere } = GnomeFoundHeadings::filled(&words, "docs", "a.zip");
        assert_filled(&Slot::GNOME_FINDS_IN_THIS_FOLDER, &near);
        assert_filled(&Slot::GNOME_FINDS_ELSEWHERE, &elsewhere);
    }
}
