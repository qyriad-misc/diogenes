//! What an icon is meant to convey.

/// What an icon should make a user think of, not which picture it is.
///
/// Each platform's table maps every member to an icon of its own set (an SF
/// Symbol, a Segoe Fluent glyph, a freedesktop icon name), so an app never
/// ships a picture of its own for something the platform already draws
/// (0002 D9).
///
/// 0002 D9 rules that this is "a closed enum of icon intents" and does not
/// list them: **no ruling fixes these members.** They are the fewest that the
/// places taking an icon need (a named action, a placeholder, a settings
/// page). A command with a [`StandardActionRole`](crate::StandardActionRole)
/// has its icon from the role, so "open", "delete" or "find" is not here. A
/// new member is a compile error in four icon tables until each has an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticIcon {
    /// A document of the app's.
    Document,
    /// A thing whose purpose is to hold other things: an archive, a package.
    Container,
    /// A place among files.
    Folder,
    /// Taking things out of a container.
    Extract,
    /// Putting things into a container.
    Insert,
    /// Looking at something without changing it.
    Preview,
    /// Checking that something is sound.
    Verify,
    /// How the app behaves.
    Settings,
}
