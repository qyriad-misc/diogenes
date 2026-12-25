//! Keyboard shortcuts, as intended rather than as pressed.

/// The keyboard shortcut an author has in mind for an action the platform does
/// not already name.
///
/// An intent and not a key chord: a plan states the chord each platform ends
/// up with, and may give another or none where this one is taken (0002 D9,
/// D3). A standard role brings its own shortcut and needs none of this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutIntent {
    /// With the platform's main command modifier: Command on macOS, Control
    /// elsewhere.
    pub primary: bool,
    /// With Shift: by convention the variation on what the key does without it.
    pub shift: bool,
    /// With the platform's secondary modifier: Option on macOS, Alt elsewhere.
    pub alternate: bool,
    /// The key itself.
    pub key: ShortcutKey,
}

/// The key of a [`ShortcutIntent`].
///
/// **No ruling fixes this shape** (0002 "Amendments", G3): 0002 D9 only names the type.
/// It holds the keys a command shortcut plausibly uses; Escape and Tab are
/// absent because dismissing and moving focus belong to the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKey {
    /// The key that types this character without modifiers, in lower case:
    /// `Character('e')`. By what it types and not by where it is, so it follows
    /// the user's keyboard layout.
    Character(char),
    /// A function key: `Function(5)` is F5.
    Function(u8),
    /// Return, or Enter.
    Return,
    /// The space bar.
    Space,
    /// The key that deletes: Delete on a PC keyboard, ⌫ on a Mac's.
    Delete,
    /// The up arrow.
    ArrowUp,
    /// The down arrow.
    ArrowDown,
    /// The left arrow.
    ArrowLeft,
    /// The right arrow.
    ArrowRight,
}
