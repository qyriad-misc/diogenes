//! What the rulings promise of these types, where a test can hold them to it.

use std::path::Path;

use diogenes_archive_model::BackendRulePlatform;
use diogenes_store::{
    AppState, CollectionSnapshot, CollectionTransition, DocumentPublication, Effect, EntryTable, Message, PendingOutcome, SelectionRef,
    Store, StoreHandle, StoreInbox, StoreInput, StoreJobObserver, backend::backend_rule_platform,
};
use diogenes_ui_model::Platform;

const fn send_and_sync<T: Send + Sync>() {}
const fn send<T: Send>() {}

// Workers and automation threads hold these. (`PendingOutcome`: 0010.)
const _: () = send_and_sync::<StoreInbox>();
const _: () = send_and_sync::<PendingOutcome>();
const _: () = send_and_sync::<CollectionSnapshot>();
const _: () = send_and_sync::<EntryTable>();
const _: () = send_and_sync::<DocumentPublication>();
const _: () = send_and_sync::<SelectionRef>();
const _: () = send_and_sync::<StoreJobObserver>();
const _: () = send::<Message>();
const _: () = send::<Effect>();
const _: () = send::<StoreInput>();
const _: () = send::<CollectionTransition>();
// The door 0003 leaves open: the writer could move off the UI thread.
const _: () = send::<Box<AppState>>();

/// Compiles only if `$type` is not `Send`: if it is, both implementations fit
/// and the compiler cannot choose. (A compile-fail fixture would print the
/// standard library's source beside its message on some hosts and not others.)
macro_rules! assert_not_send {
    ($type:ty) => {
        const _: fn() = || {
            trait AmbiguousIfSend<Marker> {
                fn choose() {}
            }
            impl<T: ?Sized> AmbiguousIfSend<()> for T {}
            #[derive(Debug)]
            struct ItIsSend;
            impl<T: ?Sized + Send> AmbiguousIfSend<ItIsSend> for T {}
            <$type as AmbiguousIfSend<_>>::choose()
        };
    };
}

// Confined to the UI thread (0003 D1.1, D4).
assert_not_send!(Store);
assert_not_send!(StoreHandle);

/// `update` has no clock (0003 D1.2). The turn has one, and so have the derivation
/// threads, for the listing cadence; each is one file, and `update` calls neither. The
/// third is the scale session, a test, which checks another clock against it.
#[test]
fn only_the_turn_and_the_derivation_threads_read_a_clock() {
    let mut readers = Vec::new();
    look_for_clocks(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut readers);
    readers.sort_unstable();
    assert_eq!(readers, ["scale.rs", "store.rs", "worker.rs"]);
}

fn look_for_clocks(directory: &Path, readers: &mut Vec<String>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            look_for_clocks(&path, readers);
        } else {
            let source = std::fs::read_to_string(&path).unwrap();
            if ["Instant", "SystemTime"].iter().any(|clock| source.contains(clock)) {
                readers.push(path.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
    }
}

#[test]
fn a_platform_is_the_same_platform_to_a_backend_rule() {
    let converted: Vec<_> = Platform::ALL.iter().copied().map(backend_rule_platform).collect();
    let expected = [BackendRulePlatform::Macos, BackendRulePlatform::Windows, BackendRulePlatform::Kde, BackendRulePlatform::Gnome];
    assert_eq!(converted, expected);
}
