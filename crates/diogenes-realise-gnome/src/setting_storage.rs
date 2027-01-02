//! Where settings are remembered on GNOME: `GSettings` (0010 D6), on a thread of its own (0045 sections 3 and 4).
//!
//! What GLib makes hard, and what is done about it (`docs/research/gnome.md` §15):
//!
//! - It ends the process for a schema that is not installed, and for a key that a schema lacks. So the schema is looked up first, and
//!   is used only if it is the one that this program was built with.
//! - Whether a value was written is known to be so only after `g_settings_sync`, which waits. Hence the thread.
//! - `g_settings_reset` does not say that it could not write.
//! - What could not be written may stay in GLib's memory, where a later reading finds it.
//! - Where values are in a file, as inside a Flatpak, GLib has one object for the process that reads and writes it, and no lock in it. GTK and we
//!   read the desktop's settings on the UI thread. So the thread here has an object of its own for the same file.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diogenes_plan::{KeptColumn, KeptColumns, PlanArgument, PlanDigest, PlannedColumnMemory};
use diogenes_plan::gnome::{GnomeNoStorageWords, GnomePartRealisation, GnomePlan};
use diogenes_store::{
    Message, NoSettingStorage, ObservedSetting, RawSetting, SettingChange, SettingChangeable, SettingNotKept, SettingNotSaved, SettingStorage, SettingTarget, SettingValue, SettingsWrite,
    SettingsWriteNumber, StoreInbox, StoredSetting, judge_stored_setting, legible_text,
};
use diogenes_ui_model::{AppDefinition, Platform, SettingDeclaration, SettingId};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::collection::GnomeListColumns;
use crate::wording::{GnomeWording, fill};

/// How long somebody who has quit waits for a setting (0045 section 1).
const PATIENCE_AT_THE_END: Duration = Duration::from_secs(10);

/// The settings of a person as the desktop keeps them: in dconf, or inside a Flatpak in a file.
///
/// Without the schema that was built with the program, or with that of another version, it remembers nothing and says so: every setting is
/// what the plan says until then, and nobody can change one.
#[derive(Debug)]
pub struct GnomeSettingStorage {
    place: GnomeSettingsPlace,
    /// Of the schema that belongs to this program.
    schema: PlanDigest,
    plan: &'static GnomePlan,
    /// `None` until it is started, and for as long as there is nothing to store in.
    thread: Option<GnomeStorageThread>,
    memory: GnomeWindowMemory,
}

/// What a window remembers of itself for the next one: whether its side pane is there (0025 item 4.4), and which columns its list has, in what order (0056
/// section 4). It is no setting, and the store does not know of it. It is stored in the same place, and written by the same thread. Clones share it.
///
/// Where nothing can be stored it lasts as long as the process.
#[derive(Debug, Clone, Default)]
pub struct GnomeWindowMemory(Rc<RefCell<GnomeRemembered>>);

#[derive(Debug, Default)]
struct GnomeRemembered {
    pane_is_shown: Option<bool>,
    /// By the key they are kept under, as `KeptColumns` writes them. A key that is not here has none: the columns are as planned.
    columns: BTreeMap<&'static str, Vec<String>>,
    /// The keys whose columns are to be written once nothing has changed for a while.
    unwritten_columns: BTreeSet<&'static str>,
    writes_columns_at: Option<glib::SourceId>,
    pane_key: Option<&'static str>,
    /// Who writes it.
    stored_by: Option<(Sender<GnomeStorageTask>, glib::MainContext)>,
}

impl GnomeRemembered {
    fn has_written(&self, task: GnomeStorageTask) {
        if let Some((tasks, context)) = &self.stored_by
            && tasks.send(task).is_ok()
        {
            context.wakeup();
        }
    }
}

/// How long nothing has to change before columns are written. A drag, or somebody going through the dialog, changes them several times.
const COLUMNS_ARE_LEFT_ALONE_FOR: Duration = Duration::from_millis(500);

impl GnomeWindowMemory {
    /// `None`: nobody has ever said.
    pub(crate) fn pane_is_shown(&self) -> Option<bool> {
        self.0.borrow().pane_is_shown
    }

    pub(crate) fn remember_pane(&self, is_shown: bool) {
        let mut remembered = self.0.borrow_mut();
        if remembered.pane_is_shown.replace(is_shown) == Some(is_shown) {
            return;
        }
        if let Some(key) = remembered.pane_key {
            remembered.has_written(GnomeStorageTask::RememberPane { key, is_shown });
        }
    }

    /// Has a list that begins have the columns that were chosen last, and remembers what somebody does to them from then on.
    pub fn begin_columns(&self, columns: &GnomeListColumns, kept: &'static PlannedColumnMemory) {
        let key = &*kept.remembered_as;
        columns.begin_with(&self.columns(key), key);
        let memory = self.clone();
        columns.follow(move |there| memory.remember_columns(key, KeptColumns { columns: there.iter().copied().map(KeptColumn::from).collect() }.written()));
    }

    /// Puts them back as planned, in this list and in what is kept.
    pub fn reset_columns(&self, columns: &GnomeListColumns, kept: &'static PlannedColumnMemory) {
        columns.as_planned();
        // After what the list has said of its change.
        self.remember_columns(&kept.remembered_as, Vec::new());
    }

    /// What `KeptColumns` wrote under this key, or will once the columns are left alone. Nothing: as planned.
    pub fn columns(&self, key: &str) -> Vec<String> {
        self.0.borrow().columns.get(key).cloned().unwrap_or_default()
    }

    /// A window that is made from now on begins with these. Nothing, and it begins as planned: then nothing is kept, so that what a later version
    /// has at first reaches whoever never chose.
    fn remember_columns(&self, key: &'static str, columns: Vec<String>) {
        let mut remembered = self.0.borrow_mut();
        let before = if columns.is_empty() { remembered.columns.remove(key) } else { remembered.columns.insert(key, columns) };
        if before.unwrap_or_default() == remembered.columns.get(key).map_or(&[][..], Vec::as_slice) {
            return;
        }
        remembered.unwritten_columns.insert(key);
        if let Some(later) = remembered.writes_columns_at.take() {
            later.remove();
        }
        let weak = Rc::downgrade(&self.0);
        remembered.writes_columns_at = Some(glib::timeout_add_local_once(COLUMNS_ARE_LEFT_ALONE_FOR, move || {
            if let Some(remembered) = weak.upgrade() {
                // It has fired, and is no more.
                remembered.borrow_mut().writes_columns_at = None;
                Self(remembered).write_columns();
            }
        }));
    }

    /// Has them written now, if they are not: when a view goes, and at the end.
    pub(crate) fn write_columns(&self) {
        let mut remembered = self.0.borrow_mut();
        if let Some(later) = remembered.writes_columns_at.take() {
            later.remove();
        }
        for key in std::mem::take(&mut remembered.unwritten_columns) {
            let columns = remembered.columns.get(key).cloned().unwrap_or_default();
            remembered.has_written(GnomeStorageTask::RememberColumns { key, columns });
        }
    }
}

/// The key of the plan for that. All panes have one.
fn pane_key(plan: &'static GnomePlan) -> Option<&'static str> {
    plan.windows.iter().flat_map(|window| window.parts.iter()).find_map(|part| if let GnomePartRealisation::UtilityPane { remembered_as, .. } = &part.realised_as { Some(&**remembered_as) } else { None })
}

/// The keys of the plan for the columns of its lists.
fn column_keys(plan: &'static GnomePlan) -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = Vec::new();
    for part in plan.windows.iter().flat_map(|window| window.parts.iter()) {
        if let GnomePartRealisation::ColumnView(view) = &part.realised_as
            && let Some(memory) = &view.column_memory
            && !keys.contains(&&*memory.remembered_as)
        {
            keys.push(&memory.remembered_as);
        }
    }
    keys
}

/// The keys that are no settings.
#[derive(Debug, Clone)]
struct GnomeMemoryKeys {
    pane: Option<&'static str>,
    columns: Vec<&'static str>,
}

/// What there is under them.
#[derive(Debug, Clone, Default)]
struct GnomeMemoryRead {
    /// Whether the last window had its pane, if anybody has ever said.
    pane_is_shown: Option<bool>,
    columns: BTreeMap<&'static str, Vec<String>>,
}

/// From where, and to where.
#[derive(Debug, Clone, Default)]
struct GnomeSettingsPlace {
    /// Where the compiled schema is. `None`: wherever GLib looks.
    schemas: Option<PathBuf>,
    /// The file to keep values in. `None`: what the desktop has.
    keyfile: Option<PathBuf>,
    /// Where an administrator's locks are, if not where GLib has them.
    #[cfg(test)]
    system: Option<PathBuf>,
}

impl GnomeSettingsPlace {
    /// The same place, for a thread of its own. To be called on the UI thread, whose the default object is from then on: it hears of
    /// changes where it was made.
    fn for_another_thread(&self) -> Self {
        let is_a_file = self.keyfile.is_none() && gio::SettingsBackend::default().type_().name() == "GKeyfileSettingsBackend";
        // As that one finds its file (`g_keyfile_settings_backend_constructed`).
        let keyfile = if is_a_file { Some(glib::user_config_dir().join("glib-2.0/settings/keyfile")) } else { self.keyfile.clone() };
        Self { keyfile, ..self.clone() }
    }
}

/// Its half on the UI thread, where nothing waits before the end.
#[derive(Debug)]
struct GnomeStorageThread {
    tasks: Sender<GnomeStorageTask>,
    context: glib::MainContext,
    /// Nothing is ever sent: it is closed when the thread has ended.
    ended: Receiver<()>,
    owed: Arc<GnomeOwedSettings>,
    inbox: StoreInbox,
}

#[derive(Debug)]
enum GnomeStorageTask {
    Keep(SettingsWrite),
    ReadAgain,
    RememberPane { key: &'static str, is_shown: bool },
    /// None at all: the key goes.
    RememberColumns { key: &'static str, columns: Vec<String> },
}

/// What somebody has set and is not known to be stored, by the latest write of each setting.
#[derive(Debug, Default)]
struct GnomeOwedSettings(Mutex<BTreeMap<SettingId, (SettingsWriteNumber, SettingNotSaved)>>);

impl GnomeOwedSettings {
    fn owed(&self) -> MutexGuard<'_, BTreeMap<SettingId, (SettingsWriteNumber, SettingNotSaved)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_asked(&self, write: &SettingsWrite) {
        let because = || "the system had not answered when this app ended".to_owned();
        self.owed().extend(write.changes.iter().map(|SettingChange { setting, to }| (*setting, (write.write, SettingNotSaved { setting: *setting, to: to.clone(), because: because() }))));
    }

    /// `why`: `None` if there is nothing left to do for it.
    fn is_answered(&self, write: SettingsWriteNumber, setting: SettingId, why: Option<&str>) {
        let mut owed = self.owed();
        // Another value may have been asked for since, and that one counts.
        let Some((latest, unsaved)) = owed.get_mut(&setting).filter(|(latest, _)| *latest == write) else { return };
        debug_assert_eq!(*latest, write);
        match why {
            Some(because) => unsaved.because = because.to_owned(),
            None => {
                owed.remove(&setting);
            }
        }
    }
}

impl GnomeSettingStorage {
    /// `schema` is the digest of the schema that was made with `plan` (`GNOME_GSETTINGS_SCHEMA_DIGEST` of the crate that has the plan).
    pub fn new(plan: &'static GnomePlan, schema: PlanDigest) -> Self {
        Self { place: GnomeSettingsPlace::default(), schema, plan, thread: None, memory: GnomeWindowMemory::default() }
    }

    fn words(&self, definition: &'static AppDefinition) -> GnomeNoStorageTexts {
        let GnomeNoStorageWords { app_is_incomplete, not_begun, folder_is_closed } = &self.plan.refusals.no_storage;
        let wording = GnomeWording::of(definition);
        GnomeNoStorageTexts { app_is_incomplete: wording.message(app_is_incomplete), not_begun: wording.message(not_begun), folder_is_closed: wording.message(folder_is_closed) }
    }

    fn did_not_begin(&self, definition: &'static AppDefinition, for_the_log: String) -> GnomeNothingToStoreIn {
        GnomeNothingToStoreIn { for_the_log, for_a_person: self.words(definition).not_begun }
    }

    /// For [`realise_gnome`](crate::realise_gnome). It knows what is stored once the store has been made with this storage.
    pub fn window_memory(&self) -> GnomeWindowMemory {
        self.memory.clone()
    }
}

/// `GnomeNoStorageWords`, ready to be said.
#[derive(Debug, Clone)]
struct GnomeNoStorageTexts {
    app_is_incomplete: String,
    not_begun: String,
    folder_is_closed: String,
}

impl GnomeNoStorageTexts {
    fn that_it_is_closed(&self, folder: &str) -> String {
        fill(&self.folder_is_closed, &[(PlanArgument::Folder, folder)])
    }
}

#[derive(Debug)]
struct GnomeNothingToStoreIn {
    for_the_log: String,
    for_a_person: String,
}

impl SettingStorage for GnomeSettingStorage {
    fn start(&mut self, declared: &'static AppDefinition, inbox: StoreInbox) -> Vec<(SettingId, ObservedSetting)> {
        let context = glib::MainContext::new();
        let (tasks, to_do) = channel();
        let (says_what_is_there, first) = sync_channel(1);
        let (is_alive, ended) = channel::<()>();
        let owed = Arc::<GnomeOwedSettings>::default();

        let work = {
            let (context, inbox, owed, place, schema) = (context.clone(), inbox.clone(), Arc::clone(&owed), self.place.for_another_thread(), self.schema.clone());
            // A clause after "could not be saved: ".
            let not_written = GnomeWording::of(declared).message(&self.plan.refusals.setting_not_written);
            let words = self.words(declared);
            let keys = GnomeMemoryKeys { pane: pane_key(self.plan), columns: column_keys(self.plan) };
            move || {
                let _is_alive = is_alive;
                let begun = context.with_thread_default(|| match GnomeStoredSettings::open(&place, &schema, declared, keys, words) {
                    Ok(settings) => settings.serve(&context, &to_do, &says_what_is_there, &GnomeStorageAnswers { inbox, owed, not_written }),
                    Err(because) => {
                        let _ = says_what_is_there.send(Err(because));
                    }
                });
                begun.expect("nobody else has the context of this thread");
            }
        };
        let begun = std::thread::Builder::new().name("gnome-settings".to_owned()).spawn(work);
        // A program that starts waits for this, and reading is quick: dconf maps a file, and the other place is one.
        let because = match begun {
            Ok(_) => match first.recv() {
                Ok(Ok((held, GnomeMemoryRead { pane_is_shown, columns }))) => {
                    let stored_by = Some((tasks.clone(), context.clone()));
                    *self.memory.0.borrow_mut() = GnomeRemembered { pane_is_shown, columns, pane_key: pane_key(self.plan), stored_by, ..GnomeRemembered::default() };
                    self.thread = Some(GnomeStorageThread { tasks, context, ended, owed, inbox });
                    return held;
                }
                Ok(Err(because)) => GnomeNothingToStoreIn { for_the_log: because, for_a_person: self.words(declared).app_is_incomplete },
                Err(_) => self.did_not_begin(declared, "what reads them has failed, which is a mistake in this app; the log has its last words".to_owned()),
            },
            Err(error) => self.did_not_begin(declared, format!("the system did not let this app begin to read them ({error})")),
        };
        // Which file, and where it was looked for, is nothing for a banner.
        glib::g_message!("diogenes", "no settings are remembered, because {}", because.for_the_log);
        NoSettingStorage::new(because.for_a_person).start(declared, inbox)
    }

    fn keep(&self, write: SettingsWrite) {
        let Some(thread) = &self.thread else {
            debug_assert!(false, "{write:?} was handed to a storage that has said it cannot remember anything");
            return;
        };
        thread.owed.is_asked(&write);
        let failed = write.failed("the part of this app that writes them has failed");
        match thread.tasks.send(GnomeStorageTask::Keep(write)) {
            Ok(()) => thread.context.wakeup(),
            Err(_) => thread.inbox.post(failed),
        }
    }

    fn read_again(&self) {
        if let Some(thread) = &self.thread
            && thread.tasks.send(GnomeStorageTask::ReadAgain).is_ok()
        {
            thread.context.wakeup();
        }
    }

    fn finish(self: Box<Self>) -> Vec<SettingNotSaved> {
        let Some(GnomeStorageThread { tasks, context, ended, owed, inbox: _ }) = self.thread else { return Vec::new() };
        self.memory.write_columns();
        // With the last who could ask for something, the thread ends.
        drop(tasks);
        self.memory.0.borrow_mut().stored_by = None;
        context.wakeup();
        match ended.recv_timeout(PATIENCE_AT_THE_END) {
            Ok(()) | Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout) => {}
        }
        std::mem::take(&mut *owed.owed()).into_values().map(|(_, unsaved)| unsaved).collect()
    }
}

/// To whom the thread answers.
#[derive(Debug)]
struct GnomeStorageAnswers {
    inbox: StoreInbox,
    owed: Arc<GnomeOwedSettings>,
    not_written: String,
}

/// The settings, and what windows remember.
type GnomeFirstReading = (Vec<(SettingId, ObservedSetting)>, GnomeMemoryRead);

/// The settings on their thread, which is the only one that has them.
#[derive(Debug)]
struct GnomeStoredSettings {
    settings: gio::Settings,
    declared: Vec<&'static SettingDeclaration>,
    /// The folder of the file that they are in, if they are in one, and how it is said that nothing can be put there.
    folder: Option<(gio::File, String)>,
    /// What the store was told last.
    told: BTreeMap<SettingId, ObservedSetting>,
    /// What windows remembered as this began.
    remembered: GnomeMemoryRead,
    /// GLib has said something since that was read. What it said is not used: everything is read again (0045 section 3, item 3).
    has_news: Rc<Cell<bool>>,
}

impl GnomeStoredSettings {
    /// `Err`: why there is nothing to store in, as the end of a sentence.
    fn open(place: &GnomeSettingsPlace, digest: &PlanDigest, definition: &'static AppDefinition, keys: GnomeMemoryKeys, words: GnomeNoStorageTexts) -> Result<Self, String> {
        let id = definition.identity.id;
        let file = format!("{id}.gschema.xml");
        let source = match &place.schemas {
            Some(directory) => gio::SettingsSchemaSource::from_directory(directory, None, false).ok(),
            None => gio::SettingsSchemaSource::default(),
        };
        let schema = source.and_then(|source| source.lookup(id, true)).ok_or_else(|| {
            let looked_in = place.schemas.clone().map_or_else(where_schemas_are_installed, |directory| vec![directory]);
            let looked_in: Vec<_> = looked_in.iter().map(|directory| directory.display().to_string()).collect();
            format!("the file `{file}` of this app is not installed, or was not compiled, in any of {}; install the app again", looked_in.join(", "))
        })?;
        let declared: Vec<_> = definition.settings.offered_on(Platform::Gnome).collect();
        let found = schema.has_key(PlanDigest::GSETTINGS_KEY).then(|| schema.key(PlanDigest::GSETTINGS_KEY).default_value().get::<String>()).flatten();
        // By the digest no key can be missing; and GLib ends the process for one that is.
        if found.as_deref() != Some(&*digest.0) || declared.iter().map(|setting| setting.id.0).chain(keys.pane).chain(keys.columns.iter().copied()).any(|key| !schema.has_key(key)) {
            return Err(format!(
                "the file `{file}` that is installed belongs to another version of this app (it says {}, and this version needs {}); install the app again",
                found.as_deref().unwrap_or("nothing"),
                digest.0,
            ));
        }

        let keyfile = place.keyfile.as_ref().map(|file| gio::functions::keyfile_settings_backend_new(&file.to_string_lossy(), "/", None));
        #[cfg(test)]
        let keyfile = tests::with_locks_of(place).or(keyfile);
        let settings = gio::Settings::new_full(&schema, keyfile.as_ref(), None);
        let has_news = Rc::new(Cell::new(false));
        // Before the first reading: GLib tells of a key only once it has been read with somebody listening.
        let heard = Rc::clone(&has_news);
        settings.connect_changed(None, move |_, _| heard.set(true));
        let heard = Rc::clone(&has_news);
        settings.connect_writable_changed(None, move |_, _| heard.set(true));
        let remembered = GnomeMemoryRead {
            pane_is_shown: keys.pane.and_then(|key| settings.user_value(key)?.get()),
            columns: keys.columns.iter().filter_map(|key| Some((*key, settings.user_value(key)?.get()?))).collect(),
        };
        let folder = place.keyfile.as_ref().and_then(|file| file.parent()).map(|folder| {
            let named = legible_text(&folder.to_string_lossy()).into_owned();
            (gio::File::for_path(folder), words.that_it_is_closed(&named))
        });
        let mut this = Self { settings, declared, folder, told: BTreeMap::new(), remembered, has_news };
        this.told = this.read_all().collect();
        Ok(this)
    }

    /// Until there is nobody left to ask for anything.
    fn serve(mut self, context: &glib::MainContext, to_do: &Receiver<GnomeStorageTask>, first: &SyncSender<Result<GnomeFirstReading, String>>, answers: &GnomeStorageAnswers) {
        let _ = first.send(Ok((self.told.clone().into_iter().collect(), self.remembered.clone())));
        loop {
            match to_do.try_recv() {
                Ok(GnomeStorageTask::Keep(write)) => {
                    let write = self.keep(write, context, answers);
                    answers.inbox.post(write);
                }
                Ok(GnomeStorageTask::ReadAgain) => {
                    self.told = self.read_all().collect();
                    answers.inbox.post(Message::SettingsObserved { observed: self.told.clone().into_iter().collect() });
                }
                Ok(GnomeStorageTask::RememberPane { key, is_shown }) => {
                    // As with the size of any window: nobody is told if it is lost, and GLib writes down why.
                    let _ = self.settings.set_boolean(key, is_shown);
                }
                Ok(GnomeStorageTask::RememberColumns { key, columns }) => {
                    if columns.is_empty() {
                        self.settings.reset(key);
                    } else if let Err(error) = self.settings.set_strv(key, columns) {
                        let because = if self.settings.is_writable(key) { error.to_string() } else { "the administrator of this computer has set it".to_owned() };
                        glib::g_warning!("diogenes", "which columns the list has could not be remembered as `{key}`, so the next window has others: {because}");
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    // Of a setting each write has waited for this already.
                    gio::Settings::sync();
                    return;
                }
                // Until GLib has something, or `wakeup`, which is not lost if it comes before this.
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    context.iteration(true);
                }
            }
            if self.has_news.take() {
                self.tell_what_is_new(&answers.inbox);
            }
        }
    }

    fn read_all(&self) -> impl Iterator<Item = (SettingId, ObservedSetting)> {
        self.declared.iter().map(|declared| (declared.id, self.read(declared)))
    }

    fn read(&self, declared: &'static SettingDeclaration) -> ObservedSetting {
        let key = declared.id.0;
        let judged = |value: glib::Variant| judge_stored_setting(declared, Platform::Gnome, raw(&value));
        let changeable = match self.settings.is_writable(key) {
            true => SettingChangeable::Yes,
            // GLib says no to both. What is true of the folder is said first: if there is a lock as well, that is said once the folder is open.
            false => self.closed_folder().map_or(SettingChangeable::LockedByAdministrator, |because| SettingChangeable::NoStorage { because }),
        };
        // An administrator's value, forced or as a default, or that of the schema, which a distribution may have changed.
        let beneath = if changeable == SettingChangeable::LockedByAdministrator { Some(self.settings.value(key)) } else { self.settings.default_value(key) };
        ObservedSetting {
            stored: self.settings.user_value(key).map_or(StoredSetting::Nothing, judged),
            beneath: beneath.map_or(StoredSetting::Nothing, judged),
            changeable,
        }
    }

    /// Why nothing can be put into the folder of the settings, asked in the way in which GLib asks (`g_keyfile_settings_backend_get_writable`, GLib
    /// 2.90.1). `None`: something can, or they are in no file but in dconf, which does not look.
    fn closed_folder(&self) -> Option<String> {
        let (folder, because) = self.folder.as_ref()?;
        let may = folder.query_info("access::can-write,access::can-execute", gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE);
        let is_open = may.is_ok_and(|may| ["access::can-write", "access::can-execute"].into_iter().all(|access| may.boolean(access)));
        (!is_open).then(|| because.clone())
    }

    fn tell_what_is_new(&mut self, inbox: &StoreInbox) {
        let observed: Vec<_> = self.read_all().filter(|(setting, now)| self.told.get(setting) != Some(now)).collect();
        if !observed.is_empty() {
            self.told.extend(observed.iter().cloned());
            inbox.post(Message::SettingsObserved { observed });
        }
    }

    /// Writes, waits, and reads what it has written. Only that is an answer (0045 section 3, item 2).
    fn keep(&mut self, SettingsWrite { write, changes }: SettingsWrite, context: &glib::MainContext, answers: &GnomeStorageAnswers) -> Message {
        let begun: Vec<_> = changes
            .into_iter()
            .map(|change| {
                let declared = self.declared.iter().copied().find(|declared| declared.id == change.setting);
                let written = declared.map(|declared| {
                    let before = self.read(declared).stored;
                    GnomeWrittenSetting { declared, was_taken: self.write(declared, &change.to), before }
                });
                (change, written)
            })
            .collect();
        gio::Settings::sync();
        self.hear_out(context);

        let mut outcomes = Vec::with_capacity(begun.len());
        let mut has_put_back = false;
        for (SettingChange { setting, to }, written) in begun {
            let outcome = match written {
                Some(GnomeWrittenSetting { declared, was_taken, before }) => {
                    let now = self.read(declared);
                    let is_held = holds(&now.stored, &to);
                    if now.changeable == SettingChangeable::LockedByAdministrator {
                        Err(SettingNotKept::LockedMeanwhile(now))
                    } else if was_taken && (is_held || now.stored != before) {
                        // The latter: somebody else was quicker.
                        Ok(now)
                    } else {
                        if now.stored != before {
                            // It is in memory alone, and would be taken for stored when it is read again.
                            self.put_back(declared, &before);
                            has_put_back = true;
                        }
                        let because = match &now.changeable {
                            SettingChangeable::NoStorage { because } => because.clone(),
                            SettingChangeable::Yes | SettingChangeable::LockedByAdministrator => answers.not_written.clone(),
                        };
                        Err(SettingNotKept::Failed { because })
                    }
                }
                None => Err(SettingNotKept::Failed { because: "there is no such setting on GNOME".to_owned() }),
            };
            let still_owed = match &outcome {
                Err(SettingNotKept::Failed { because }) => Some(because.as_str()),
                Ok(_) | Err(SettingNotKept::LockedMeanwhile(_)) => None,
            };
            answers.owed.is_answered(write, setting, still_owed);
            outcomes.push((setting, outcome));
        }
        if has_put_back {
            gio::Settings::sync();
            self.hear_out(context);
        }
        // Of what was written the answer says it, and of a failure nothing more is to be said (0045 section 3, item 4).
        let written: Vec<_> = self.read_all().filter(|(setting, _)| outcomes.iter().any(|(written, _)| written == setting)).collect();
        self.told.extend(written);
        // Others may have been changed meanwhile.
        self.has_news.set(true);
        Message::SettingsKept { write, outcomes }
    }

    /// `true`: GLib has not said that it failed, which is not to say that it has not.
    fn write(&self, declared: &SettingDeclaration, to: &SettingTarget) -> bool {
        let key = declared.id.0;
        match to {
            SettingTarget::Value(value) => variant(value).is_some_and(|value| self.settings.set_value(key, &value).is_ok()),
            // `reset` says nothing. So what the setting will come to is written first, which can fail.
            SettingTarget::Default => {
                let can_write = self.settings.default_value(key).is_some_and(|value| self.settings.set_value(key, &value).is_ok());
                if can_write {
                    self.settings.reset(key);
                }
                can_write
            }
        }
    }

    /// Has GLib forget what it could not write. That fails as well, and there is nobody to tell.
    fn put_back(&self, declared: &SettingDeclaration, before: &StoredSetting) {
        match before {
            StoredSetting::Value(value) => {
                if let Some(value) = variant(value) {
                    let _ = self.settings.set_value(declared.id.0, &value);
                }
            }
            StoredSetting::Nothing | StoredSetting::DoesNotFit { .. } => self.settings.reset(declared.id.0),
        }
    }

    /// What our own write has set off, of which nobody is told.
    fn hear_out(&self, context: &glib::MainContext) {
        while context.pending() {
            context.iteration(false);
        }
    }
}

#[derive(Debug)]
struct GnomeWrittenSetting {
    declared: &'static SettingDeclaration,
    was_taken: bool,
    before: StoredSetting,
}

fn holds(stored: &StoredSetting, wanted: &SettingTarget) -> bool {
    match (stored, wanted) {
        (StoredSetting::Value(stored), SettingTarget::Value(wanted)) => stored == wanted,
        (StoredSetting::Nothing, SettingTarget::Default) => true,
        _ => false,
    }
}

/// In the types that the schema has: `emit_gnome_gsettings_schema` of the idiom crate. `None`: a folder that no text can name.
fn variant(value: &SettingValue) -> Option<glib::Variant> {
    Some(match value {
        SettingValue::Flag(flag) => flag.to_variant(),
        SettingValue::Number(number) => number.to_variant(),
        SettingValue::Choice(_) | SettingValue::Directory(_) | SettingValue::Text(_) => value.as_text()?.to_variant(),
    })
}

fn raw(value: &glib::Variant) -> RawSetting {
    if let Some(flag) = value.get::<bool>() {
        RawSetting::Flag(flag)
    } else if let Some(number) = value.get::<i64>() {
        RawSetting::Number(number)
    } else if let Some(text) = value.get::<String>() {
        RawSetting::Text(text)
    } else {
        RawSetting::Other(value.print(true).into())
    }
}

/// Where GLib looks (`g_settings_schema_source_get_default`), for whoever has to put something there.
fn where_schemas_are_installed() -> Vec<PathBuf> {
    let asked_for = std::env::var_os("GSETTINGS_SCHEMA_DIR").map(|directories| std::env::split_paths(&directories).collect::<Vec<_>>()).unwrap_or_default();
    let data = std::iter::once(glib::user_data_dir()).chain(glib::system_data_dirs());
    asked_for.into_iter().chain(data.map(|directory| directory.join("glib-2.0/schemas"))).collect()
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    use diogenes_store::testing::{
        CountingWaker, RecordingApplication, RecordingExecutor, RecordingSink, SETTING_COPIES, SETTING_FOLDER, SETTING_FOLDERS_FIRST, SETTING_NOTE, SETTING_OPENS_AS, SYNTHETIC_APP,
    };
    use diogenes_store::{
        AppState, Intent, OperationRefusalReason, SettingChanger, SettingKeeping, SettingRefusalReason, SettingState, Store, StoreHandle, StoreInstanceNonce, StoreState, StoreTuning,
    };
    use diogenes_ui_model::ChoiceId;

    use super::*;
    use crate::toy_plans::written::GNOME_PLAN as PLAN;

    /// A folder with a schema for [`SYNTHETIC_APP`] in it, and what is stored by it.
    #[derive(Debug)]
    struct Scratch(PathBuf);

    const DIGEST: &str = "0123456789abcdef";

    impl Scratch {
        fn new() -> Self {
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let directory = std::env::temp_dir().join(format!("diogenes-gnome-settings-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
            let this = Self(directory);
            std::fs::create_dir_all(this.0.join("schemas")).unwrap();
            let id = SYNTHETIC_APP.identity.id;
            let text = format!(
                r#"<schemalist><schema id="{id}" path="/{}/">
                    <key name="folders-first" type="b"><default>false</default></key>
                    <key name="copies" type="x"><range min="1" max="9"/><default>1</default></key>
                    <key name="opens-as" type="s"><choices><choice value="show"/><choice value="extract"/></choices><default>'show'</default></key>
                    <key name="folder" type="s"><default>''</default></key>
                    <key name="note" type="s"><default>'none'</default></key>
                    <key name="side-pane-shown" type="b"><default>false</default></key>
                    <key name="specimen-list-columns" type="as"><default>[]</default></key>
                    <key name="plan-digest" type="s"><default>'{DIGEST}'</default></key>
                </schema></schemalist>"#,
                id.replace('.', "/")
            );
            std::fs::write(this.0.join("schemas").join(format!("{id}.gschema.xml")), text).unwrap();
            let compiled = Command::new("glib-compile-schemas").arg("--strict").arg(this.0.join("schemas")).status();
            assert!(compiled.expect("the dev shell has it").success());
            this
        }

        fn place(&self) -> GnomeSettingsPlace {
            GnomeSettingsPlace { schemas: Some(self.0.join("schemas")), keyfile: Some(self.keyfile()), system: None }
        }

        fn keyfile(&self) -> PathBuf {
            self.0.join("kept/keyfile")
        }

        fn stored(&self) -> String {
            std::fs::read_to_string(self.keyfile()).unwrap_or_default()
        }

        /// Somebody else, such as `gsettings set`.
        fn set_from_outside(&self, key: &str, value: &str) {
            let group = SYNTHETIC_APP.identity.id.replace('.', "/");
            // As GLib writes it: another file is put in its place.
            let new = self.0.join("kept/new");
            std::fs::write(&new, format!("[{group}]\n{key}={value}\n")).unwrap();
            std::fs::rename(new, self.keyfile()).unwrap();
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A store over a real `GSettings`, as an app has it.
    #[derive(Debug)]
    struct Running {
        store: StoreHandle,
        sink: RecordingSink,
    }

    impl Running {
        fn start(place: GnomeSettingsPlace, digest: &'static str) -> Self {
            let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
            let storage = GnomeSettingStorage { place, ..GnomeSettingStorage::new(&PLAN, PlanDigest(digest.into())) };
            let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
            let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), Box::new(storage), inbox, StoreTuning::default()));
            Self { store, sink: RecordingSink::default() }
        }

        fn ask(&mut self, setting: SettingId, to: SettingTarget) {
            self.store.dispatch(Intent::SettingsChangeRequested { changes: vec![SettingChange { setting, to }], by: SettingChanger::SettingsPage });
        }

        fn state(&self, setting: SettingId) -> SettingState {
            self.store.with(|store| store.view().setting_state(setting).cloned()).unwrap()
        }

        fn wait(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !is_so(self) {
                assert!(Instant::now() < deadline, "{what}: it did not come about");
                std::thread::sleep(Duration::from_millis(5));
                self.store.run_turn(&mut self.sink);
            }
        }

        fn wait_for_answer(&mut self, setting: SettingId) -> SettingState {
            self.wait("an answer", |this| !matches!(this.state(setting).keeping(), SettingKeeping::Underway { .. }));
            self.state(setting)
        }

        fn refused(&self) -> Vec<(OperationRefusalReason, String)> {
            self.sink.turns.iter().flat_map(|turn| &turn.refusals).flat_map(|report| &report.refused).map(|thing| (thing.refusal.reason, thing.refusal.message.clone())).collect()
        }
    }

    fn one_of_each() -> Vec<(SettingId, SettingValue)> {
        vec![
            (SETTING_FOLDERS_FIRST.id(), SettingValue::Flag(true)),
            (SETTING_COPIES.id(), SettingValue::Number(7)),
            (SETTING_OPENS_AS.id(), SettingValue::Choice(ChoiceId("extract"))),
            (SETTING_FOLDER.id(), SettingValue::Directory(Some("/a folder/ü \"’".into()))),
            (SETTING_NOTE.id(), SettingValue::Text("two\nlines, 'quoted'".to_owned())),
        ]
    }

    #[test]
    fn what_is_set_is_there_when_the_app_starts_again_until_it_is_put_back() {
        let scratch = Scratch::new();
        let mut app = Running::start(scratch.place(), DIGEST);
        for (setting, value) in one_of_each() {
            app.ask(setting, SettingTarget::Value(value));
        }
        assert_eq!(app.store.finish_settings(), []);

        let mut again = Running::start(scratch.place(), DIGEST);
        for (setting, value) in one_of_each() {
            assert_eq!((again.state(setting).in_force(), &again.state(setting).seen().stored), (&value, &StoredSetting::Value(value.clone())));
            again.ask(setting, SettingTarget::Default);
            assert_eq!(again.wait_for_answer(setting).seen().stored, StoredSetting::Nothing);
        }
        assert!(!scratch.stored().contains('='), "nothing is left behind: {}", scratch.stored());
        assert_eq!(again.refused(), []);
    }

    /// 0025 item 4.4.
    #[test]
    fn a_window_is_remembered_as_the_last_was_left() {
        let scratch = Scratch::new();
        let start = |place| {
            let storage = GnomeSettingStorage { place, ..GnomeSettingStorage::new(&PLAN, PlanDigest(DIGEST.into())) };
            let memory = storage.window_memory();
            let mut storage: Box<dyn SettingStorage> = Box::new(storage);
            storage.start(&SYNTHETIC_APP, StoreInbox::new(Arc::new(CountingWaker::default())));
            (storage, memory)
        };
        let (storage, memory) = start(scratch.place());
        assert_eq!(memory.pane_is_shown(), None);
        for is_shown in [true, false, true] {
            memory.remember_pane(is_shown);
        }
        let since = Instant::now();
        assert_eq!(storage.finish(), []);
        assert!(since.elapsed() < PATIENCE_AT_THE_END / 2, "whoever remembers does not keep the thread from ending");
        assert!(scratch.stored().contains("side-pane-shown=true"), "{}", scratch.stored());
        let (storage, memory) = start(scratch.place());
        assert_eq!(memory.pane_is_shown(), Some(true));
        storage.finish();

        // Nothing to store it in: it lasts as long as the process.
        let (_storage, memory) = start(GnomeSettingsPlace { schemas: Some(scratch.0.join("kept")), ..scratch.place() });
        memory.remember_pane(true);
        assert_eq!(memory.pane_is_shown(), Some(true));
    }

    /// 0056 section 4: not for each step of a change, and in any case before the end. A reset leaves no key.
    #[gtk::test]
    fn columns_are_written_once_they_are_left_alone_and_at_the_end() {
        const KEY: &str = "specimen-list-columns";
        let scratch = Scratch::new();
        let start = || {
            let storage = GnomeSettingStorage { place: scratch.place(), ..GnomeSettingStorage::new(&PLAN, PlanDigest(DIGEST.into())) };
            let memory = storage.window_memory();
            let mut storage: Box<dyn SettingStorage> = Box::new(storage);
            storage.start(&SYNTHETIC_APP, StoreInbox::new(Arc::new(CountingWaker::default())));
            (storage, memory)
        };
        let columns = |texts: &[&str]| texts.iter().map(|text| (*text).to_owned()).collect::<Vec<_>>();
        let wait = |duration: Duration, until: &dyn Fn() -> bool| {
            let end = Instant::now() + duration;
            while Instant::now() < end && !until() {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(5));
            }
            until()
        };

        let (storage, memory) = start();
        assert_eq!(memory.columns(KEY), columns(&[]));
        memory.remember_columns(KEY, columns(&["name", "size"]));
        assert_eq!(memory.columns(KEY), columns(&["name", "size"]), "the next window has them at once");
        memory.remember_columns(KEY, columns(&["name", "-size"]));
        assert_eq!(memory.0.borrow().unwritten_columns.len(), 1, "nothing is written yet");
        assert!(wait(Duration::from_secs(10), &|| scratch.stored().contains("specimen-list-columns=['name', '-size']")), "{}", scratch.stored());
        memory.remember_columns(KEY, columns(&["-size", "name"]));
        assert_eq!(storage.finish(), []);
        assert!(scratch.stored().contains("specimen-list-columns=['-size', 'name']"), "{}", scratch.stored());

        let (storage, memory) = start();
        assert_eq!(memory.columns(KEY), columns(&["-size", "name"]));
        memory.remember_columns(KEY, columns(&[]));
        assert_eq!(storage.finish(), []);
        assert!(!scratch.stored().contains(KEY), "a later version's better default reaches whoever never chose: {}", scratch.stored());
        let (storage, memory) = start();
        assert_eq!(memory.columns(KEY), columns(&[]));
        storage.finish();
    }

    #[test]
    fn what_somebody_else_sets_holds_at_once_and_our_own_is_no_news() {
        let scratch = Scratch::new();
        let mut app = Running::start(scratch.place(), DIGEST);
        app.ask(SETTING_COPIES.id(), SettingTarget::Value(SettingValue::Number(3)));
        app.wait_for_answer(SETTING_COPIES.id());

        scratch.set_from_outside("copies", "8");
        app.wait("what somebody else set", |app| *app.state(SETTING_COPIES.id()).in_force() == SettingValue::Number(8));

        // GLib hides what the schema does not allow, and nobody can know (0045 section 7).
        scratch.set_from_outside("copies", "99");
        app.wait("the default", |app| *app.state(SETTING_COPIES.id()).in_force() == SettingValue::Number(1));
        assert_eq!(app.state(SETTING_COPIES.id()).seen().stored, StoredSetting::Nothing);
        assert_eq!(app.refused(), []);
    }

    /// The file cannot be replaced, because a folder is in its place: that stops whoever runs the tests as root too.
    #[test]
    fn what_cannot_be_written_holds_until_the_app_ends_and_is_said() {
        let scratch = Scratch::new();
        let mut app = Running::start(scratch.place(), DIGEST);
        let folders_first = SETTING_FOLDERS_FIRST.id();
        std::fs::create_dir(scratch.keyfile()).unwrap();
        std::fs::write(scratch.keyfile().join("something"), "").unwrap();

        app.ask(folders_first, SettingTarget::Value(SettingValue::Flag(true)));
        let state = app.wait_for_answer(folders_first);
        assert!(matches!(state.keeping(), SettingKeeping::NotKept { .. }), "{state:?}");
        assert_eq!((state.in_force(), &state.seen().stored), (&SettingValue::Flag(true), &StoredSetting::Nothing));
        app.wait("being told", |app| !app.refused().is_empty());
        let [(OperationRefusalReason::Setting { because: SettingRefusalReason::NotKept, .. }, message)] = &app.refused()[..] else { panic!("{:?}", app.refused()) };
        assert!(message.contains("until you close this app"), "{message}");

        // GLib had it in memory. That is not to be taken for stored by whoever reads again, such as a dialog that opens.
        app.store.read_settings_again();
        std::thread::sleep(Duration::from_millis(200));
        app.store.run_turn(&mut app.sink);
        assert!(matches!(app.state(folders_first).keeping(), SettingKeeping::NotKept { .. }), "{:?}", app.state(folders_first));

        // The way back to the default says nothing in GLib when it fails.
        app.ask(folders_first, SettingTarget::Default);
        assert!(matches!(app.wait_for_answer(folders_first).keeping(), SettingKeeping::NotKept { to: SettingTarget::Default, .. }));

        app.ask(folders_first, SettingTarget::Value(SettingValue::Flag(true)));
        let unsaved = app.store.finish_settings();
        assert!(matches!(&unsaved[..], [SettingNotSaved { setting, .. }] if *setting == folders_first), "{unsaved:?}");
    }

    #[test]
    fn what_was_not_written_goes_with_the_next_write_that_can_be() {
        let scratch = Scratch::new();
        let mut app = Running::start(scratch.place(), DIGEST);
        std::fs::create_dir(scratch.keyfile()).unwrap();
        app.ask(SETTING_COPIES.id(), SettingTarget::Value(SettingValue::Number(5)));
        app.wait_for_answer(SETTING_COPIES.id());

        std::fs::remove_dir(scratch.keyfile()).unwrap();
        app.ask(SETTING_FOLDERS_FIRST.id(), SettingTarget::Value(SettingValue::Flag(true)));
        assert_eq!(app.store.finish_settings(), []);
        let again = Running::start(scratch.place(), DIGEST);
        assert_eq!((again.state(SETTING_COPIES.id()).in_force(), again.state(SETTING_FOLDERS_FIRST.id()).in_force()), (&SettingValue::Number(5), &SettingValue::Flag(true)));
    }

    /// `tools/headless-run` has the desktop's settings in a file, as a Flatpak has. dconf is made for several threads.
    #[gtk::test]
    fn the_thread_shares_no_file_object_with_gtk() {
        let place = GnomeSettingsPlace::default().for_another_thread();
        let theirs = gio::SettingsBackend::default().type_().name();
        assert_eq!(place.keyfile.is_some_and(|file| file.ends_with("glib-2.0/settings/keyfile")), theirs == "GKeyfileSettingsBackend", "{theirs}");
    }

    /// Without its folder GLib calls the whole of it "not writable", which is how it tells of an administrator's lock too. Nobody is blamed for a
    /// folder, and it is named.
    #[test]
    fn a_folder_that_is_closed_is_no_administrator_s_doing() {
        let scratch = Scratch::new();
        let mut app = Running::start(scratch.place(), DIGEST);
        assert!(app.state(SETTING_COPIES.id()).can_be_changed());
        std::fs::remove_dir_all(scratch.0.join("kept")).unwrap();
        app.wait("that it is closed", |app| !app.state(SETTING_COPIES.id()).can_be_changed());
        let SettingChangeable::NoStorage { because } = app.state(SETTING_COPIES.id()).seen().changeable.clone() else { panic!("{:?}", app.state(SETTING_COPIES.id())) };
        assert!(because.contains(&*scratch.0.join("kept").to_string_lossy()), "{because}");

        app.ask(SETTING_COPIES.id(), SettingTarget::Value(SettingValue::Number(5)));
        app.store.run_turn(&mut app.sink);
        let [(OperationRefusalReason::Setting { because: SettingRefusalReason::NoStorage, .. }, message)] = &app.refused()[..] else { panic!("{:?}", app.refused()) };
        assert!(message.contains(&because) && !message.contains("administrator"), "{message}");
        assert_eq!(app.state(SETTING_COPIES.id()).in_force(), &SettingValue::Number(1));

        std::fs::create_dir(scratch.0.join("kept")).unwrap();
        app.wait("that it is open again", |app| app.state(SETTING_COPIES.id()).can_be_changed());
    }

    /// The same if it was so before the app started: here a file is where the folder should be, which stops whoever runs the tests as root too.
    #[test]
    fn a_folder_that_was_closed_from_the_start_is_named() {
        let scratch = Scratch::new();
        std::fs::write(scratch.0.join("kept"), "").unwrap();
        let app = Running::start(scratch.place(), DIGEST);
        for (setting, _) in one_of_each() {
            assert!(matches!(&app.state(setting).seen().changeable, SettingChangeable::NoStorage { because } if because.contains("kept")), "{:?}", app.state(setting));
        }
    }

    /// GLib's object for a file, with a folder of an administrator's: a property that no function of its own has.
    pub(super) fn with_locks_of(place: &GnomeSettingsPlace) -> Option<gio::SettingsBackend> {
        let (system, keyfile) = (place.system.as_ref()?, place.keyfile.as_ref()?);
        let text = |path: &PathBuf| path.to_string_lossy().into_owned();
        // Its type is known once there has been one.
        let _first = gio::functions::keyfile_settings_backend_new(&text(keyfile), "/", None);
        let class = glib::Type::from_name("GKeyfileSettingsBackend")?;
        glib::Object::builder_with_type(class).property("filename", text(keyfile)).property("root-path", "/").property("defaults-dir", text(system)).build().downcast().ok()
    }

    #[test]
    fn a_lock_is_the_administrator_s() {
        let scratch = Scratch::new();
        let system = scratch.0.join("system");
        std::fs::create_dir(&system).unwrap();
        std::fs::write(system.join("locks"), format!("/{}/copies\n", SYNTHETIC_APP.identity.id.replace('.', "/"))).unwrap();
        let app = Running::start(GnomeSettingsPlace { system: Some(system), ..scratch.place() }, DIGEST);
        assert_eq!(app.state(SETTING_COPIES.id()).seen().changeable, SettingChangeable::LockedByAdministrator);
        assert_eq!(app.state(SETTING_NOTE.id()).seen().changeable, SettingChangeable::Yes);
    }

    #[test]
    fn without_the_schema_that_belongs_to_it_the_app_remembers_nothing_and_says_what_is_missing() {
        let scratch = Scratch::new();
        let elsewhere = GnomeSettingsPlace { schemas: Some(scratch.0.join("kept")), ..scratch.place() };
        let incomplete = GnomeWording::of(&SYNTHETIC_APP).message(&PLAN.refusals.no_storage.app_is_incomplete);
        for (place, digest) in [(elsewhere, DIGEST), (scratch.place(), "fedcba9876543210")] {
            let mut app = Running::start(place, digest);
            for (setting, value) in one_of_each() {
                let SettingChangeable::NoStorage { because } = app.state(setting).seen().changeable.clone() else { panic!("{:?}", app.state(setting)) };
                assert_eq!(because, incomplete, "which file it is, is for the log");
                let before = app.state(setting);
                app.ask(setting, SettingTarget::Value(value));
                app.store.run_turn(&mut app.sink);
                assert_eq!(app.state(setting), before);
            }
            assert!(app.refused().iter().all(|(reason, _)| matches!(reason, OperationRefusalReason::Setting { because: SettingRefusalReason::NoStorage, .. })));
            assert_eq!((app.refused().len(), app.store.finish_settings()), (5, vec![]));
        }
        assert_eq!(scratch.stored(), "");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_is_said_of_a_closed_folder_takes_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let texts = GnomeNoStorageTexts { app_is_incomplete: String::new(), not_begun: String::new(), folder_is_closed: Slot::GNOME_SETTINGS_FOLDER_IS_CLOSED.text_with_all() };
        crate::wording::in_slots::assert_filled(&Slot::GNOME_SETTINGS_FOLDER_IS_CLOSED, &texts.that_it_is_closed("/etc"));
    }
}
