//! The one place where the end of a job becomes words (0012 C5.2), for what every job has: the
//! errors of starting one, and what it left behind. The words of an archive's own errors are
//! made in `diogenes-job-proto`, out of the same few helpers, which is why those are public (0052).
//!
//! It says what happened, to what, and what can be done. Text from the operating system is passed
//! on as it came, without its number. English until the translation design (0012 Deferred 2).

use crate::{JobFailure, JobInPlace, JobItemLabel, JobStartError, JobSyscall, JobSyscallSite, JobWirePath};

/// The file or folder that a failure is about, as a person knows it.
pub fn label_of_path(path: &JobWirePath) -> JobItemLabel {
    JobItemLabel(path.os.to_string_lossy())
}

/// The system's words without the "(os error 2)" that the standard library puts after them:
/// the number says nothing to a person that the words do not, and whoever looks it up has it in
/// the log's own words for the same end and in the typed error.
pub fn without_its_number(error: &str) -> &str {
    let numbered = error.strip_suffix(')').and_then(|error| error.rsplit_once(" (os error "));
    match numbered {
        // Unless the number is all there is.
        Some((words, number)) if !words.is_empty() && number.trim_start_matches('-').bytes().all(|digit| digit.is_ascii_digit()) => words,
        _ => error,
    }
}

/// A sentence that ends in words of somebody else's, with the full stop they may lack: another
/// sentence follows it on a page.
pub fn closed(mut sentence: String) -> String {
    if !sentence.ends_with(['.', '!', '?']) {
        sentence.push('.');
    }
    sentence
}

pub(crate) fn of_start_error(error: &JobStartError) -> JobFailure {
    match error {
        JobStartError::BuildMismatch { host, worker } => JobFailure {
            what: format!("The app and its helper program are from different builds ({host} and {worker}), so the job was not started."),
            to: None,
            remedy: Some("Quit the app and open it again. If that does not help, reinstall it.".to_owned()),
            way_past: None,
        },
        JobStartError::WorkerNotSpawned { program, error } => JobFailure {
            what: closed(format!("The app's helper program could not be started: {}", without_its_number(error))),
            to: Some(label_of_path(program)),
            remedy: Some("If the file is missing, reinstall the app.".to_owned()),
            way_past: None,
        },
        JobStartError::WorkerSaidNoHello { program, error } => JobFailure {
            what: closed(format!("The app's helper program started but did not answer: {}", without_its_number(error))),
            to: Some(label_of_path(program)),
            remedy: Some("Try again. If it keeps happening, reinstall the app.".to_owned()),
            way_past: None,
        },
        JobStartError::JournalNotWritten { journal, error } => JobFailure {
            what: closed(format!("The job was not started, because the record needed to clean up after it could not be written: {}", without_its_number(error))),
            to: Some(label_of_path(journal)),
            remedy: Some("Check that this location can be written to and is not full.".to_owned()),
            way_past: None,
        },
        JobStartError::DestinationDeviceStuck { stuck: _, site } => JobFailure {
            what: format!("The job was not started, because another job is still waiting for the same device ({}).", site_in_words(site)),
            to: Some(JobItemLabel(site.shown())),
            remedy: Some("Reconnect the device, or choose a destination on another one.".to_owned()),
            way_past: None,
        },
        JobStartError::NotPrepared { error } => JobFailure {
            what: closed(format!("The job could not be prepared: {}", without_its_number(error))),
            to: None,
            remedy: Some("Try again. If it keeps happening, quit the app and open it again.".to_owned()),
            way_past: None,
        },
    }
}

pub(crate) fn of_left_behind(places: &[JobWirePath]) -> String {
    let places: Vec<String> = places.iter().map(|place| format!("“{}”", place.os.to_string_lossy())).collect();
    format!("Unfinished files were left in {}. The app will try to remove them when it next starts.", places.join(", "))
}

/// Of a job that was stopped or stopped by itself: that what it had finished is there, and how many things that are (0070
/// section 3). `None` if it is known that there are none. True also of a file that took another's place, and if
/// somebody has removed them since.
pub fn of_things_in_place(in_place: JobInPlace) -> Option<String> {
    let JobInPlace { things, may_be_more } = in_place;
    Some(match (things, may_be_more) {
        (0, false) => return None,
        (1, false) => "One item was finished before this stopped, and was not removed.".to_owned(),
        (things, false) => format!("{things} items were finished before this stopped, and were not removed."),
        (0, true) => "Some items may have been finished before this stopped.".to_owned(),
        (_, true) => "Some items were finished before this stopped, and were not removed.".to_owned(),
    })
}

fn site_in_words(site: &JobSyscallSite) -> &'static str {
    match site.call {
        JobSyscall::Open => "opening a file",
        JobSyscall::Read => "reading",
        JobSyscall::Write => "writing",
        JobSyscall::Close => "closing a file",
        JobSyscall::Sync => "waiting for data to reach the disk",
        JobSyscall::Rename => "renaming a file",
        JobSyscall::Remove => "removing a file",
        JobSyscall::CreateDirectory => "creating a folder",
        JobSyscall::ReadMetadata => "looking at a file",
    }
}
