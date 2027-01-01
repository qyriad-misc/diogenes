//! Tooltips that say something from an archive, a name above all, which can have 65,535 bytes and no place where a line could end.

use std::cell::OnceCell;

use diogenes_store::fit_for_a_tooltip;
use gtk::pango;
use gtk::prelude::*;

/// More are hard to read in one line.
const CHARACTERS_IN_A_LINE: i32 = 70;
/// Of one paragraph. A name that a disk can hold needs no more, in any form, unless its letters are wider than most.
const MOST_LINES: i32 = 32;

/// The tooltip of `widget` is what it `says`, asked each time that it is to be seen.
///
/// GTK's own label there breaks a line only where a word ends. **For a name without such a place it is as wide as the name, and a surface of more than 32,767
/// pixels ends the app:** Cairo does not draw on one, and GTK goes on without looking (`gdk/wayland/gdkshm.c`).
pub(crate) fn has_tooltip<W: IsA<gtk::Widget>>(widget: &W, says: impl Fn(&W) -> Option<String> + 'static) {
    widget.set_has_tooltip(true);
    // One label for all its life: another one for each movement of the pointer would have the tooltip laid out again each time.
    let shows = OnceCell::new();
    widget.connect_query_tooltip(move |widget, _, _, _, tooltip| {
        let says = says(widget);
        if let Some(says) = &says {
            let label = shows.get_or_init(label);
            set_lines(label, says);
            tooltip.set_custom(Some(label));
        }
        says.is_some()
    });
}

fn label() -> gtk::Label {
    // A hyphen that Pango puts where it breaks a word would be taken for one of the name's.
    let attributes = pango::AttrList::new();
    attributes.insert(pango::AttrInt::new_insert_hyphens(false));
    gtk::Label::builder().attributes(&attributes).xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).max_width_chars(CHARACTERS_IN_A_LINE).lines(MOST_LINES).ellipsize(pango::EllipsizeMode::End).build()
}

fn set_lines(label: &gtk::Label, says: &str) {
    label.set_text(&says.split('\n').map(fit_for_a_tooltip).collect::<Vec<_>>().join("\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One of the letters is the widest that there is, and the lines are as many as a name in two forms can have.
    #[gtk::test]
    fn no_tooltip_is_larger_than_what_can_be_drawn() {
        let label = label();
        for letter in ["a", "W", "\u{fdfd}", "a\u{200f}", "⟨U+200F⟩"] {
            let name = letter.repeat(65_535 / letter.len());
            set_lines(&label, &format!("{name}\n{name}"));
            let (_, width, _, _) = label.measure(gtk::Orientation::Horizontal, -1);
            let (_, height, _, _) = label.measure(gtk::Orientation::Vertical, width);
            assert!(width < 2_000 && height < 4_000, "{letter}: {width}×{height}");
        }
        set_lines(&label, &format!("{}.exe", "a".repeat(65_000)));
        assert!(label.text().contains("a…a") && label.text().ends_with("a.exe"), "how it ends tells most, and has to be in the lines that there are");
        set_lines(&label, "a b.txt\na b.txt␣");
        assert_eq!(label.text(), "a b.txt\na b.txt␣");
    }
}
