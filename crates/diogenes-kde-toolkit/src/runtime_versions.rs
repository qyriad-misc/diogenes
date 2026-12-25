//! The Qt and KDE Frameworks this binary was built against, and the ones it
//! is running on.
//!
//! C++ that uses Qt records the oldest Qt it may run on by referring to
//! `qt_version_tag`, whose version symbol the loader then demands. A binary
//! linked by rustc loses that reference to section garbage collection, so
//! that it would start on an older Qt and fail later, somewhere else (0009
//! "What was checked"). `demand_the_qt_we_were_built_against` puts it back.
//! The Frameworks have no such tag, and a mismatch within what the loader
//! accepts is still worth a sentence; that is the comparison below.

use std::ffi::CStr;
use std::fmt;

use diogenes_kde_qt6c_sys as sys;

use crate::string::KdeReturnedString;

/// Refers to `qt_version_tag` in a way the linker keeps.
pub(crate) fn demand_the_qt_we_were_built_against() {
    std::hint::black_box(&raw const sys::qt_version_tag);
}

/// Built against, and running on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeRuntimeVersions {
    pub qt_built: String,
    pub qt_running: String,
    pub frameworks_built: String,
    pub frameworks_running: String,
}

impl KdeRuntimeVersions {
    /// Needs no application object: neither function touches any other part of Qt.
    pub fn read() -> Self {
        // SAFETY: `qVersion` returns a string literal of QtCore.
        let qt_running = unsafe { CStr::from_ptr(sys::qVersion()) };
        // SAFETY: returns a string for us to free.
        let frameworks_running = unsafe { KdeReturnedString::from_raw(sys::KCoreAddons_VersionString()) };
        let built = |version: Option<&str>| version.unwrap_or("unknown").to_owned();
        KdeRuntimeVersions {
            qt_built: built(sys::BUILT_AGAINST_QT),
            qt_running: qt_running.to_string_lossy().into_owned(),
            frameworks_built: built(sys::BUILT_AGAINST_KF),
            frameworks_running: frameworks_running.as_str().into_owned(),
        }
    }

    /// Whether what is running is older than what the binary was built
    /// against. Newer is the ordinary case of an updated system: both
    /// projects keep their ABI.
    pub fn mismatch(&self) -> Option<KdeVersionMismatch> {
        let older = |running: &str, built: &str| match (parts(running), parts(built)) {
            (Some(running), Some(built)) => running < built,
            _ => running != built,
        };
        (older(&self.qt_running, &self.qt_built) || older(&self.frameworks_running, &self.frameworks_built))
            .then(|| KdeVersionMismatch(self.clone()))
    }
}

fn parts(version: &str) -> Option<Vec<u32>> {
    version.split('.').map(|part| part.parse().ok()).collect()
}

/// This binary was built against a newer Qt or KDE Frameworks than it runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeVersionMismatch(pub KdeRuntimeVersions);

impl fmt::Display for KdeVersionMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let KdeRuntimeVersions { qt_built, qt_running, frameworks_built, frameworks_running } = &self.0;
        write!(
            f,
            "this program was built against Qt {qt_built} and KDE Frameworks {frameworks_built}, and is running on Qt \
             {qt_running} and KDE Frameworks {frameworks_running}. Something it needs may be missing. Update Qt and KDE \
             Frameworks, or install a build of this program made for this system"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn versions(qt_running: &str, frameworks_running: &str) -> KdeRuntimeVersions {
        KdeRuntimeVersions {
            qt_built: "6.9.2".to_owned(),
            qt_running: qt_running.to_owned(),
            frameworks_built: "6.33.0".to_owned(),
            frameworks_running: frameworks_running.to_owned(),
        }
    }

    #[test]
    fn versions_compare_as_numbers_and_only_older_is_a_mismatch() {
        assert_eq!(versions("6.10.0", "6.33.0").mismatch(), None);
        assert_eq!(versions("6.9.2", "6.34.0").mismatch(), None);
        assert!(versions("6.9.1", "6.33.0").mismatch().is_some());

        let said = versions("6.9.2", "6.9.0").mismatch().expect("6.9 is older than 6.33").to_string();
        assert!(said.contains("running on Qt 6.9.2 and KDE Frameworks 6.9.0"), "{said}");
    }
}
