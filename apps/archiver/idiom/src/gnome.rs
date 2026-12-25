//! Where the archiver knows better than GNOME's rules.

use diogenes_idiom_gnome::GnomeOverride;

/// None. An override here names the rule it supersedes, says why that rule is
/// wrong for this app and cites what shows it (0001 D5.2).
pub const GNOME_OVERRIDES: &[GnomeOverride] = &[];
