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
    phrase(PHRASE_NAME_SPELLED, "Name, Spelled Out", "Name, spelled out", "Label: a name in which something cannot be seen, with a sign or a number in its place, such as \"report.pdf␣\""),
    phrase(PHRASE_SIZE, "Size", "Size", "Column title: how large a file is once it is out of the archive"),
    phrase(PHRASE_MODIFIED, "Modified", "Modified", "Column title, and label: when a file was last changed before it went into the archive; and of an archive, when that was last changed"),
    phrase(PHRASE_KIND, "Type", "Type", "Column title, and label: what sort of file it is, as the desktop calls it, such as \"PNG image\""),
    phrase(PHRASE_PACKED_SIZE, "Packed Size", "Packed size", "Column title, and label: how much room a file takes in the archive"),
    phrase(PHRASE_ARCHIVE_SIZE, "Archive Size", "Archive size", "Label: how large the archive file itself is, on the disk"),
    phrase(PHRASE_UNPACKED_SIZE, "Unpacked Size", "Unpacked size", "Label: how large a file in the archive, or everything in it, is once it is out"),
    phrase(PHRASE_RATIO, "Packed To", "Packed to", "Column title, and label. A percentage follows: the packed size as a part of the size, so that less is better"),
    phrase(PHRASE_CREATED, "Created", "Created", "Column title, and label: when a file was made before it went into the archive"),
    phrase(PHRASE_ENCRYPTED, "Encrypted", "Encrypted", "Column title, and label: whether a password is needed for a file. Yes or no follows"),
    phrase(PHRASE_COMMENT, "Comment", "Comment", "Column title, and label: what someone wrote about a file, in the archive"),
    phrase(PHRASE_FORMAT, "Format", "Format", "Label: what sort of archive it is, such as \"ZIP\""),
    phrase(PHRASE_CONTENTS, "Contents", "Contents", "Label: whether everything in the archive has been read. It is there only while not everything has"),
    phrase(PHRASE_FILE_COUNT, "Files", "Files", "Label: how many files are in the archive"),
    phrase(PHRASE_FOLDERS, "Folders", "Folders", "Label: how many folders are in the archive"),
    phrase(PHRASE_METHODS, "Compression", "Compression", "Label: how the files in the archive are compressed. One or more names of methods follow, such as \"Deflate\""),
    phrase(PHRASE_STORED, "Stored", "Stored", "Among the names of methods beside the label \"Compression\": some files are in the archive as they are, not compressed"),
    phrase(PHRASE_ENCRYPTION, "Encryption", "Encryption", "Label: how much of the archive is encrypted"),
    phrase(PHRASE_SAME_NAMES, "Files That Share a Name", "Files that share a name", "Label: how many files in the archive have the name of another one, so that they cannot all be extracted to one place"),
    phrase(PHRASE_SHARED_DATA, "Files That Share Data", "Files that share data", "Label: for how many files the archive has some of its bytes only once, for several of them"),
    phrase(PHRASE_DATA_BEFORE, "Data Before the Archive", "Data before the archive", "Label: how much there is in the file in front of where the archive begins, as in one that extracts itself"),
    phrase(PHRASE_DATA_AFTER, "Data After the Archive", "Data after the archive", "Label: how much there is in the file behind where the archive ends"),
    phrase(PHRASE_CONTRADICTIONS, "Contradictions", "Contradictions", "Label: an archive describes everything in it twice. How often the two do not agree, or how far that is known, follows"),
    phrase(PHRASE_OPENING, "Opening", "Opening", "What the app is doing while it opens an archive, or a file in one"),
    phrase(PHRASE_OPEN, "Open", "Open", "Verb, in a heading after \"Failed to\" or \"Could Not\" and before a file's name"),
    PhraseDeclaration { access_key: Some('o'), ..phrase(PHRASE_OPEN_ENTRY, "Open", "Open", "Verb: open the selected file in an archive") },
    PhraseDeclaration {
        access_key: Some('a'),
        ..phrase(PHRASE_OPEN_ANYWAY, "Open Anyway", "Open anyway", "Verb: open an archive that was refused, because it may show other files elsewhere")
    },
    PhraseDeclaration {
        access_key: Some('o'),
        ..phrase(
            PHRASE_OPEN_ENTRY_ANYWAY,
            "Open Anyway",
            "Open anyway",
            "Verb, on a button beside \"Cancel\": open the selected file of an archive although there may be too little room for it on the disk. \
             Not the command of the same name for an archive that was refused, which is \"open-anyway\"",
        )
    },
    phrase(PHRASE_DESTINATION, "Destination", "Destination", "Label: the folder that files are extracted into"),
    phrase(PHRASE_EXTRACTING, "Extracting", "Extracting", "What the app is doing while it takes files out of an archive"),
    PhraseDeclaration {
        access_key: Some('e'),
        ..phrase(PHRASE_EXTRACT, "Extract", "Extract", "Verb, on the button that finishes choosing a folder: take the files out of the archive, into it. The dialog's title says which files. Also in a heading, after \"Failed to\" or \"Could Not\" and before the archive's name")
    },
    PhraseDeclaration {
        access_key: Some('e'),
        ..phrase(
            PHRASE_EXTRACT_ANYWAY,
            "Extract Anyway",
            "Extract anyway",
            "Verb, on a button beside \"Cancel\": take the files out of the archive although there may be too little room for them, or although they make very many folders",
        )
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
    phrase(PHRASE_ORDER_OF_NAMES, "Order of Names", "Order of names", "Setting: which of two names stands first in a list, where there are digits in them. The choices follow"),
    phrase(PHRASE_NUMBERS_BY_VALUE, "2 Before 10", "2 before 10", "Choice, of how names are ordered: \"file 2\" stands before \"file 10\", because 2 is less"),
    phrase(PHRASE_DIGIT_BY_DIGIT, "10 Before 2", "10 before 2", "Choice, of how names are ordered: \"file 10\" stands before \"file 2\", because digits are compared one by one"),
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
    MessageDeclaration {
        text: "This app cannot extract some of the files in this archive, because they are encrypted or compressed in a way that it does not know.",
        note: "Above the list of files, for as long as the archive is open",
        ..MessageDeclaration::new(MESSAGE_SOME_FILES_CANNOT_BE_EXTRACTED)
    },
    // Values of facts. A platform that puts no full stop after a value leaves it out.
    MessageDeclaration {
        text: "Still being read.",
        note: "Beside the label \"Contents\": not everything in the archive has been read yet, and what is missing below is not known",
        ..MessageDeclaration::new(MESSAGE_STILL_READING)
    },
    MessageDeclaration {
        text: "Not known: the archive was not read to its end.",
        note: "Beside the label \"Contents\": what is missing below will not be known",
        ..MessageDeclaration::new(MESSAGE_NOT_READ_TO_ITS_END)
    },
    MessageDeclaration {
        text: "Not known: this file could not be read as an archive.",
        note: "Beside the label \"Contents\": it is no archive, or it could not be opened. The page beside it says which",
        ..MessageDeclaration::new(MESSAGE_NOT_READ_AS_AN_ARCHIVE)
    },
    MessageDeclaration {
        text: "More than any disk can hold.",
        note: "Beside the labels for the size of what is in an archive: the sizes that it says come to more than 18 million terabytes. No archive that was made to be used says that",
        ..MessageDeclaration::new(MESSAGE_MORE_THAN_CAN_BE)
    },
    MessageDeclaration {
        text: "None.",
        note: "Beside the label \"Encryption\"",
        ..MessageDeclaration::new(MESSAGE_NOTHING_ENCRYPTED)
    },
    MessageDeclaration {
        text: "Some files.",
        note: "Beside the label \"Encryption\"",
        ..MessageDeclaration::new(MESSAGE_SOME_FILES_ENCRYPTED)
    },
    MessageDeclaration {
        text: "All files, and their names.",
        note: "Beside the label \"Encryption\"",
        ..MessageDeclaration::new(MESSAGE_NAMES_ENCRYPTED_TOO)
    },
    MessageDeclaration {
        text: "Compared {compared} of {total} items so far.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. None was found yet",
        ..MessageDeclaration::new(MESSAGE_COMPARED_SO_FAR)
    },
    MessageDeclaration {
        text: "Still being compared.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. The archive has only one, so that there is no number to tell",
        ..MessageDeclaration::new(MESSAGE_STILL_COMPARED)
    },
    MessageDeclaration {
        text: "{found} found. Compared {compared} of {total} items so far.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. {found} is a number",
        ..MessageDeclaration::new(MESSAGE_FOUND_AND_COMPARED_SO_FAR)
    },
    MessageDeclaration {
        text: "At least {found} found. Compared {compared} of {total} items so far.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. One that differs in two ways may count once or twice. {found} is a number",
        ..MessageDeclaration::new(MESSAGE_FOUND_AT_LEAST_AND_COMPARED_SO_FAR)
    },
    MessageDeclaration {
        text: "None found.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. All were compared",
        ..MessageDeclaration::new(MESSAGE_NONE_FOUND)
    },
    MessageDeclaration {
        text: "{found} found.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. All were compared. {found} is a number",
        ..MessageDeclaration::new(MESSAGE_FOUND)
    },
    MessageDeclaration {
        text: "At least {found} found.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. All were compared, and one that differs in two ways may count once or twice. {found} is a number",
        ..MessageDeclaration::new(MESSAGE_FOUND_AT_LEAST)
    },
    MessageDeclaration {
        text: "Not known for all items.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. The comparison was stopped, and had found none",
        ..MessageDeclaration::new(MESSAGE_NOT_KNOWN_FOR_ALL)
    },
    MessageDeclaration {
        text: "At least {found} found. Not known for all items.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. The comparison was stopped. {found} is a number",
        ..MessageDeclaration::new(MESSAGE_FOUND_AND_NOT_KNOWN_FOR_ALL)
    },
    MessageDeclaration {
        text: "Found. What is said of the items cannot all be true.",
        note: "Beside the label \"Contradictions\", which is about how often the two descriptions of a file or folder in the archive differ. The comparison was given up, because the descriptions claim more than fits into the file",
        ..MessageDeclaration::new(MESSAGE_CANNOT_ALL_BE_TRUE)
    },
];
