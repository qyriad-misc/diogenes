//! The app's own `KConfig`, on a thread of its own, so that nothing waits for a disk but that thread (0045 sections 3 and 4).
//!
//! `KConfig::sync` waits for a lock that another program may hold for as long as it likes, and writes. What is written here is
//! read back from the disk before anybody is told that it is there: a `KConfig` goes on saying what it was told, also when it
//! could not write it.
//!
//! Everything of Qt's in here lives on that thread and is only touched there. The one exception is `postEvent`, by which it
//! is woken.

use std::cell::RefCell;
use std::ffi::{c_int, c_void};
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use diogenes_kde_qt6c_sys as sys;

use crate::callback;
use crate::ownership::KdeQtOwned;
use crate::string::{KdeReturnedString, lent};
use crate::thread::KdeUiThread;

/// What there is of one entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KdeConfigEntry {
    /// In the person's own file, as it stands there.
    pub own: Option<String>,
    /// What would be read without that: from the files of the system, or from the entry itself if that cannot be changed.
    pub beneath: Option<String>,
    /// `isEntryImmutable`: an administrator has decided it (`[$i]`).
    pub is_immutable: bool,
}

/// Each entry that was asked for, by its key.
pub type KdeConfigEntries = Vec<(String, KdeConfigEntry)>;

/// `KConfig::sync` said no. It does not say why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KdeConfigNotWritten {
    /// The file it is about, if it has a place.
    pub file: Option<PathBuf>,
}

impl fmt::Display for KdeConfigNotWritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.file {
            Some(file) => write!(f, "KDE could not write the settings to {}", file.display()),
            None => f.write_str("KDE could not write the settings"),
        }
    }
}

impl std::error::Error for KdeConfigNotWritten {}

/// One group of entries of the component's configuration, `<component>rc`.
///
/// Dropping it leaves the thread to itself: [`finish`](Self::finish) it.
#[derive(Debug)]
pub struct KdeConfigFile {
    requests: Sender<Request>,
    waker: Arc<ThreadWaker>,
    ended: Receiver<()>,
}

type OnRead = Box<dyn FnOnce(KdeConfigEntries) + Send>;
type OnWritten = Box<dyn FnOnce(Result<(), KdeConfigNotWritten>, KdeConfigEntries) + Send>;

enum Request {
    Write { changes: Vec<(String, Option<String>)>, then: OnWritten },
    Read { then: OnRead },
    End,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Write { changes, .. } => f.debug_struct("Write").field("changes", changes).finish_non_exhaustive(),
            Self::Read { .. } => f.write_str("Read(…)"),
            Self::End => f.write_str("End"),
        }
    }
}

/// The object on the thread that is posted to, while there is one.
#[derive(Debug)]
struct ThreadWaker(Mutex<Option<ObjectOfTheThread>>);

#[derive(Debug)]
struct ObjectOfTheThread(*mut sys::QObject);

// SAFETY: another thread gives the pointer to `postEvent` and to nothing else, which is thread-safe, and does so under the lock.
// The thread takes it out under the same lock before it deletes the object.
unsafe impl Send for ObjectOfTheThread {}

impl ThreadWaker {
    fn wake(&self) {
        if let Some(ObjectOfTheThread(object)) = &*self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            // QEvent(QEvent::Type). `postEvent` takes ownership of the event.
            // SAFETY: the object is there as long as the lock is held (`ObjectOfTheThread`); the application object is never deleted.
            unsafe { sys::QCoreApplication_PostEvent(*object, sys::QEvent_New(WAKE_EVENT)) };
        }
    }
}

/// The object is ours alone (as in `waker.rs`).
const WAKE_EVENT: c_int = sys::QEVENT_TYPE_USER as c_int;

impl KdeConfigFile {
    /// Starts the thread, and waits for what the entries of `group` with these `keys` are. `changed` runs on that thread with
    /// all of them when another program has said that it changed any, and also after a write of our own.
    ///
    /// # Errors
    ///
    /// If no thread could be started.
    pub fn open(_ui: KdeUiThread, group: &str, keys: Vec<String>, changed: impl Fn(KdeConfigEntries) + Send + 'static) -> io::Result<(Self, KdeConfigEntries)> {
        let (requests, incoming) = channel();
        let (ready, is_ready) = sync_channel(1);
        let (says_that_it_ended, ended) = channel();
        let waker = Arc::new(ThreadWaker(Mutex::new(None)));
        let (group, of_the_thread) = (group.to_owned(), Arc::clone(&waker));
        std::thread::Builder::new().name("settings".to_owned()).spawn(move || {
            run(group, keys, Box::new(changed), incoming, &of_the_thread, ready);
            let _ = says_that_it_ended.send(()); // Nobody waits any more: then it does not matter.
        })?;
        let first = is_ready.recv().map_err(|_| io::Error::other("the thread that reads the settings ended at once"))?;
        Ok((Self { requests, waker, ended }, first))
    }

    /// `writeEntry(key, text, Notify)` for each, or `revertToDefault(key, Notify)` for one without a text; then `sync()`. `then`
    /// runs on the thread, with what is on the disk by then.
    pub fn write(&self, changes: Vec<(String, Option<String>)>, then: impl FnOnce(Result<(), KdeConfigNotWritten>, KdeConfigEntries) + Send + 'static) {
        self.ask(Request::Write { changes, then: Box::new(then) });
    }

    /// Reads all entries anew. `then` runs on the thread.
    pub fn read(&self, then: impl FnOnce(KdeConfigEntries) + Send + 'static) {
        self.ask(Request::Read { then: Box::new(then) });
    }

    /// Waits until everything that was asked for is done, for so long at the most. `false`: something still is not, and the
    /// thread goes on with it until the process ends.
    pub fn finish(self, within: Duration) -> bool {
        self.ask(Request::End);
        self.ended.recv_timeout(within).is_ok()
    }

    fn ask(&self, request: Request) {
        let _ = self.requests.send(request); // The thread ends only when it is told to, by `finish`.
        self.waker.wake();
    }
}

/// What the callbacks of the thread find, which get no user data.
struct ConfigThread {
    group: String,
    keys: Vec<String>,
    changed: Box<dyn Fn(KdeConfigEntries) + Send>,
    incoming: Receiver<Request>,
    watched: *mut sys::DioKdeWatchedConfig,
    event_loop: *mut sys::QEventLoop,
}

impl fmt::Debug for ConfigThread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigThread").field("group", &self.group).field("keys", &self.keys).finish_non_exhaustive()
    }
}

thread_local! {
    static CONFIG_THREAD: RefCell<Option<Rc<ConfigThread>>> = const { RefCell::new(None) };
}

/// Cloned out, so that nothing is borrowed while Qt calls back.
fn this_thread() -> Option<Rc<ConfigThread>> {
    CONFIG_THREAD.try_with(|thread| thread.borrow().clone()).ok()?
}

fn run(group: String, keys: Vec<String>, changed: Box<dyn Fn(KdeConfigEntries) + Send>, incoming: Receiver<Request>, waker: &ThreadWaker, ready: SyncSender<KdeConfigEntries>) {
    // SAFETY: there is an application object (`KdeConfigFile::open`), so Qt may be used on any thread. All three are made here, used
    // here and deleted below; the first overrides `event` with a function that captures nothing.
    let (object, watched, event_loop) = unsafe {
        let object = sys::QObject_New();
        sys::QObject_OnEvent(object, receive_event);
        (object, sys::dio_kde_watched_config_new(std::ptr::null_mut(), Some(config_changed)), sys::QEventLoop_New())
    };
    let thread = Rc::new(ConfigThread { group, keys, changed, incoming, watched, event_loop });
    CONFIG_THREAD.set(Some(Rc::clone(&thread)));
    let first = thread.read();
    *waker.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(ObjectOfTheThread(object));
    let _ = ready.send(first); // Whoever asked waits for it.

    // SAFETY: made above, on this thread.
    unsafe { sys::QEventLoop_Exec(event_loop) };

    *waker.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    CONFIG_THREAD.set(None);
    drop(thread);
    // SAFETY: as above, and none is used again: nobody posts to the object any more, and no callback finds the others.
    unsafe {
        sys::QEventLoop_Delete(event_loop);
        sys::dio_kde_watched_config_delete(watched);
        sys::QObject_Delete(object);
    }
}

impl ConfigThread {
    /// The whole configuration, with the system's files beneath the person's.
    fn config(&self) -> *mut sys::KConfig {
        // SAFETY: alive until the thread ends.
        unsafe { sys::dio_kde_watched_config_config(self.watched) }
    }

    fn group_of(&self, config: *mut sys::KConfig) -> KdeQtOwned<sys::KConfigGroup> {
        // KConfigGroup(KConfigBase* master, const QString& group)
        // SAFETY: the configuration is alive, on this thread, and starts with its KConfigBase (upcasts.rs); a new value for us to delete.
        unsafe { KdeQtOwned::from_raw(sys::KConfigGroup_New2(config.cast(), lent(&self.group))) }
    }

    /// What is on the disk, whatever this process has been told before.
    fn read(&self) -> KdeConfigEntries {
        let config = self.config();
        // SAFETY: alive, on this thread. The second is a new value for us to delete, over the same file and nothing beneath it.
        let alone: KdeQtOwned<sys::KConfig> = unsafe {
            sys::KConfig_MarkAsClean(config);
            sys::KConfig_ReparseConfiguration(config);
            let name = KdeReturnedString::from_raw(sys::KConfig_MainConfigName());
            KdeQtOwned::from_raw(sys::KConfig_New4(lent(&name.as_str()), sys::KCONFIG_OPENFLAG_SIMPLECONFIG as c_int))
        };
        let (whole, own) = (self.group_of(config), self.group_of(alone.as_ptr()));
        let text = |group: &KdeQtOwned<sys::KConfigGroup>, key: &str| {
            // SAFETY: alive, on this thread; returns a string for us to free.
            unsafe { KdeReturnedString::from_raw(sys::KConfigGroup_ReadEntry3(group.as_ptr(), lent(key), lent(""))) }.as_str().into_owned()
        };
        let read = |key: &String| {
            // SAFETY: as above.
            let (is_immutable, is_own) = unsafe { (sys::KConfigGroup_IsEntryImmutable(whole.as_ptr(), lent(key)), sys::KConfigGroup_HasKey(own.as_ptr(), lent(key))) };
            let beneath = if is_immutable {
                // SAFETY: as above.
                unsafe { sys::KConfigGroup_HasKey(whole.as_ptr(), lent(key)) }.then(|| text(&whole, key))
            } else {
                // SAFETY: as above. What it is told to read holds until it is told otherwise.
                unsafe { sys::KConfigGroup_HasDefault(whole.as_ptr(), lent(key)) }.then(|| {
                    // SAFETY: as above.
                    unsafe { sys::KConfig_SetReadDefaults(config, true) };
                    let beneath = text(&whole, key);
                    // SAFETY: as above.
                    unsafe { sys::KConfig_SetReadDefaults(config, false) };
                    beneath
                })
            };
            (key.clone(), KdeConfigEntry { own: is_own.then(|| text(&own, key)), beneath, is_immutable })
        };
        self.keys.iter().map(read).collect()
    }

    fn write(&self, changes: &[(String, Option<String>)]) -> Result<(), KdeConfigNotWritten> {
        const NOTIFY: c_int = sys::KCONFIGBASE_WRITECONFIGFLAG_NOTIFY as c_int;
        let group = self.group_of(self.config());
        for (key, text) in changes {
            // SAFETY: alive, on this thread; both strings are copied.
            unsafe {
                match text {
                    Some(text) => sys::KConfigGroup_WriteEntry34(group.as_ptr(), lent(key), lent(text), NOTIFY),
                    None => sys::KConfigGroup_RevertToDefault22(group.as_ptr(), lent(key), NOTIFY),
                }
            }
        }
        // SAFETY: as above.
        if unsafe { sys::KConfig_Sync(self.config()) } { Ok(()) } else { Err(KdeConfigNotWritten { file: self.file() }) }
    }

    /// `QStandardPaths::GenericConfigLocation`, where KConfig has it.
    fn file(&self) -> Option<PathBuf> {
        // SAFETY: returns a string for us to free.
        let name = unsafe { KdeReturnedString::from_raw(sys::KConfig_MainConfigName()) }.as_str().into_owned();
        let folder = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute()).or_else(|| Some(std::env::home_dir()?.join(".config")))?;
        Some(folder.join(name))
    }

    /// `false`: that was the last.
    fn answer(&self, request: Request) -> bool {
        match request {
            Request::Write { changes, then } => {
                let written = self.write(&changes);
                then(written, self.read());
                true
            }
            Request::Read { then } => {
                then(self.read());
                true
            }
            Request::End => false,
        }
    }
}

/// `QObject::event` of the thread's object.
unsafe extern "C" fn receive_event(object: *mut sys::QObject, event: *mut sys::QEvent) -> bool {
    callback::finish_or_abort(
        || "QObject::event of the thread of the settings, called by Qt".to_owned(),
        || {
            // SAFETY: Qt passes a live event and the object it is for.
            if unsafe { sys::QEvent_Type(event) } != WAKE_EVENT {
                // SAFETY: as above; this is what `event` does when not overridden.
                return unsafe { sys::QObject_SuperEvent(object, event) };
            }
            if let Some(thread) = this_thread() {
                while let Ok(request) = thread.incoming.try_recv() {
                    if !thread.answer(request) {
                        // SAFETY: alive until it has returned, on this thread.
                        unsafe { sys::QEventLoop_Quit(thread.event_loop) };
                        break;
                    }
                }
            }
            true
        },
    )
}

/// Slot of `KConfigWatcher::configChanged`, on the thread.
unsafe extern "C" fn config_changed(_user: *mut c_void) {
    callback::finish_or_abort(
        || "the slot of KConfigWatcher::configChanged, called by Qt".to_owned(),
        || {
            if let Some(thread) = this_thread() {
                (thread.changed)(thread.read());
            }
        },
    );
}
