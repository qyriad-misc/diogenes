//! Where the archiver knows better than macOS's rules.

use diogenes_idiom_macos::MacosOverride;

/// None. An override here names the rule it supersedes, says why that rule is
/// wrong for this app and cites what shows it (0001 D5.2).
pub const MACOS_OVERRIDES: &[MacosOverride] = &[];
