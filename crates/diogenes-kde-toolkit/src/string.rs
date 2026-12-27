//! Strings across the ABI: UTF-8 with a length, both ways (0004 D3.7).

use std::borrow::Cow;

use diogenes_kde_qt6c_sys::{libqt_free, libqt_string};

/// A string argument. The ABI copies it before the call returns, so it is
/// only ever made in the argument list of the call that uses it.
pub(crate) fn lent(text: &str) -> libqt_string {
    libqt_string { len: text.len(), data: text.as_ptr().cast() }
}

/// `text`, or if Qt could take that for markup, markup that shows it and nothing else. Not for what somebody else is given too, who does not
/// read markup: a screen reader is told of a tab by its tool tip.
pub(crate) fn shown_as_it_is(text: &str) -> Cow<'_, str> {
    // What `Qt::mightBeRichText` looks for (qtextdocument.cpp, v6.12.1).
    if !text.contains('<') && !text.contains("&lt;") {
        return Cow::Borrowed(text);
    }
    Cow::Owned(format!("<p style=\"white-space:pre-wrap\">{}</p>", escaped(text)))
}

/// `text` with nothing in it that means something in Qt's markup, for where markup is what is
/// wanted.
pub(crate) fn escaped(text: &str) -> String {
    let mut markup = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => markup.push_str("&amp;"),
            '<' => markup.push_str("&lt;"),
            '>' => markup.push_str("&gt;"),
            '\n' => markup.push_str("<br/>"),
            character => markup.push(character),
        }
    }
    markup
}

/// `text`, so that Qt does not take it for markup: for a label that guesses, and that nobody can tell because KDE makes it. Nor is there
/// markup in it for whoever does not guess, as Plasma's list of jobs, or a screen reader that is told a tab's tool tip. What looks like a tag has a U+2060 in it, which is nowhere to be seen.
pub(crate) fn never_taken_for_markup(text: &str) -> Cow<'_, str> {
    // What `Qt::mightBeRichText` looks for (qtextdocument.cpp, v6.12.1). A tag has letters and digits after its "<" and nothing else.
    if !text.contains('<') && !text.contains("&lt;") {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace("&lt;", "&\u{2060}lt;").replace('<', "<\u{2060}"))
}

/// `text` as the title of a window that reads so. Qt has the mark of a document with unsaved changes in the place of a `[*]`, and shows
/// two of them as one that means nothing (`QWidget::windowTitle`).
pub(crate) fn as_title(text: &str) -> Cow<'_, str> {
    const PLACE_OF_THE_MARK: &str = "[*]";
    if !text.contains(PLACE_OF_THE_MARK) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace(PLACE_OF_THE_MARK, "[*][*]"))
}

/// Reads a string that belongs to C++ and is valid now.
///
/// `QString::toUtf8` always yields valid UTF-8 (a lone surrogate becomes a
/// replacement), but a `QByteArray` crosses the same way and need not.
///
/// # Safety
///
/// `text.data` points to `text.len` bytes that nothing changes for `'a`, or
/// `text.len` is 0.
pub(crate) unsafe fn read<'a>(text: libqt_string) -> Cow<'a, str> {
    if text.len == 0 {
        return Cow::Borrowed("");
    }
    // SAFETY: the caller's promise; the empty case, where the pointer may be
    // null, returned above.
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text.data.cast(), text.len) })
}

/// A string the ABI returned: malloc'd, ours to free.
#[derive(Debug)]
pub struct KdeReturnedString(libqt_string);

impl KdeReturnedString {
    /// # Safety
    ///
    /// `text` was just returned by a function of the ABI that returns
    /// `libqt_string` by value, and has not been freed.
    pub(crate) unsafe fn from_raw(text: libqt_string) -> Self {
        KdeReturnedString(text)
    }

    pub fn as_str(&self) -> Cow<'_, str> {
        // SAFETY: the buffer is ours, holds `len` bytes, and lives as long as `self`.
        unsafe { read(self.0) }
    }
}

impl Drop for KdeReturnedString {
    fn drop(&mut self) {
        // SAFETY: allocated by the ABI with `malloc` and owned by us; `free`
        // accepts null.
        unsafe { libqt_free(self.0.data.cast_mut().cast()) };
    }
}

#[cfg(test)]
mod tests {
    use super::{as_title, never_taken_for_markup, shown_as_it_is};

    #[test]
    fn a_file_named_like_markup_is_no_markup() {
        assert_eq!(shown_as_it_is("/a<b>&amp;.zip"), "<p style=\"white-space:pre-wrap\">/a&lt;b&gt;&amp;amp;.zip</p>");
        assert_eq!(shown_as_it_is("/&lt;b.zip"), "<p style=\"white-space:pre-wrap\">/&amp;lt;b.zip</p>");
        assert_eq!(shown_as_it_is("/a & b.zip"), "/a & b.zip");
    }

    #[test]
    fn what_kde_guesses_about_is_not_made_to_look_like_markup() {
        assert_eq!(never_taken_for_markup("/<img src=x>&lt;b>.zip"), "/<\u{2060}img src=x>&\u{2060}lt;b>.zip");
        assert_eq!(never_taken_for_markup("/a & b.zip"), "/a & b.zip");
    }

    #[test]
    fn a_title_has_the_mark_of_no_document() {
        assert_eq!(as_title("a[*]b[*][*].zip"), "a[*][*]b[*][*][*][*].zip");
        assert_eq!(as_title("a[1].zip"), "a[1].zip");
    }
}
