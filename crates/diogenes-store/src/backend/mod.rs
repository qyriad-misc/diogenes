//! Archive backends, as far as the store is concerned. What it *does* with
//! their health is roadmap package M6.C.

use diogenes_archive_model::BackendRulePlatform;
use diogenes_ui_model::Platform;

/// The platform a backend rule is written for, given the platform a plan is
/// resolved for.
///
/// The one conversion between the two enums (0014 item 6). They are two because
/// the archive data crate must not depend on the interface vocabulary; the
/// exhaustive match is what keeps them from drifting apart.
pub fn backend_rule_platform(platform: Platform) -> BackendRulePlatform {
    match platform {
        Platform::Macos => BackendRulePlatform::Macos,
        Platform::Windows => BackendRulePlatform::Windows,
        Platform::Kde => BackendRulePlatform::Kde,
        Platform::Gnome => BackendRulePlatform::Gnome,
    }
}
