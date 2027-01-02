//! The slots: each place of a plan whose words have arguments, and which.
//!
//! What a slot may have is what whoever shows the text has at hand there. Where another check refuses one of them with a better reason,
//! as `{activity}` in the question whether to go ahead, it is in the slot all the same, so that one fault is named once.

use super::PlanArgument::{
    Act, Activity, App, Because, Count, Destination, Document, Done, Error, File, Files, Folder, Folders, Free, GoOn, Item, ItemCount, Job, Jobs, Locked, Message, Modified,
    MoreFiles, Name, Needed, Number, Parts, Percent, Seconds, Size, Total, WorkedOn,
};
use super::PlanTextSlot;

/// What a window says of an open document, and of its list.
impl PlanTextSlot {
    /// "Properties for {document}".
    pub const TITLE_OF_A_DOCUMENTS_FACTS: Self = Self::new("the title of a window with the facts about a document", &[Document], &[]);
    /// "{document}", under the title.
    pub const GNOME_SUBTITLE_OF_A_DOCUMENTS_FACTS: Self = Self::new("what stands under the title of a dialog with the facts about a document", &[Document], &[]);
    /// "{count} items selected".
    pub const SEVERAL_SELECTED: Self = Self::new("what is said of several selected items", &[Count], &[]);
    /// "{count} item", of one: a word of ours may say it.
    pub const WINDOWS_ONE_IN_THE_STATUS_BAR: Self = Self::new("what the status bar says of one item", &[], &[Count]);
    /// "{count} items".
    pub const WINDOWS_SEVERAL_IN_THE_STATUS_BAR: Self = Self::new("what the status bar says of several items", &[Count], &[]);

    /// "In “{folder}”".
    pub const GNOME_FINDS_IN_THIS_FOLDER: Self = Self::new("the heading over what a search found in the folder that is open", &[Folder], &[]);
    /// "Elsewhere in “{document}”".
    pub const GNOME_FINDS_ELSEWHERE: Self = Self::new("the heading over what a search found in other folders", &[Document], &[]);
    /// "{files} of {total} files" (0061).
    pub const FOLDER_SHOWN_IN_PART: Self = Self::new("the sentence about a folder that a search shows in part", &[Files, Total], &[]);
    /// "{more_files}". It may say it by the other two instead, and that it says it at all is for a check of its own (0074 section 2).
    pub const KDE_FILES_NOT_SHOWN: Self = Self::new("the cell of a folder that a search shows in part", &[], &[MoreFiles, Files, Total]);

    /// "Spelled out: {parts}" (0071).
    pub const NAME_SPELLED_OUT: Self = Self::new("what is said of a name with something hidden in it", &[Parts], &[]);
    /// "{count} spaces".
    pub const SEVERAL_SPACES: Self = Self::new("what stands for several spaces in a name that is spelled out", &[Count], &[]);
    /// "character {number}".
    pub const HIDDEN_CHARACTER: Self = Self::new("what stands for a hidden character in a name that is spelled out", &[Number], &[]);
    /// "{count} times character {number}".
    pub const SEVERAL_HIDDEN_CHARACTERS: Self = Self::new("what stands for one hidden character several times in a name that is spelled out", &[Count, Number], &[]);
}

/// What a job is called, and what its row says.
impl PlanTextSlot {
    /// "{activity} “{worked_on}”".
    pub const JOB: Self = Self::new("what a job is called", &[Activity, WorkedOn], &[]);
    /// The same with a bare verb at hand as well.
    pub const GNOME_JOB: Self = Self::new("what a job is called", &[Activity, WorkedOn], &[Act]);
    /// "{count} operations in progress".
    pub const SEVERAL_JOBS: Self = Self::new("what several jobs together are called", &[Count], &[]);
    /// "{job}: waiting for an answer".
    pub const GNOME_JOB_THAT_WAITS_IN_A_NOTIFICATION: Self = Self::new("the line in a notification about a job that waits for an answer", &[Job], &[]);
    /// "{percent}% complete".
    pub const WINDOWS_CAPTION_OF_A_KNOWN_TOTAL: Self = Self::new("the caption of the frame of jobs whose total is known", &[Percent], &[]);

    /// "{done} of {total}".
    pub const AMOUNT_OF_A_KNOWN_TOTAL: Self = Self::new("how far a job is whose total is known", &[Done, Total], &[]);
    /// "{done}".
    pub const AMOUNT_OF_AN_UNKNOWN_TOTAL: Self = Self::new("how far a job is whose total is not known", &[Done], &[]);
    /// "Making folders: {done} of {total}".
    pub const FOLDERS_OF_A_KNOWN_TOTAL: Self = Self::new("what is said of a job that makes folders and knows how many", &[Done, Total], &[]);
    /// "Making folders: {done}".
    pub const FOLDERS_OF_AN_UNKNOWN_TOTAL: Self = Self::new("what is said of a job that makes folders and does not know how many", &[Done], &[]);
}

/// How a job ended.
impl PlanTextSlot {
    /// "{activity} “{worked_on}” has finished".
    pub const JOB_THAT_IS_DONE: Self = Self::new("the title of a job that is done", &[WorkedOn], &[Activity]);
    /// "{activity} “{worked_on}” was cancelled".
    pub const JOB_THAT_WAS_CANCELLED: Self = Self::new("the title of a job that was cancelled", &[WorkedOn], &[Activity]);
    /// "{activity} “{worked_on}” has failed".
    pub const JOB_THAT_FAILED: Self = Self::new("the title of a job that failed", &[WorkedOn], &[Activity]);
    /// "Finished {activity} “{worked_on}”".
    pub const GNOME_JOB_THAT_IS_DONE: Self = Self::new("the title of a job that is done", &[WorkedOn], &[Act, Activity]);
    /// "Cancelled {activity} “{worked_on}”".
    pub const GNOME_JOB_THAT_WAS_CANCELLED: Self = Self::new("the title of a job that was cancelled", &[WorkedOn], &[Act, Activity]);
    /// "Failed to {act} “{worked_on}”".
    pub const GNOME_JOB_THAT_FAILED: Self = Self::new("the title of a job that failed", &[WorkedOn], &[Act, Activity]);
    /// "{activity} “{worked_on}” has finished".
    pub const GNOME_TOAST: Self = Self::new("the toast about a job that is done", &[WorkedOn], &[Act, Activity]);
    /// "The folder “{folder}” could not be opened".
    pub const GNOME_FOLDER_NOT_SHOWN: Self = Self::new("what is said of a folder that could not be shown", &[Folder], &[]);
    /// "Could Not {act} {worked_on}".
    pub const KDE_TITLE_OF_WHAT_WAS_NOT_DONE: Self = Self::new("the title of a box about something that was not done", &[Act, WorkedOn], &[]);
    /// "Could Not {act}".
    pub const KDE_NAMELESS_TITLE_OF_WHAT_WAS_NOT_DONE: Self = Self::new("the title of a box about something that was not done, without a name to show", &[Act], &[]);
    /// "Details for {worked_on}".
    pub const KDE_TITLE_OF_WHAT_A_JOB_DID: Self = Self::new("the title of a box about a job that has ended", &[WorkedOn], &[]);
    /// "Details".
    pub const KDE_NAMELESS_TITLE_OF_WHAT_A_JOB_DID: Self = Self::new("the title of a box about a job that has ended, without a name to show", &[], &[]);
    /// "“{worked_on}”: {message}". Not the line of a refusal, which may be about a setting.
    pub const KDE_LINE_OF_A_JOB: Self = Self::new("the text of a box about a job", &[WorkedOn, Message], &[]);

    /// "One item was left out." Whoever fills it has the number, and that a text of one does not say it is for a check of each platform.
    pub const ONE_ITEM_OF_AN_ENDING: Self = Self::new("what is said of one item when a job has ended", &[], &[Count]);
    /// "{count} items were left out."
    pub const SEVERAL_ITEMS_OF_AN_ENDING: Self = Self::new("what is said of several items when a job has ended", &[Count], &[]);
    /// "Some items were finished before this stopped." If anybody knew how many, it would be one of the two above (0070 section 3).
    pub const UNCOUNTED_ITEMS_OF_AN_ENDING: Self = Self::new("what is said of items when a job has ended and nobody knows how many they are", &[], &[]);
    /// "{worked_on}" or "Not everything in “{worked_on}” is as you asked."
    pub const HEADING_OF_A_REPORT: Self = Self::new("what stands over the report of a job", &[WorkedOn], &[]);
    /// "It is now “{name}”."
    pub const OTHER_NAME_IN_A_REPORT: Self = Self::new("what a report says of an item that has another name now", &[Name], &[]);
}

/// What a job asks.
impl PlanTextSlot {
    /// "{activity} “{worked_on}”", in a paragraph above what is asked (0051 section 2).
    pub const JOB_THAT_ASKS: Self = Self::new("what says which job asks", &[Activity, WorkedOn], &[]);

    /// "Replace “{name}”?"
    pub const HEADING_OF_A_TAKEN_NAME: Self = Self::new("the heading of the question about a name that is taken", &[Name], &[Destination, Activity, WorkedOn]);
    /// "Something with this name is already in “{destination}”."
    pub const TEXT_OF_A_TAKEN_NAME: Self = Self::new("the text of the question about a name that is taken", &[Destination], &[Name, Activity, WorkedOn]);
    /// "Something named “{name}” is already in “{destination}”. Do you want to replace it?"
    pub const MACOS_MESSAGE_OF_A_TAKEN_NAME: Self = Self::new("the message of the question about a name that is taken", &[Name, Destination], &[]);
    /// "Size: {size}".
    pub const SIZE_OF_A_FILE: Self = Self::new("the size of a file whose name is taken", &[Size], &[]);
    /// "Last modified: {modified}".
    pub const AGE_OF_A_FILE: Self = Self::new("the date of a file whose name is taken", &[Modified], &[]);

    /// "“{locked}” is password-protected."
    pub const QUESTION_FOR_A_PASSWORD: Self = Self::new("the question for a password", &[Locked], &[]);
    /// "Password Required", over that question.
    pub const GNOME_HEADING_FOR_A_PASSWORD: Self = Self::new("the heading of the question for a password", &[], &[Locked]);
    /// "“{item}” in “{worked_on}” is password protected."
    pub const KDE_QUESTION_FOR_THE_PASSWORD_OF_AN_ITEM: Self = Self::new("the question for the password of one item", &[Item, WorkedOn], &[]);
    /// "“{worked_on}” is password protected."
    pub const KDE_QUESTION_FOR_THE_PASSWORD_OF_THE_WHOLE: Self = Self::new("the question for the password of all that a job works on", &[WorkedOn], &[]);

    /// "Problem With “{item}”". What is the matter is the engine's to say.
    pub const HEADING_OF_A_FAILED_ITEM: Self = Self::new("the heading of the question about an item that failed", &[Item], &[]);

    /// "Make {folders} Folders?"
    pub const HEADING_OF_MANY_FOLDERS: Self = Self::new("the heading of the question whether to make many folders", &[], &[Folders, ItemCount, WorkedOn, Destination, Activity]);
    /// "{item_count} items from “{worked_on}” make {folders} folders that it does not list."
    pub const TEXT_OF_MANY_FOLDERS: Self = Self::new("the question whether to make many folders", &[WorkedOn, ItemCount, Folders], &[Destination, Activity]);
    /// "One item from “{worked_on}” makes {folders} folders that it does not list."
    pub const TEXT_OF_MANY_FOLDERS_OF_ONE: Self = Self::new("the question whether to make many folders for one item", &[WorkedOn, Folders], &[ItemCount, Destination, Activity]);
    /// "Go Ahead Without Enough Space?"
    pub const HEADING_OF_TOO_LITTLE_ROOM: Self = Self::new("the heading of the question whether to go ahead without enough room", &[], &[Needed, Free, WorkedOn, Destination, Activity]);
    /// "This takes {needed}, and “{destination}” has {free} free."
    pub const TEXT_OF_TOO_LITTLE_ROOM: Self = Self::new("the question whether to go ahead without enough room", &[Destination, Needed, Free], &[WorkedOn, Activity]);
    /// "This makes one file or folder, and “{destination}” has room for {free} more."
    pub const TEXT_OF_TOO_LITTLE_ROOM_FOR_ONE: Self = Self::new("the question whether to go ahead without room for one file", &[Destination, Free], &[Needed, WorkedOn, Activity]);
    /// "{go_on}", and nothing else, which is for a check of each platform (0051 section 3).
    pub const BUTTON_THAT_GOES_ON: Self = Self::new("the button that goes ahead with a job", &[], &[GoOn]);

    /// "{app} is still at work: {jobs}."
    pub const KDE_QUESTION_BEFORE_QUITTING: Self = Self::new("the question before the app quits with a job undone", &[Jobs], &[App]);
    /// "{app} still has an operation in progress."
    pub const QUESTION_BEFORE_QUITTING: Self = Self::new("the question before the app quits with a job undone", &[], &[App]);
    /// "{app} still has {count} operations in progress."
    pub const QUESTION_BEFORE_QUITTING_WITH_SEVERAL: Self = Self::new("the question before the app quits with several jobs undone", &[Count], &[App]);
}

/// What was not done, and settings.
impl PlanTextSlot {
    /// "{activity} “{worked_on}” has failed".
    pub const HEADING_OF_A_REFUSAL: Self = Self::new("the heading over one thing that was refused", &[Activity, WorkedOn], &[]);
    /// "{activity} has failed".
    pub const HEADING_OF_SEVERAL_REFUSALS: Self = Self::new("the heading over several things of one operation that were refused", &[Activity], &[]);
    /// "Failed to {act} “{worked_on}”".
    pub const GNOME_HEADING_OF_A_REFUSAL: Self = Self::new("the heading over one thing that was refused", &[Act, WorkedOn], &[Activity]);
    /// "Failed to {act}".
    pub const GNOME_HEADING_OF_SEVERAL_REFUSALS: Self = Self::new("the heading over several things of one operation that were refused", &[Act], &[Activity]);
    /// "“{name}”: {message}". It may be a setting (0060 section 4).
    pub const LINE_OF_A_REFUSAL: Self = Self::new("the line about one thing that was refused", &[Name, Message], &[]);
    /// "And {count} more."
    pub const REFUSALS_NOT_NAMED: Self = Self::new("the line about things that were refused and are not named", &[Count], &[]);
    /// "“{folder}” is not a folder on this computer".
    pub const GNOME_NO_SUCH_DESTINATION: Self = Self::new("what is said of a chosen folder that is none here", &[Folder], &[]);
    /// "the folder that they are kept in is not there, or cannot be written to: “{folder}”."
    pub const GNOME_SETTINGS_FOLDER_IS_CLOSED: Self = Self::new("why no setting can be changed, if their folder is closed", &[Folder], &[]);
    /// "Settings cannot be changed: {because}."
    pub const GNOME_NO_SETTING_CAN_BE_CHANGED: Self = Self::new("the banner over settings that cannot be changed", &[Because], &[]);

    /// "you are not allowed to write in “{folder}”".
    pub const KDE_SETTINGS_FOLDER: Self = Self::new("why a setting was not saved, which is a matter of the folder", &[Folder], &[]);
    /// "nothing can be written in “{folder}” ({error})".
    pub const KDE_SETTINGS_FOLDER_AND_ERROR: Self = Self::new("why a setting was not saved, which the system says of the folder", &[Folder, Error], &[]);
    /// "“{file}” cannot be changed".
    pub const KDE_SETTINGS_FILE: Self = Self::new("why a setting was not saved, which is a matter of the file", &[File], &[]);
    /// "KDE had not written it {seconds} s after the last window closed".
    pub const KDE_SETTING_NOT_WRITTEN_IN_TIME: Self = Self::new("why a setting was not saved, which is a matter of time", &[Seconds], &[]);
}
