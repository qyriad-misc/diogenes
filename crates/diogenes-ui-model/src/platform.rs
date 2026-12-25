//! The four platforms, as values.

use std::fmt;

/// One of the four platforms an application is adapted to.
///
/// Platform is a value and never a `cfg`, so that any host can resolve and
/// review what any platform will show (0001 D1.3). KDE and GNOME are two
/// platforms, not one called Linux (`VISION.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Platform {
    /// macOS, through AppKit.
    Macos,
    /// Windows 11.
    Windows,
    /// KDE Plasma, through KDE Frameworks.
    Kde,
    /// GNOME, through libadwaita.
    Gnome,
}

impl Platform {
    /// Every platform, in declaration order.
    pub const ALL: &'static [Self] = &[Self::Macos, Self::Windows, Self::Kde, Self::Gnome];
}

/// Which platforms a declared thing exists on: the `offered_on` every
/// declaration carries.
///
/// This is the only place where a definition names a platform (0001 D1.3).
/// A thing not offered on a platform *does not exist* there: no placement, no
/// verb, no artifact entry. It is therefore not the way to hide something, to
/// move it, or to say that a platform would present it differently; those are
/// the platform's rules, or an override (0001 D5).
///
/// It follows for what refers to such a thing (0015 D5):
///
/// - something declared *inside* another exists at most where that does, so a
///   parameter need not repeat its operation's `offered_on`;
/// - an entry in a **list** of references (an [`ActionRelevance`], a binding,
///   an automation class's elements) lapses where its thing does not exist;
/// - a reference in a **field** (an action's operation, a placeholder's way
///   out) does not lapse, because what names it would be left without a part
///   it says it has. The thing must exist wherever the field does, or the
///   definition is ill-formed.
///
/// [`ActionRelevance`]: crate::ActionRelevance
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlatformSet {
    // One bit per platform. Private: the bits are nobody's business, and no
    // ruling fixes this type's spelling, only that it exists and has `ALL`.
    members: u8,
}

impl PlatformSet {
    /// Offered everywhere: the default of every declaration (0001 D1.3).
    pub const ALL: Self = Self::of(Platform::ALL);

    /// Offered on these platforms and nowhere else.
    pub const fn of(platforms: &[Platform]) -> Self {
        let mut members = 0;
        let mut index = 0;
        while index < platforms.len() {
            members |= Self::bit(platforms[index]);
            index += 1;
        }
        Self { members }
    }

    /// Offered on every platform in this set except `platform`.
    pub const fn without(self, platform: Platform) -> Self {
        Self { members: self.members & !Self::bit(platform) }
    }

    /// Offered wherever both are: how something exists that is declared inside
    /// something else.
    pub const fn intersection(self, other: Self) -> Self {
        Self { members: self.members & other.members }
    }

    /// Offered on every platform in this set that is not in `other`.
    pub const fn difference(self, other: Self) -> Self {
        Self { members: self.members & !other.members }
    }

    /// Is the thing offered nowhere?
    pub const fn is_empty(self) -> bool {
        self.members == 0
    }

    /// Is the thing offered on `platform`?
    pub const fn contains(self, platform: Platform) -> bool {
        self.members & Self::bit(platform) != 0
    }

    /// The platforms in this set, in the order of [`Platform::ALL`].
    pub fn iter(self) -> impl Iterator<Item = Platform> {
        Platform::ALL.iter().copied().filter(move |platform| self.contains(*platform))
    }

    const fn bit(platform: Platform) -> u8 {
        1 << platform as u8
    }
}

/// Shows the platforms by name (`{Kde, Gnome}`), which is what a reader of a
/// definition dump wants to know, and not the bits.
impl fmt::Debug for PlatformSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}
