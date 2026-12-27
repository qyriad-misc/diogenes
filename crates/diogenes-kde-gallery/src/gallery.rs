//! The gallery, put together.

use std::process::ExitCode;
use std::sync::Arc;

use diogenes_realise_kde::{KdeRealisedApp, KdeStartedApplication, realise_kde};
use diogenes_store::{AppState, SettingDefaults, SettingStorage, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning};
use diogenes_ui_model::Platform;

use crate::application::GalleryApplication;
use crate::cabinet::{GalleryExecutor, GalleryJobs, JobPace};
use crate::definition::GALLERY;
use crate::played_job::HowJobsGo;

/// What `build.rs` made of the definition.
#[allow(clippy::all, reason = "`databake` writes it, for nobody to read")]
pub mod planned {
    extern crate alloc;
    include!(concat!(env!("OUT_DIR"), "/plan.rs"));
}

/// Where its `kxmlgui5/` is.
pub const DATA_DIRECTORY: &str = concat!(env!("OUT_DIR"), "/share");

/// The running gallery, and the end of the wire where a job host would be.
#[derive(Debug)]
pub struct Gallery {
    pub app: KdeRealisedApp,
    #[allow(dead_code, reason = "only a test plays by hand, and only it asks the store")]
    pub store: StoreHandle,
    #[allow(dead_code, reason = "as the store")]
    pub jobs: GalleryJobs,
}

impl Gallery {
    pub fn new(application: KdeStartedApplication, settings: Box<dyn SettingStorage>, pace: JobPace) -> Self {
        let planned = planned::GALLERY_PLAN.setting_defaults.iter().map(|default| (default.setting, default.value));
        let defaults = SettingDefaults::new(&GALLERY, Platform::Kde, planned).expect("`build.rs` made the plan of this definition");
        let (inbox, tuning, goes, jobs) = (StoreInbox::new(Arc::new(application.waker())), StoreTuning::default(), HowJobsGo::default(), GalleryJobs::default());
        let executor = GalleryExecutor::new(inbox.clone(), &tuning, goes.clone(), pace, jobs.clone());
        // One process has one store, and no job of it can meet another's.
        let state = AppState {
            store: StoreState::new(&GALLERY, Platform::Kde, StoreInstanceNonce(0)).with_setting_defaults(defaults),
            application: GalleryApplication::new(inbox.clone(), goes),
        };
        let store = StoreHandle::new(Store::new(state, Box::new(executor), settings, inbox, tuning));
        let app = realise_kde(&planned::GALLERY_PLAN, &GALLERY, store.clone(), application, &planned::GALLERY_RC_DIGEST);
        Self { app, store, jobs }
    }

    pub fn run(self) -> ExitCode {
        self.app.run()
    }
}
