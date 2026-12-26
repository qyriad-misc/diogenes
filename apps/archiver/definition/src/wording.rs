//! What things are called and what the user is told. English, until the decision
//! on translation (0002 Deferred 3).

use diogenes_ui_model::{MessageDeclaration, PhraseDeclaration, PhraseKey};

use crate::ids::*;

const fn phrase(key: PhraseKey, title_style: &'static str, sentence_style: &'static str, note: &'static str) -> PhraseDeclaration {
    PhraseDeclaration { title_style, sentence_style, note, ..PhraseDeclaration::new(key) }
}

pub(crate) const PHRASES: &[PhraseDeclaration] = &[
    phrase(PHRASE_ARCHIVE, "Archive", "archive", "Noun: one file that holds others, such as a .zip"),
    phrase(PHRASE_ARCHIVES, "Archives", "archives", "Noun, several. Also names the archives among the files a file dialog lists"),
    phrase(PHRASE_FILE, "File", "file", "Noun: one thing in an archive, a folder included"),
    phrase(PHRASE_FILES, "Files", "files", "Noun, several: things in an archive"),
    phrase(PHRASE_NAME, "Name", "Name", "Column title: what a file in an archive is called"),
    phrase(PHRASE_SIZE, "Size", "Size", "Column title: how large a file is once it is out of the archive"),
    phrase(PHRASE_MODIFIED, "Modified", "Modified", "Column title: when a file was last changed before it went into the archive"),
    phrase(PHRASE_OPENING, "Opening", "Opening", "What the app is doing while it opens an archive, or a file in one"),
    PhraseDeclaration { access_key: Some('o'), ..phrase(PHRASE_OPEN_ENTRY, "Open", "Open", "Verb: open the selected file in an archive") },
    PhraseDeclaration {
        access_key: Some('a'),
        ..phrase(PHRASE_OPEN_ANYWAY, "Open Anyway", "Open anyway", "Verb: open an archive that was refused, because it may show other files elsewhere")
    },
    phrase(PHRASE_DESTINATION, "Destination", "Destination", "Label: the folder that files are extracted into"),
    phrase(PHRASE_EXTRACTING, "Extracting", "Extracting", "What the app is doing while it takes files out of an archive"),
    PhraseDeclaration {
        access_key: Some('e'),
        ..phrase(PHRASE_EXTRACT, "Extract", "Extract", "Verb, on the button that finishes choosing a folder: take the files out of the archive, into it. The dialog's title says which files")
    },
    PhraseDeclaration {
        access_key: Some('e'),
        ..phrase(PHRASE_EXTRACT_ALL, "Extract All", "Extract all", "Verb: take every file out of an archive, into a folder that is asked for next")
    },
    PhraseDeclaration {
        access_key: Some('h'),
        ..phrase(PHRASE_EXTRACT_HERE, "Extract Here", "Extract here", "Verb: take the selected files out of an archive. \"Here\" is the folder that the archive is in")
    },
    PhraseDeclaration {
        access_key: Some('t'),
        ..phrase(PHRASE_EXTRACT_TO, "Extract To", "Extract to", "Verb: take the selected files out of an archive, into a folder that is asked for next")
    },
    phrase(PHRASE_NO_ARCHIVE_OPEN, "No Archive Open", "No archive open", "Heading of a window that shows nothing yet. \"Open\" is an adjective"),
    phrase(PHRASE_ARCHIVE_UNREADABLE, "Could Not Open Archive", "Could not open archive", "Heading where an archive's files would be. The reason follows below, in sentences"),
    phrase(PHRASE_ARCHIVE_INCOMPLETE, "Some Files Are Not Listed", "Some files are not listed", "Above a list of files that ends too early, because the archive could be read only in part"),
    phrase(PHRASE_GENERAL, "General", "General", "Title of the only page of settings"),
    phrase(PHRASE_GROUP_FOLDERS_FIRST, "Group Folders First", "Group folders first", "Setting, a yes or no: folders stand before files in every list"),
    phrase(PHRASE_WHEN_A_FILE_MANAGER_OPENS, "Opening From a File Manager", "Opening from a file manager", "Setting: what happens to an archive that is opened in the desktop's file manager. The choices follow"),
    phrase(PHRASE_SHOW_ITS_FILES, "Show Its Files", "Show its files", "Choice, of what is done with an archive: open a window with what is in it"),
    phrase(PHRASE_EXTRACT_IT_HERE, "Extract It to Its Folder", "Extract it to its folder", "Choice, of what is done with an archive: take everything out of it, into the folder that the archive itself is in"),
];

pub(crate) const MESSAGES: &[MessageDeclaration] = &[
    MessageDeclaration {
        text: "Open an archive to see what is in it.",
        note: "Below the heading \"No Archive Open\", above a button that opens one",
        ..MessageDeclaration::new(MESSAGE_NO_ARCHIVE_OPEN)
    },
    MessageDeclaration {
        text: "This archive describes its contents in more than one way. Other apps may show different files.",
        note: "Above the list of files, for as long as the archive is open. Nothing can be done about it here",
        ..MessageDeclaration::new(MESSAGE_ARCHIVE_DESCRIBED_IN_MORE_THAN_ONE_WAY)
    },
    MessageDeclaration {
        text: "This archive appears to be damaged. Some files may be missing, and other apps may show different ones.",
        note: "Above the list of files, for as long as the archive is open. \"Appears\", because another part of the app could open it",
        ..MessageDeclaration::new(MESSAGE_ARCHIVE_OPENED_THOUGH_DAMAGED)
    },
    // What the app answers for a destination that nobody gives: whoever changes that changes this.
    MessageDeclaration {
        text: "The files go to the folder that the archive is in.",
        note: "For whoever writes a script: what comes of not saying where to extract to",
        ..MessageDeclaration::new(MESSAGE_EXTRACTS_BESIDE_THE_ARCHIVE)
    },
    MessageDeclaration {
        text: "An archive that is already open is shown in any case.",
        note: "Explains the setting \"Opening from a file manager\", whose other choice is to extract the archive and show nothing",
        ..MessageDeclaration::new(MESSAGE_WHEN_A_FILE_MANAGER_OPENS)
    },
];
