//! What the sweep at an app's start says of jobs that nobody was there to clean up after
//! (0008 §5 G2; 0033 section 6).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{JobId, JobWirePath};

/// What the sweep found out about one job of an earlier run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobSweepFinding {
    /// It had left these, and they are gone now. Empty if whoever died last had cleaned
    /// up.
    Cleaned { job: JobId, removed: Vec<JobWirePath> },
    /// Somebody alive owns it: another instance of the app, or a worker that is still
    /// cleaning up after one. Nothing was touched.
    InUse { job: JobId },
    /// These may still be there. The journal stays, for the next launch.
    CouldNotRemove { job: JobId, left: Vec<JobLeftPlace> },
    /// It names folders that have not been there for two months. The journal is gone, and
    /// if they come back, what is in them has to be removed by hand.
    GivenUp { job: JobId, places: Vec<JobWirePath> },
    /// Nothing can be said about this journal, or about any if it is the folder. It
    /// stays, and nothing was touched.
    NotUnderstood { journal: JobWirePath, error: String },
}

/// A place that a job of an earlier run used, and in which something of it may be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobLeftPlace {
    pub place: JobWirePath,
    pub because: JobLeftBecause,
}

/// Why nobody can say that nothing is left there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobLeftBecause {
    /// The folder around the place was not there: its disk is not connected, or somebody has removed
    /// it. Nothing can be shown to a person either.
    FolderNotThere,
    /// It is there and could not be removed. The system's own words, for the log.
    NotRemoved(String),
}

impl fmt::Display for JobLeftBecause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FolderNotThere => f.write_str("the folder it is in is not there; is its disk connected?"),
            Self::NotRemoved(error) => f.write_str(error),
        }
    }
}

impl fmt::Display for JobSweepFinding {
    /// For the log: what happened, to what, and what can be done.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |places: Vec<String>| places.join(", ");
        let named = |place: &JobWirePath| format!("“{}”", place.os.to_string_lossy());
        match self {
            Self::Cleaned { job, removed } if removed.is_empty() => write!(f, "The unfinished job {:x} had left nothing behind.", job.0),
            Self::Cleaned { job, removed } => write!(f, "Removed the unfinished files of the job {:x}: {}.", job.0, list(removed.iter().map(named).collect())),
            Self::InUse { job } => write!(f, "The job {:x} belongs to another running instance of the app.", job.0),
            Self::CouldNotRemove { job, left } => {
                let left = left.iter().map(|JobLeftPlace { place, because }| format!("{} ({because})", named(place))).collect();
                write!(f, "Unfinished files of the job {:x} could not be removed: {}. The app will try again when it next starts.", job.0, list(left))
            }
            Self::GivenUp { job, places } => write!(
                f,
                "The folders in which the job {:x} may have left unfinished files have been missing for a long time: {}. If they come back, remove those files yourself.",
                job.0,
                list(places.iter().map(named).collect())
            ),
            Self::NotUnderstood { journal, error } => {
                write!(f, "“{}” cannot be used to clean up after an unfinished job: {error}. If no job is running, it can be deleted.", journal.os.to_string_lossy())
            }
        }
    }
}
