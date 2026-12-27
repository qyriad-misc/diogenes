//! Hints about what a person can set.

/// A setting that people know from the apps of their platform, so that the platform has a habit for it
/// (0048 section 1).
///
/// What it is until somebody sets it is then each platform's to say, with a reason, and no longer the
/// definition's. Most settings have none: their default is this app's own opinion, and is one for all.
///
/// Closed: a new member does not compile until each of the four idiom crates answers it. One that three of
/// four would have to answer with "nothing is usual here" is no habit of any platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardSettingRole {
    /// Folders stand before files in every list.
    FoldersBeforeFiles,
}
