//! Where the archiver knows better than Windows's rules.

use diogenes_idiom_windows::WindowsOverride;

/// None. An override here names the rule it supersedes, says why that rule is
/// wrong for this app and cites what shows it (0001 D5.2).
pub const WINDOWS_OVERRIDES: &[WindowsOverride] = &[];
