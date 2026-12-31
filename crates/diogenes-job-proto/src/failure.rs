//! The one place where an archive's job's typed error becomes words (0012 C5.2). Those of every
//! other end are made in `diogenes_job_model::words`.
//!
//! Four platforms, the command line and automation all show what this says, so
//! it says what happened, to what, and what can be done, and it never offers
//! advice that would not help. Text from the operating system is passed on as it
//! came, without its number. English until the translation design (0012 Deferred 2).
//!
//! No sentence of [`JobError::failure`] names a backend or an offset (0024 item 3).
//! Neither is anything a person can act on, and a backend's own text may hold
//! both, so none of it is passed on: the sentences are made of what is typed. All
//! of it is in [`diagnosis_of_end`], which is for the log, and in the typed
//! error, which is for a script.

use diogenes_archive_model::{
    ArchiveDispute, ArchiveEncryptionScheme, ArchiveFeature, ArchiveVerb, BackendCandidate, BackendExclusionOrigin, BackendRefusal, EntryCompressionMethod, EntryPath,
};
use diogenes_job_model::words::{closed, label_of_path, without_its_number};
use diogenes_job_model::{JobEnd, JobFailure, JobFailureWayPast, JobItemLabel, JobRoomLacking, JobSyscall, JobWorkerExit};

use crate::{ArchiveJobEnding, ArchiveJobReport, JobError, JobMakes};

impl JobError {
    /// What to tell a person: about the cause alone, without what the job left behind, which
    /// [`JobEnd::failure`] adds.
    pub fn failure(&self) -> JobFailure {
        of_error(self)
    }
}

/// An end for whoever looks into it: who said what, in their own words,
/// with names and offsets. For the log and never for a page (0024 item 3). `None` where
/// [`JobEnd::failure`] is.
pub fn diagnosis_of_end(end: &JobEnd, archive: Option<&ArchiveJobEnding>) -> Option<String> {
    let failure = end.failure()?;
    Some(match archive {
        Some(ArchiveJobEnding::Reported(ArchiveJobReport { error: Some(error), .. })) => diagnosis_of_error(error).unwrap_or(failure.what),
        Some(ArchiveJobEnding::WorkerDied { candidate: Some(candidate), .. }) => format!("{} It was using “{}”.", failure.what, name_of(candidate)),
        _ => failure.what,
    })
}

/// What a person is told of a worker that went away without a word.
pub(crate) fn of_worker_death(exit: JobWorkerExit, candidate: Option<&BackendCandidate>, last_entry: Option<&EntryPath>) -> JobFailure {
    let (while_doing, remedy) = match candidate {
        Some(_) => ("It was working on the archive.", "Try again. If it stops again with this archive, another app may be able to open it."),
        None => ("It had not begun to read an archive.", "Try again. If it keeps happening, reinstall the app."),
    };
    JobFailure {
        what: format!("The part of the app that does this stopped unexpectedly ({}). {while_doing}", exit_in_words(exit)),
        to: last_entry.map(label_of_entry),
        remedy: Some(remedy.to_owned()),
        way_past: None,
    }
}

/// There is no command that reads an open archive again, and to open one that is open only
/// brings it to the front.
const OPEN_IT_ANEW: &str = "Close the archive, open it again, and try once more.";

/// What [`of_error`] leaves out, for the errors of which it leaves something out.
fn diagnosis_of_error(error: &JobError) -> Option<String> {
    Some(match error {
        JobError::NoBackendAccepted { passed_over, .. } if passed_over.is_empty() => "no rule speaks of this format, so nobody was asked".to_owned(),
        JobError::NoBackendAccepted { passed_over, .. } => {
            let refusals: Vec<String> =
                passed_over.iter().map(|(candidate, refusal)| format!("{}: {}", name_of(candidate), refusal_in_words(refusal))).collect();
            refusals.join("; ")
        }
        JobError::ArchiveDisputed { by, asked, dispute, .. } => {
            let readings: Vec<String> = dispute
                .readings
                .iter()
                .map(|reading| format!("the directory at offset {} ({} bytes; entries: {})", reading.directory.offset, reading.directory.len, reading.entries))
                .collect();
            let readings = if readings.is_empty() { "none".to_owned() } else { readings.join("; ") };
            format!("{} was asked for the reading {asked:?} and found that {}; what can be opened: {readings}", name_of(by), dispute.what)
        }
        JobError::HandOffNotVerified { from, why, to, entry, matches } => format!(
            "“{}”, which listed the archive, could not do this ({}). “{}” could not take over, because {matches} of its entries match entry number {} and exactly one must.",
            from.backend.0,
            refusal_in_words(why),
            name_of(to),
            entry.ordinal
        ),
        JobError::DelegateResultDiffers { delegate, difference } => format!("what “{}” extracted is not what the archive lists: {difference}", delegate.0),
        JobError::ArchiveDamaged { what, .. } => format!("the archive is damaged: {what}"),
        JobError::NotEnoughRoom { makes, free_files, free_bytes, .. } => {
            let known = |number: &Option<u64>| number.map_or_else(|| "not known".to_owned(), |number| number.to_string());
            let JobMakes { entries, files, folders, unlisted_folders, bytes } = makes;
            format!("{entries} entries make {files} files and {folders} folders ({unlisted_folders} not listed) with {} bytes; free are {} files and {} bytes", known(bytes), known(free_files), known(free_bytes))
        }
        JobError::ArchiveLeadsElsewhere { archive, held_to, found } => {
            format!("“{}” leads to “{}” now, and the open archive is “{}”", archive.os.to_string_lossy(), found.to_string_lossy(), held_to.to_string_lossy())
        }
        JobError::ArchiveNotOpened { archive, error } => format!("{:?} of “{}”: {error}", JobSyscall::Open, archive.os.to_string_lossy()),
        JobError::Io { site, error } => format!("{:?} of “{}”: {error}", site.call, site.path.os.to_string_lossy()),
        JobError::ArchiveChangedSinceListed { .. }
        | JobError::ListingNoLongerMatches { .. }
        | JobError::PasswordRequired { .. }
        | JobError::MakesTooManyFolders { .. }
        | JobError::ReplaceLeftOriginal { .. }
        | JobError::ReplaceLeftNameVacant { .. } => return None,
    })
}

fn of_error(error: &JobError) -> JobFailure {
    match error {
        JobError::ArchiveChangedSinceListed { archive, .. } => JobFailure {
            what: "The archive has been changed by something else since it was opened, so nothing more was done with it.".to_owned(),
            to: Some(label_of_path(archive)),
            remedy: Some(OPEN_IT_ANEW.to_owned()),
            way_past: None,
        },
        // The two places are for the log, and not for a person.
        JobError::ArchiveLeadsElsewhere { archive, held_to: _, found: _ } => JobFailure {
            what: "This name leads to another file now than to the one that was opened, so nothing was done with it.".to_owned(),
            to: Some(label_of_path(archive)),
            remedy: Some("To use the file that it leads to now, open that and try once more.".to_owned()),
            way_past: None,
        },
        JobError::ListingNoLongerMatches { archive, wanted, .. } => JobFailure {
            what: format!("Entry number {} of the archive is no longer the one that was listed, so nothing more was done with it.", wanted.ordinal),
            to: Some(label_of_path(archive)),
            remedy: Some(OPEN_IT_ANEW.to_owned()),
            way_past: None,
        },
        JobError::NoBackendAccepted { archive, passed_over } => {
            let (what, remedy) = of_refusals(passed_over);
            JobFailure { what, to: Some(label_of_path(archive)), remedy: remedy.map(str::to_owned), way_past: None }
        }
        JobError::ArchiveDisputed { archive, by: _, asked: _, dispute } => {
            let (what, remedy, way_past) = of_dispute(dispute);
            JobFailure { what, to: Some(label_of_path(archive)), remedy: Some(remedy), way_past }
        }
        JobError::HandOffNotVerified { .. } => JobFailure {
            what: "This needs another way of reading the archive than the one that listed it, and the two do not show the same entries. So nothing more was done with it.".to_owned(),
            to: None,
            remedy: Some(OPEN_IT_ANEW.to_owned()),
            way_past: None,
        },
        JobError::DelegateResultDiffers { delegate: _, difference } => JobFailure {
            what: closed(format!("What was extracted is not what the archive lists, so none of it was kept: {difference}")),
            to: None,
            remedy: Some("Another app may be able to extract it.".to_owned()),
            way_past: None,
        },
        JobError::PasswordRequired { archive, for_entry } => JobFailure {
            what: match for_entry {
                Some(_) => "This entry is encrypted, and no password was given that opens it.".to_owned(),
                None => "The archive is encrypted, and no password was given that opens it.".to_owned(),
            },
            to: Some(for_entry.as_ref().map_or_else(|| label_of_path(archive), label_of_entry)),
            remedy: Some("Try again with the right password.".to_owned()),
            way_past: None,
        },
        JobError::ArchiveDamaged { archive, what: _ } => JobFailure {
            what: "The archive is damaged, and could not be read to its end.".to_owned(),
            to: Some(label_of_path(archive)),
            remedy: Some("If it was downloaded or copied, get it again.".to_owned()),
            way_past: None,
        },
        JobError::MakesTooManyFolders { archive, entries, folders, is_all } => JobFailure {
            what: if *is_all {
                format!("This archive makes {} folders that it does not list, for {}. Nothing was extracted.", grouped(*folders), items(*entries))
            } else {
                format!("This archive makes more than {} folders that it does not list, for its first {}. It was stopped there.", grouped(*folders), items(*entries))
            },
            to: Some(label_of_path(archive)),
            remedy: Some("If you trust it, allow it to make many folders.".to_owned()),
            way_past: None,
        },
        JobError::NotEnoughRoom { destination, makes, free_files, free_bytes } => {
            let name = destination.last_name_lossy();
            let JobMakes { files, folders, bytes, .. } = *makes;
            JobFailure {
                what: match JobRoomLacking::of(files, folders, bytes, *free_files, *free_bytes) {
                    Some(JobRoomLacking::Bytes { needed, free }) => {
                        format!("Extracting this takes {}, and “{name}” has {} free. Nothing was extracted.", size_in_words(needed), size_in_words(free))
                    }
                    // One is lacked only where there is room for none.
                    Some(JobRoomLacking::Files { needed: 1, free: _ }) => format!("Extracting this makes a file or folder, and “{name}” has room for no more. Nothing was extracted."),
                    Some(JobRoomLacking::Files { needed, free }) => {
                        format!("Extracting this makes {} files and folders, and “{name}” has room for {} more. Nothing was extracted.", grouped(needed), grouped(free))
                    }
                    None => format!("There is not enough space in “{name}”. Nothing was extracted."),
                },
                to: Some(label_of_path(destination)),
                remedy: Some("Free some space, or choose another disk.".to_owned()),
                way_past: None,
            }
        }
        JobError::ArchiveNotOpened { archive, error } => JobFailure {
            what: closed(format!("The archive could not be opened: {}", without_its_number(error))),
            to: Some(label_of_path(archive)),
            remedy: Some(CHECK_THAT_IT_IS_THERE.to_owned()),
            way_past: None,
        },
        JobError::Io { site, error } => JobFailure {
            what: closed(format!("{}: {}", what_failed(site.call), without_its_number(error))),
            to: Some(JobItemLabel(site.shown())),
            // For opening alone, where one of three things is nearly always wrong,
            // whether the file was to be read or made. A disk that is full, or
            // fails half way, wants other advice, and `error` is only words.
            remedy: (site.call == JobSyscall::Open).then(|| CHECK_THAT_IT_IS_THERE.to_owned()),
            way_past: None,
        },
        JobError::ReplaceLeftOriginal { archive, staged, error } => JobFailure {
            what: closed(format!("The changed archive could not be put in place of the original, which is untouched: {}", without_its_number(error))),
            to: Some(label_of_path(archive)),
            remedy: Some(format!("The changed archive is “{}”. Move it yourself, or try again.", staged.os.to_string_lossy())),
            way_past: None,
        },
        JobError::ReplaceLeftNameVacant { archive, original, staged, error } => JobFailure {
            what: closed(format!("Replacing the archive failed half way, and there is now no file of its name: {}", without_its_number(error))),
            to: Some(label_of_path(archive)),
            remedy: Some(match original {
                Some(original) => format!(
                    "The original is now “{}” and the changed archive is “{}”. Rename the one you want to keep.",
                    original.os.to_string_lossy(),
                    staged.os.to_string_lossy()
                ),
                None => format!("The changed archive is “{}”. Rename it to put it in place.", staged.os.to_string_lossy()),
            }),
            way_past: None,
        },
    }
}

/// What to say when no candidate did it, and what to do: what the refusals come
/// to. Whoever opened the wrong file, a damaged one and one of a kind that is not
/// supported has three different things to do next. The refusals themselves are
/// told by [`diagnosis_of_end`] and by `JobDiagnostic::BackendPassedOver`.
fn of_refusals(passed_over: &[(BackendCandidate, BackendRefusal)]) -> (String, Option<&'static str>) {
    const ANOTHER_APP: &str = "Another app may be able to open it.";
    let all = |fits: fn(&BackendRefusal) -> bool| passed_over.iter().all(|(_, refusal)| fits(refusal));
    let is_damaged = passed_over.iter().any(|(_, refusal)| matches!(refusal, BackendRefusal::Malformed { .. }));
    let lacks = passed_over.iter().find_map(|(_, refusal)| match refusal {
        BackendRefusal::Unsupported(feature) => trait_in_words(feature),
        _ => None,
    });

    if all(|refusal| matches!(refusal, BackendRefusal::NotOffered { verb: ArchiveVerb::List, .. })) {
        // Also when nobody was asked, because no rule speaks of its format.
        ("This app cannot open this kind of archive.".to_owned(), Some(ANOTHER_APP))
    } else if all(|refusal| matches!(refusal, BackendRefusal::NotThisFormat)) {
        let remedy = "Check that it is the file you meant. If it was downloaded or copied, get it again.";
        ("This does not look like an archive.".to_owned(), Some(remedy))
    } else if is_damaged {
        ("This archive is damaged, or was cut short.".to_owned(), Some("If it was downloaded or copied, get it again."))
    } else if let Some(lacks) = lacks {
        (format!("This archive {lacks}, which this app does not support."), Some(ANOTHER_APP))
    } else if let Some(because) = passed_over.iter().find_map(|(_, refusal)| match refusal {
        // It crashed. Nobody turned it off, and nobody here can turn it on.
        BackendRefusal::Excluded(exclusion) if exclusion.origin == BackendExclusionOrigin::HealthLedger => Some(&exclusion.because),
        _ => None,
    }) {
        (closed(format!("The part of this app that could do this is not used for this archive: {because}")), Some(ANOTHER_APP))
    } else if let Some(because) = passed_over.iter().find_map(|(_, refusal)| match refusal {
        // Words of whoever forbade it, a person among them, and not of a backend.
        BackendRefusal::Excluded(exclusion) => Some(&exclusion.because),
        _ => None,
    }) {
        (closed(format!("The part of this app that could do this is turned off: {because}")), None)
    } else {
        ("This app cannot do this with the archive.".to_owned(), None)
    }
}

/// 0024 item 3's words. The two readings are told apart by nothing but how many
/// items they have: which is right cannot be judged from a page.
fn of_dispute(dispute: &ArchiveDispute) -> (String, String, Option<JobFailureWayPast>) {
    let mut what = "This archive describes its contents in more than one way, and other apps may show different files.".to_owned();
    if let [first, others @ ..] = &dispute.readings[..]
        && !others.is_empty()
    {
        let others: Vec<String> = others.iter().map(|reading| format!("another has {}", reading.entries)).collect();
        what += &format!(" One description has {}, {}.", items(first.entries), others.join(", "));
    }

    let mut remedy = "If it was downloaded or copied, get it again.".to_owned();
    let way_past = (!dispute.readings.is_empty()).then_some(JobFailureWayPast::OpenPreferredReading);
    if way_past.is_some() {
        remedy += " If you know where it came from, you can open it anyway.";
    }
    (what, remedy, way_past)
}

fn items(count: u64) -> String {
    if count == 1 { "1 item".to_owned() } else { format!("{} items", grouped(count)) }
}

/// "380,000". English, as the sentences are.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// "1.6 GB", in powers of ten, as disks are sold and as two of the four platforms write it.
fn size_in_words(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["kB", "MB", "GB", "TB", "PB", "EB"];
    // In tenths of a unit, so that what rounds up to a thousand of one is said as one of the next.
    let mut unit = 1000u128;
    for name in UNITS {
        let tenths = (u128::from(bytes) * 10 + unit / 2) / unit;
        if tenths < 10_000 && bytes >= 1000 {
            return format!("{}.{} {name}", tenths / 10, tenths % 10);
        }
        unit *= 1000;
    }
    if bytes == 1 { "1 byte".to_owned() } else { format!("{bytes} bytes") }
}

/// A clause about an archive that needs `feature`. `None` for one that has only the
/// words of the backend that lacks it.
fn trait_in_words(feature: &ArchiveFeature) -> Option<String> {
    match feature {
        ArchiveFeature::Method(_) => Some(format!("uses {}", feature_in_words(feature))),
        // Not a kind of encryption a person has heard of, but what they notice of it.
        ArchiveFeature::Encryption(ArchiveEncryptionScheme::EncryptedHeaders) => Some("does not say what is in it without a password".to_owned()),
        ArchiveFeature::Encryption(scheme) => Some(format!("is encrypted with {}", encryption_in_words(scheme))),
        ArchiveFeature::MultiVolume => Some("is one of several parts".to_owned()),
        ArchiveFeature::Other(_) => None,
    }
}

fn label_of_entry(entry: &EntryPath) -> JobItemLabel {
    JobItemLabel(entry.decoded.clone())
}

fn name_of(candidate: &BackendCandidate) -> &str {
    match candidate {
        BackendCandidate::Backend(id) => &id.0,
        BackendCandidate::Delegate(id) => &id.0,
    }
}

fn exit_in_words(exit: JobWorkerExit) -> String {
    match exit {
        // A Windows crash is an NTSTATUS, which is looked up in hexadecimal.
        JobWorkerExit::Code(code) if code < 0 => format!("exit code 0x{code:08X}"),
        JobWorkerExit::Code(code) => format!("exit code {code}"),
        JobWorkerExit::Signal(signal) => format!("signal {signal}"),
    }
}

/// One of the three is nearly always what is wrong if something cannot be opened.
const CHECK_THAT_IT_IS_THERE: &str = "Check that the file or folder is where it should be, that you are allowed to use it, and that the disk it is on is connected.";

/// What went wrong, and a colon follows. Not that "the job" stopped: whoever opened an archive
/// started no job that they know of.
fn what_failed(call: JobSyscall) -> &'static str {
    match call {
        JobSyscall::Open => "A file could not be opened",
        JobSyscall::Read => "Reading failed",
        JobSyscall::Write => "Writing failed",
        JobSyscall::Close => "A file could not be finished",
        JobSyscall::Sync => "The data could not be brought to the disk",
        JobSyscall::Rename => "A file could not be renamed",
        JobSyscall::Remove => "A file could not be removed",
        JobSyscall::CreateDirectory => "A folder could not be created",
        JobSyscall::ReadMetadata => "A file could not be looked at",
    }
}

/// A clause that follows a candidate's name and a colon.
fn refusal_in_words(refusal: &BackendRefusal) -> String {
    match refusal {
        BackendRefusal::Absent { looked_for, error } => format!("{looked_for} was not found ({error})"),
        BackendRefusal::NotInThisBuild { because } => format!("not in this build of the app ({because})"),
        BackendRefusal::NotOffered { verb, .. } => format!("cannot {} this format", verb_in_words(*verb)),
        BackendRefusal::NotThisFormat => "says it is not a format it reads".to_owned(),
        BackendRefusal::Malformed { what, at: Some(at) } => format!("says it is damaged at byte {at} ({what})"),
        BackendRefusal::Malformed { what, at: None } => format!("says it is damaged ({what})"),
        BackendRefusal::Unsupported(feature) => format!("does not support {}", feature_in_words(feature)),
        BackendRefusal::Failed { what } => format!("failed for a reason of its own ({what})"),
        BackendRefusal::SelfTestFailed { failure, .. } => format!("failed its self-test for this format ({failure})"),
        BackendRefusal::Quarantined(_) => "not used, because it crashed before on this archive or others like it".to_owned(),
        BackendRefusal::Excluded(exclusion) => format!("not allowed here ({})", exclusion.because),
        BackendRefusal::NeedsWorkerIsolation => "only runs in a separate process, and this job did not have one".to_owned(),
        BackendRefusal::NeedsLocalPath => "only reads files on this computer".to_owned(),
        BackendRefusal::TermsUnacceptable { why, .. } => format!("not suitable for this job ({why})"),
    }
}

fn verb_in_words(verb: ArchiveVerb) -> &'static str {
    match verb {
        ArchiveVerb::List => "list",
        ArchiveVerb::ReadEntries => "read single entries of",
        ArchiveVerb::ExtractAll => "extract",
        ArchiveVerb::Create => "create",
        ArchiveVerb::Rewrite => "change",
        ArchiveVerb::Test => "test",
    }
}

/// By the name it goes by where it is chosen or written about.
fn encryption_in_words(scheme: &ArchiveEncryptionScheme) -> String {
    match scheme {
        ArchiveEncryptionScheme::ZipCrypto => "ZipCrypto".to_owned(),
        ArchiveEncryptionScheme::WinZipAes => "WinZip’s AES".to_owned(),
        ArchiveEncryptionScheme::SevenZAes => "7-Zip’s AES".to_owned(),
        ArchiveEncryptionScheme::Rar5Aes => "RAR 5’s AES".to_owned(),
        ArchiveEncryptionScheme::EncryptedHeaders => "encrypted names".to_owned(),
        ArchiveEncryptionScheme::Other(name) => format!("“{name}”"),
    }
}

fn feature_in_words(feature: &ArchiveFeature) -> String {
    match feature {
        ArchiveFeature::Method(EntryCompressionMethod::Other(name)) => format!("the compression method “{name}”"),
        ArchiveFeature::Method(method) => format!("the compression method {method:?}"),
        ArchiveFeature::Encryption(scheme) => format!("encryption with {}", encryption_in_words(scheme)),
        ArchiveFeature::MultiVolume => "archives in several parts".to_owned(),
        ArchiveFeature::Other(name) => name.clone(),
    }
}
