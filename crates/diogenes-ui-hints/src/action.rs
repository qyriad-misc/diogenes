//! Hints about actions: which well-known command one is, what it is about,
//! and how much it matters where it is relevant.

/// "This is the command every user of the platform already knows as …"
///
/// An action with a standard role is named by the platform and not by the
/// app: label, icon, shortcut, access key and default position come from that
/// platform's own catalogue, or its plan says that the role is not an idiom
/// there, and why (0002 D3). Each idiom crate's role table maps every member to
/// one of those two answers.
///
/// The list is v1's (0002 D3.5). What a role *does* is still the action's
/// effect, except for the roles whose effect is fixed: [`Close`], [`Quit`],
/// [`OpenRecent`], [`SelectAll`], [`Find`] and [`Help`].
///
/// [`Close`]: Self::Close
/// [`Quit`]: Self::Quit
/// [`OpenRecent`]: Self::OpenRecent
/// [`SelectAll`]: Self::SelectAll
/// [`Find`]: Self::Find
/// [`Help`]: Self::Help
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardActionRole {
    /// Bring a new document into being.
    New,
    /// Bring an existing document into view.
    Open,
    /// Offer the documents opened lately. The effect is fixed: the platform
    /// keeps the list and opens what is picked.
    OpenRecent,
    /// Let go of what is in front. The effect is fixed.
    Close,
    /// End the application. The effect is fixed.
    Quit,
    /// Show the settings.
    Preferences,
    /// Show who made this and which version it is.
    About,
    /// Show the application's help. The effect is fixed.
    Help,
    /// Take the selection away, to be put somewhere else.
    Cut,
    /// Take a copy of the selection, to be put somewhere else.
    Copy,
    /// Put here what was cut or copied.
    Paste,
    /// Select everything there is to select. The effect is fixed.
    SelectAll,
    /// Look for something by typing. The effect is fixed: reveal and focus the
    /// front scene's filter part.
    Find,
    /// Remove the selected items.
    Delete,
    /// Give the *selected item* another name. Not the document's file: where a
    /// platform offers that, it is the platform's own and in its plan only
    /// (0002 D3.4–D3.5).
    Rename,
    /// Show the facts about the thing in question.
    Properties,
}

/// What the actions of a group are *about*. Never which menu they go in.
///
/// A platform's table turns this into a place on its complete surfaces (menu
/// bar, primary menu, command palette) for every action whose role has no
/// place of its own there (0002 D4.4). Three consumers need it: macOS must
/// list every command in its menu bar, the Windows classic chrome reuses that
/// menu bar, and KXMLGUI places actions by named group (0002 "Why").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionGroupAbout {
    /// The app itself, whatever is open: settings, about, quit.
    Application,
    /// Bringing a document into being or into view, and letting it go: new,
    /// open, close.
    DocumentLifecycle,
    /// The document as a whole and what it holds: extract all, add, test,
    /// properties.
    DocumentContent,
    /// The items currently selected in a collection.
    Selection,
    /// How things are shown, changing nothing in the document.
    Presentation,
    /// Where in the document the view is.
    Navigation,
    /// Finding out how the app works.
    Help,
}

/// How much an action matters *in one context*.
///
/// Stated where the action is relevant and never on the action, because one
/// value per action is contradicted by real applications: in Ark, Extract is
/// first in the toolbar and sixth in the context menu, Add second in one and
/// last in the other (0002 D4.1, "Why"). Within one list order says the rest:
/// earlier is more important (0002 D4.2).
///
/// It feeds the surfaces that rank by prominence (toolbar, header bar, command
/// bar, context menu), not the complete ones (0002 D4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionProminence {
    /// A user would be surprised to have to open anything to find it.
    InView,
    /// Used often, but the window makes sense without it on show.
    InViewIfRoom,
    /// Must be reachable; need not be visible.
    Reachable,
}
