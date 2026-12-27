//! The archiver, put together: what each platform's program starts from.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher as _, Hasher as _};
use std::sync::Arc;

use archiver_definition::ARCHIVER;
use archiver_definition::ids::{
    CHOICE_EXTRACT_HERE, CHOICE_SHOW, COLUMN_COMMENT, COLUMN_CREATED, COLUMN_ENCRYPTED, COLUMN_KIND, COLUMN_MODIFIED, COLUMN_NAME, COLUMN_PACKED_SIZE, COLUMN_RATIO, COLUMN_SIZE,
    WHEN_A_FILE_MANAGER_OPENS,
};
use diogenes_job_host::JobHost;
use diogenes_store::{
    AppState, DerivationWorkers, EntryArrangement, EntryFact, EntryPresentation, OpenDisposition, OpenDispositionPolicy, OpenDispositionSetting, SettingDefaults, SettingStorage, Store, StoreHandle, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning,
    UiThreadWaker,
};
use diogenes_ui_model::Platform;

use crate::{ArchiverApplication, ArchiverBackendRules, ArchiverEffectExecutor, ArchiverFactSource, LocalWallClock};

/// Everything the running archiver is made of that a platform's program supplies or
/// may want otherwise. It names no toolkit: what a platform has to give is a
/// [`UiThreadWaker`] and a [`SettingStorage`] here, and a
/// [`ChangeSink`](diogenes_store::ChangeSink) later.
///
/// ```
/// use std::sync::Arc;
///
/// use archiver_core::ArchiverComposition;
/// use archiver_definition::ARCHIVER;
/// use diogenes_job_host::InProcessJobHost;
/// use diogenes_store::{NoSettingStorage, SettingDefaults};
/// use diogenes_store::testing::{CountingWaker, RecordingSink};
/// use diogenes_ui_model::Platform;
///
/// // The platform's own three: how to have its loop call us, where settings are remembered, and what
/// // shows a turn.
/// let waker = Arc::new(CountingWaker::default());
/// let settings = NoSettingStorage::new("this is an example");
/// let mut sink = RecordingSink::default();
///
/// // What each setting is until somebody sets it. A platform's program takes this from its plan.
/// let defaults = SettingDefaults::as_declared(&ARCHIVER, Platform::Gnome);
///
/// // On the UI thread.
/// let store = ArchiverComposition::new(Platform::Gnome, defaults, waker, Arc::new(InProcessJobHost::new()), Box::new(settings)).start();
///
/// // Whenever the loop calls, because the waker was told to have it call:
/// store.run_turn(&mut sink);
/// ```
///
/// **The sink is not a part of it**, because a realiser makes its sink out of the
/// [`StoreHandle`] that comes back. [`start`](Self::start) wakes the loop once, before
/// it returns; as a waker may only *schedule* the call (0003 D4), the first turn finds
/// a sink that was made after it.
///
/// To open the file a program was started with, dispatch `Intent::OpenRequested` with
/// an absolute path (`std::path::absolute`): the store compares paths and asks the disk
/// nothing, so two ways to write one path would be two documents.
#[derive(Debug)]
pub struct ArchiverComposition {
    /// The one this program is built for. No `cfg` can tell KDE from GNOME.
    pub platform: Platform,
    /// What each setting is there until the person sets it (0048). For the same platform as `platform`.
    pub defaults: SettingDefaults,
    /// Has the platform's loop call `StoreHandle::run_turn`.
    pub waker: Arc<dyn UiThreadWaker>,
    /// Where jobs run: in a process of their own, with `WorkerProcessJobHost`, unless a
    /// platform forbids it or this is a test.
    pub jobs: Arc<dyn JobHost>,
    /// Where settings are remembered: the platform's own storage. If it has none, a
    /// [`NoSettingStorage`](diogenes_store::NoSettingStorage), which says so.
    pub settings: Box<dyn SettingStorage>,
    /// Which backend opens which archive.
    pub backends: ArchiverBackendRules,
    /// What "open this" means when a file manager says it and does not say more: to show it, or to
    /// extract it. `None`: as the person has set it. Whoever puts a policy here knows better.
    pub open_policy: Option<OpenDispositionPolicy>,
    /// How entries become rows. A platform with an order of names of its own replaces
    /// `collations`: both of the pair, or neither.
    pub presentation: EntryPresentation,
    /// The store's patience and pace.
    pub tuning: StoreTuning,
    /// What tells this process's jobs from another's. Random, except in a test.
    pub instance: StoreInstanceNonce,
}

impl ArchiverComposition {
    /// With the archiver's own choice for everything a platform need not say. Every
    /// field may be set afterwards.
    ///
    /// `defaults` is asked for, so that no program forgets that its plan has them and runs on what the definition
    /// declares.
    pub fn new(platform: Platform, defaults: SettingDefaults, waker: Arc<dyn UiThreadWaker>, jobs: Arc<dyn JobHost>, settings: Box<dyn SettingStorage>) -> Self {
        Self {
            platform,
            defaults,
            waker,
            jobs,
            settings,
            backends: ArchiverBackendRules::default(),
            open_policy: None,
            presentation: EntryPresentation { arrangement: arrangement_on(platform), ..archiver_presentation() },
            tuning: StoreTuning::default(),
            // `RandomState` is seeded from the system's randomness, and is the only
            // way to that in `std`.
            instance: StoreInstanceNonce(RandomState::new().build_hasher().finish()),
        }
    }

    /// Starts the store on this thread, which is from now on the UI thread.
    pub fn start(self) -> StoreHandle {
        let Self { platform, defaults, waker, jobs, settings, backends, open_policy, presentation, tuning, instance } = self;
        let inbox = StoreInbox::new(waker);
        let derivations = DerivationWorkers::new(&ARCHIVER, presentation, Arc::new(ArchiverFactSource::default()), inbox.clone(), &tuning);
        let executor = ArchiverEffectExecutor::new(jobs, derivations, inbox.clone(), backends);
        let state = match open_policy {
            Some(policy) => StoreState::new(&ARCHIVER, platform, instance).with_open_disposition_policy(policy),
            None => archiver_state(platform, instance),
        };
        let state = AppState { store: state.with_setting_defaults(defaults), application: ArchiverApplication::default() };
        StoreHandle::new(Store::new(state, Box::new(executor), settings, inbox, tuning))
    }
}

/// The store's half of a running archiver, with nothing open: how a file manager's open is taken is the
/// person's to set.
pub fn archiver_state(platform: Platform, instance: StoreInstanceNonce) -> StoreState {
    let as_set = OpenDispositionSetting {
        from_file_manager: WHEN_A_FILE_MANAGER_OPENS,
        means: &[(CHOICE_SHOW, OpenDisposition::Browse), (CHOICE_EXTRACT_HERE, OpenDisposition::ExtractBeside)],
    };
    StoreState::new(&ARCHIVER, platform, instance).with_open_disposition_setting(as_set)
}

/// Entries are in folders, as they are declared, but on GNOME. There a window shows one folder at a time,
/// and until roadmap package M3.G writes the bar that says which and leads out of it, whoever went into
/// one could not come back. So there every entry is in one list, under its whole path. That
/// package takes this function away.
fn arrangement_on(platform: Platform) -> EntryArrangement {
    match platform {
        Platform::Gnome => EntryArrangement::SideBySide,
        Platform::Kde | Platform::Macos | Platform::Windows => EntryArrangement::AsDeclared,
    }
}

/// What each of the archiver's columns shows of an entry, with zone-less times read in
/// this machine's zone. The definition names the columns and cannot say this.
pub fn archiver_presentation() -> EntryPresentation {
    let facts = [
        (COLUMN_NAME, EntryFact::Name),
        (COLUMN_SIZE, EntryFact::Size),
        (COLUMN_MODIFIED, EntryFact::Modified),
        (COLUMN_KIND, EntryFact::Kind),
        (COLUMN_PACKED_SIZE, EntryFact::PackedSize),
        (COLUMN_RATIO, EntryFact::PackedRatio),
        (COLUMN_CREATED, EntryFact::Created),
        (COLUMN_ENCRYPTED, EntryFact::Encrypted),
        (COLUMN_COMMENT, EntryFact::Comment),
    ];
    EntryPresentation { wall_clock: Arc::new(LocalWallClock::new()), ..EntryPresentation::new(facts) }
}
