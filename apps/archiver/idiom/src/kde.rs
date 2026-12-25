//! Where the archiver knows better than KDE's rules.

use diogenes_idiom_kde::KdeOverride;

/// None. An override here names the rule it supersedes, says why that rule is
/// wrong for this app and cites what shows it (0001 D5.2).
pub const KDE_OVERRIDES: &[KdeOverride] = &[];
