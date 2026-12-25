//! Spike S1 of decision 0006: is a never-dirty `NSDocument`, declared in Rust,
//! a usable file-identity shell?
//!
//! The shell binds a file to a number (standing in for the store's
//! `DocumentId`) and does nothing else: it never reads, never writes, never
//! becomes dirty. Every override logs that it ran and on which thread, and
//! then defers to AppKit. What AppKit then does on its own is the finding.
//!
//! No nib, no Swift, no Objective-C. Driven by the command file described in
//! `spike-support`; see `../README.md` for the questions and `../scripts/s1.sh`
//! for the sequence that asks them.

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("s1-document is a macOS spike; it does nothing on this platform.");
}

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::{Cell, RefCell};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    use block2::{DynBlock, RcBlock};
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject, Bool, NSObjectProtocol, Sel};
    use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSApplicationDelegate, NSApplicationTerminateReply, NSBackingStoreType, NSDocument,
        NSDocumentChangeType, NSDocumentController, NSMenu, NSMenuItem, NSSaveOperationType, NSTextField,
        NSToolbar, NSToolbarDelegate, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem,
        NSToolbarItemIdentifier, NSUserInterfaceItemIdentifier, NSWindow, NSWindowController, NSWindowDelegate,
        NSWindowStyleMask, NSImage,
    };
    use objc2_foundation::{
        NSArray, NSCocoaErrorDomain, NSCoder, NSCopying, NSDate, NSError, NSNotification, NSObject, NSPoint, NSRect, NSSize,
        NSRunLoop, NSRunLoopCommonModes, NSString, NSTimer, NSURL, ns_string,
    };
    use spike_support::{count_override, dump_override_table, log, note_override};

    /// `NSUserCancelledError` in `NSCocoaErrorDomain`. Decision 0006 D4.1: how
    /// the funnel completes an open that deliberately produced no document.
    const NS_USER_CANCELLED_ERROR: isize = 3072;

    /// Stand-in for the store's `DocumentId`: the only thing the shell holds.
    static NEXT_DOCUMENT_SERIAL: AtomicU32 = AtomicU32::new(1);

    /// Set by the `veto-close` command: `windowShouldClose:` then answers no,
    /// as D4.6 has it do while the store decides.
    static VETO_CLOSE: AtomicBool = AtomicBool::new(false);

    /// Set by the `terminate-later` command: `applicationShouldTerminate:`
    /// then answers "later", as D4.7 has it do while the store decides.
    static TERMINATE_LATER: AtomicBool = AtomicBool::new(false);

    /// What the experiment varies between launches, from the environment.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum OpenRecentMenuVariant {
        /// The File menu has an `openDocument:` item and nothing else about
        /// recents. Does AppKit add "Open Recent" by itself?
        LeftToAppKit,
        /// We add an empty "Open Recent" submenu holding only a
        /// `clearRecentDocuments:` item. Does AppKit adopt and fill it?
        SubmenuWithClearItem,
    }

    impl OpenRecentMenuVariant {
        fn from_environment() -> Self {
            match std::env::var("S1_OPEN_RECENT").as_deref() {
                Ok("clear-item") => OpenRecentMenuVariant::SubmenuWithClearItem,
                _ => OpenRecentMenuVariant::LeftToAppKit,
            }
        }
    }

    fn environment_flag(name: &str, default: bool) -> bool {
        match std::env::var(name).as_deref() {
            Ok("1") | Ok("true") | Ok("yes") => true,
            Ok("0") | Ok("false") | Ok("no") => false,
            _ => default,
        }
    }

    fn describe_url(url: Option<&NSURL>) -> String {
        match url.and_then(|url| url.path()) {
            Some(path) => path.to_string(),
            None => String::from("<nil>"),
        }
    }

    fn describe_error(error: *mut NSError) -> String {
        // SAFETY: AppKit passes either null or a live NSError.
        match unsafe { error.as_ref() } {
            Some(error) => format!("{} code {} \"{}\"", error.domain(), error.code(), error.localizedDescription()),
            None => String::from("<no error>"),
        }
    }

    fn user_cancelled_error() -> Retained<NSError> {
        // SAFETY: the domain is a valid error domain and a nil userInfo is allowed.
        unsafe { NSError::errorWithDomain_code_userInfo(NSCocoaErrorDomain, NS_USER_CANCELLED_ERROR, None) }
    }

    // ---------------------------------------------------------------------
    // The document shell
    // ---------------------------------------------------------------------

    #[derive(Debug)]
    struct SpikeDocumentIvars {
        /// Stand-in for the `DocumentId` the store would hand out.
        serial: u32,
    }

    const DOC: &str = "DiogenesSpikeDocument";

    define_class!(
        // SAFETY: NSDocument is meant to be subclassed; the overrides below
        // keep to its documented contract or defer to super.
        #[unsafe(super(NSDocument))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeDocument"]
        #[ivars = SpikeDocumentIvars]
        #[derive(Debug)]
        struct SpikeDocument;

        // Every instance override takes `this: *const Self` (decision 0006
        // D3.1): AppKit calls some of these off the main thread, and a
        // `&self` on a `MainThreadOnly` type would claim otherwise.
        impl SpikeDocument {
            // ---- constants (D2.2) ----

            #[unsafe(method(autosavesInPlace))]
            fn autosaves_in_place() -> bool {
                count_override(DOC, "+autosavesInPlace");
                environment_flag("S1_AUTOSAVES_IN_PLACE", true)
            }

            #[unsafe(method(preservesVersions))]
            fn preserves_versions() -> bool {
                count_override(DOC, "+preservesVersions");
                false
            }

            #[unsafe(method(canConcurrentlyReadDocumentsOfType:))]
            fn can_concurrently_read(_type_name: &NSString) -> bool {
                note_override(DOC, "+canConcurrentlyReadDocumentsOfType:", "-> false");
                false
            }

            #[unsafe(method(isEntireFileLoaded))]
            fn is_entire_file_loaded(_this: *const Self) -> bool {
                count_override(DOC, "-isEntireFileLoaded");
                environment_flag("S1_ENTIRE_FILE_LOADED", false)
            }

            #[unsafe(method_id(writableTypesForSaveOperation:))]
            fn writable_types_for_save_operation(this: *const Self, operation: NSSaveOperationType) -> Retained<NSArray<NSString>> {
                if environment_flag("S1_NO_WRITABLE_TYPES", true) {
                    note_override(DOC, "-writableTypesForSaveOperation:", format!("operation {} -> empty", operation.0));
                    NSArray::new()
                } else {
                    note_override(DOC, "-writableTypesForSaveOperation:", format!("operation {} -> super", operation.0));
                    unsafe { msg_send![super(&*this), writableTypesForSaveOperation: operation] }
                }
            }

            // ---- lifecycle ----

            #[unsafe(method_id(init))]
            fn init(this: Allocated<Self>) -> Option<Retained<Self>> {
                let serial = NEXT_DOCUMENT_SERIAL.fetch_add(1, Ordering::Relaxed);
                note_override(DOC, "-init", format!("serial {serial}"));
                let this = this.set_ivars(SpikeDocumentIvars { serial });
                let this: Option<Retained<Self>> = unsafe { msg_send![super(this), init] };
                if let Some(this) = &this {
                    // D2.2: no undo under write-through.
                    this.setHasUndoManager(false);
                }
                this
            }

            #[unsafe(method(readFromURL:ofType:error:))]
            fn read_from_url(this: *const Self, url: &NSURL, type_name: &NSString, _error: *mut *mut NSError) -> bool {
                // D2.3: bind and return. No bytes, no stat, no waiting.
                let serial = unsafe { &*this }.ivars().serial;
                note_override(DOC, "-readFromURL:ofType:error:", format!("serial {serial} url {} type {type_name} -> true without reading", describe_url(Some(url))));
                true
            }

            #[unsafe(method(revertToContentsOfURL:ofType:error:))]
            fn revert_to_contents(this: *const Self, url: &NSURL, type_name: &NSString, error: *mut *mut NSError) -> bool {
                note_override(DOC, "-revertToContentsOfURL:ofType:error:", describe_url(Some(url)));
                unsafe { msg_send![super(&*this), revertToContentsOfURL: url, ofType: type_name, error: error] }
            }

            #[unsafe(method(makeWindowControllers))]
            fn make_window_controllers(this: *const Self) {
                note_override(DOC, "-makeWindowControllers", "");
                let Some(mtm) = MainThreadMarker::new() else {
                    log("DIAGNOSTIC makeWindowControllers called off the main thread; no window made");
                    return;
                };
                let this = unsafe { &*this };
                let controller = SpikeWindowController::new_for_document(mtm, this.ivars().serial);
                this.addWindowController(&controller);
            }

            #[unsafe(method(close))]
            fn close(this: *const Self) {
                note_override(DOC, "-close", "");
                unsafe { msg_send![super(&*this), close] }
            }

            // ---- things that must never happen to a shell (D2.3) ----

            #[unsafe(method(writeToURL:ofType:error:))]
            fn write_to_url(_this: *const Self, url: &NSURL, _type_name: &NSString, error: *mut *mut NSError) -> bool {
                note_override(DOC, "-writeToURL:ofType:error:", format!("UNEXPECTED: AppKit asked the shell to write {}", describe_url(Some(url))));
                if !error.is_null() {
                    unsafe { *error = Retained::autorelease_ptr(user_cancelled_error()) };
                }
                false
            }

            #[unsafe(method(saveToURL:ofType:forSaveOperation:completionHandler:))]
            fn save_to_url(this: *const Self, url: &NSURL, type_name: &NSString, operation: NSSaveOperationType, handler: &DynBlock<dyn Fn(*mut NSError)>) {
                note_override(DOC, "-saveToURL:ofType:forSaveOperation:completionHandler:", format!("UNEXPECTED: save operation {} to {}", operation.0, describe_url(Some(url))));
                unsafe { msg_send![super(&*this), saveToURL: url, ofType: type_name, forSaveOperation: operation, completionHandler: handler] }
            }

            #[unsafe(method(autosaveWithImplicitCancellability:completionHandler:))]
            fn autosave(this: *const Self, implicitly_cancellable: bool, handler: &DynBlock<dyn Fn(*mut NSError)>) {
                note_override(DOC, "-autosaveWithImplicitCancellability:completionHandler:", format!("implicitly cancellable {implicitly_cancellable}"));
                unsafe { msg_send![super(&*this), autosaveWithImplicitCancellability: implicitly_cancellable, completionHandler: handler] }
            }

            #[unsafe(method(updateChangeCount:))]
            fn update_change_count(this: *const Self, change: NSDocumentChangeType) {
                note_override(DOC, "-updateChangeCount:", format!("change {}", change.0));
                unsafe { msg_send![super(&*this), updateChangeCount: change] }
            }

            #[unsafe(method(canAsynchronouslyWriteToURL:ofType:forSaveOperation:))]
            fn can_asynchronously_write(_this: *const Self, _url: &NSURL, _type_name: &NSString, _operation: NSSaveOperationType) -> bool {
                note_override(DOC, "-canAsynchronouslyWriteToURL:ofType:forSaveOperation:", "-> false");
                false
            }

            // ---- file identity: what AppKit tells us, and from where ----

            #[unsafe(method(setFileURL:))]
            fn set_file_url(this: *const Self, url: Option<&NSURL>) {
                note_override(DOC, "-setFileURL:", describe_url(url));
                unsafe { msg_send![super(&*this), setFileURL: url] }
            }

            #[unsafe(method(setFileModificationDate:))]
            fn set_file_modification_date(this: *const Self, date: Option<&NSDate>) {
                note_override(DOC, "-setFileModificationDate:", match date {
                    Some(date) => format!("{:.3}", date.timeIntervalSince1970()),
                    None => String::from("<nil>"),
                });
                unsafe { msg_send![super(&*this), setFileModificationDate: date] }
            }

            #[unsafe(method(presentedItemDidMoveToURL:))]
            fn presented_item_did_move(this: *const Self, new_url: &NSURL) {
                note_override(DOC, "-presentedItemDidMoveToURL:", format!("would post DocumentFileEvent::MovedTo({})", describe_url(Some(new_url))));
                unsafe { msg_send![super(&*this), presentedItemDidMoveToURL: new_url] }
            }

            #[unsafe(method(presentedItemDidChange))]
            fn presented_item_did_change(this: *const Self) {
                note_override(DOC, "-presentedItemDidChange", "would post DocumentFileEvent::ContentsMayHaveChanged");
                unsafe { msg_send![super(&*this), presentedItemDidChange] }
            }

            #[unsafe(method(accommodatePresentedItemDeletionWithCompletionHandler:))]
            fn accommodate_deletion(this: *const Self, handler: &DynBlock<dyn Fn(*mut NSError)>) {
                note_override(DOC, "-accommodatePresentedItemDeletionWithCompletionHandler:", "would post DocumentFileEvent::Vanished");
                unsafe { msg_send![super(&*this), accommodatePresentedItemDeletionWithCompletionHandler: handler] }
            }

            #[unsafe(method(relinquishPresentedItemToReader:))]
            fn relinquish_to_reader(this: *const Self, reader: &DynBlock<dyn Fn(*mut DynBlock<dyn Fn()>)>) {
                note_override(DOC, "-relinquishPresentedItemToReader:", "");
                unsafe { msg_send![super(&*this), relinquishPresentedItemToReader: reader] }
            }

            #[unsafe(method(relinquishPresentedItemToWriter:))]
            fn relinquish_to_writer(this: *const Self, writer: &DynBlock<dyn Fn(*mut DynBlock<dyn Fn()>)>) {
                note_override(DOC, "-relinquishPresentedItemToWriter:", "");
                unsafe { msg_send![super(&*this), relinquishPresentedItemToWriter: writer] }
            }

            #[unsafe(method(savePresentedItemChangesWithCompletionHandler:))]
            fn save_presented_item_changes(this: *const Self, handler: &DynBlock<dyn Fn(*mut NSError)>) {
                note_override(DOC, "-savePresentedItemChangesWithCompletionHandler:", "");
                unsafe { msg_send![super(&*this), savePresentedItemChangesWithCompletionHandler: handler] }
            }

            #[unsafe(method(moveToURL:completionHandler:))]
            fn move_to_url(this: *const Self, url: &NSURL, handler: Option<&DynBlock<dyn Fn(*mut NSError)>>) {
                note_override(DOC, "-moveToURL:completionHandler:", describe_url(Some(url)));
                unsafe { msg_send![super(&*this), moveToURL: url, completionHandler: handler] }
            }

            // ---- closing: who is asked, in what order (D4.6) ----

            #[unsafe(method(canCloseDocumentWithDelegate:shouldCloseSelector:contextInfo:))]
            fn can_close_document(this: *const Self, delegate: Option<&AnyObject>, should_close: Option<Sel>, context: *mut c_void) {
                note_override(DOC, "-canCloseDocumentWithDelegate:shouldCloseSelector:contextInfo:", "");
                unsafe { msg_send![super(&*this), canCloseDocumentWithDelegate: delegate, shouldCloseSelector: should_close, contextInfo: context] }
            }

            #[unsafe(method(shouldCloseWindowController:delegate:shouldCloseSelector:contextInfo:))]
            fn should_close_window_controller(this: *const Self, controller: &NSWindowController, delegate: Option<&AnyObject>, should_close: Option<Sel>, context: *mut c_void) {
                note_override(DOC, "-shouldCloseWindowController:delegate:shouldCloseSelector:contextInfo:", "");
                unsafe { msg_send![super(&*this), shouldCloseWindowController: controller, delegate: delegate, shouldCloseSelector: should_close, contextInfo: context] }
            }

            // ---- what AppKit offers by itself, and what it presents ----

            #[unsafe(method(validateUserInterfaceItem:))]
            fn validate_user_interface_item(this: *const Self, item: &AnyObject) -> bool {
                let action: Option<Sel> = unsafe { msg_send![item, action] };
                let answer: bool = unsafe { msg_send![super(&*this), validateUserInterfaceItem: item] };
                note_override(DOC, "-validateUserInterfaceItem:", format!("action {} -> AppKit says {answer}", action.map(|sel| sel.name().to_string_lossy().into_owned()).unwrap_or_else(|| String::from("<none>"))));
                answer
            }

            #[unsafe(method_id(willPresentError:))]
            fn will_present_error(this: *const Self, error: &NSError) -> Retained<NSError> {
                note_override(DOC, "-willPresentError:", format!("ERROR-PRESENTATION {}", describe_error(error as *const NSError as *mut NSError)));
                unsafe { msg_send![super(&*this), willPresentError: error] }
            }

            #[unsafe(method(checkAutosavingSafetyAndReturnError:))]
            fn check_autosaving_safety(this: *const Self, error: *mut *mut NSError) -> bool {
                note_override(DOC, "-checkAutosavingSafetyAndReturnError:", "");
                unsafe { msg_send![super(&*this), checkAutosavingSafetyAndReturnError: error] }
            }

            // ---- restoration ----

            #[unsafe(method(encodeRestorableStateWithCoder:))]
            fn encode_restorable_state(this: *const Self, coder: &NSCoder) {
                note_override(DOC, "-encodeRestorableStateWithCoder:", "");
                unsafe { msg_send![super(&*this), encodeRestorableStateWithCoder: coder] }
            }

            #[unsafe(method(restoreStateWithCoder:))]
            fn restore_state(this: *const Self, coder: &NSCoder) {
                note_override(DOC, "-restoreStateWithCoder:", "");
                unsafe { msg_send![super(&*this), restoreStateWithCoder: coder] }
            }

            #[unsafe(method(restoreDocumentWindowWithIdentifier:state:completionHandler:))]
            fn restore_document_window(this: *const Self, identifier: Option<&NSString>, state: &NSCoder, handler: &DynBlock<dyn Fn(*mut NSWindow, *mut NSError)>) {
                note_override(DOC, "-restoreDocumentWindowWithIdentifier:state:completionHandler:", format!("identifier {:?}", identifier.map(|identifier| identifier.to_string())));
                unsafe { msg_send![super(&*this), restoreDocumentWindowWithIdentifier: identifier, state: state, completionHandler: handler] }
            }
        }

        unsafe impl NSObjectProtocol for SpikeDocument {}
    );

    impl SpikeDocument {
        /// One line of everything AppKit believes about this document.
        fn log_status(&self) {
            let window_title = self
                .windowControllers()
                .firstObject()
                .and_then(|controller| controller.window())
                .map(|window| {
                    format!(
                        "title \"{}\" representedURL {} documentEdited {} restorable {} restorationClass {}",
                        window.title(),
                        describe_url(window.representedURL().as_deref()),
                        window.isDocumentEdited(),
                        window.isRestorable(),
                        unsafe { window.restorationClass() }.map(|class| class.name().to_string_lossy().into_owned()).unwrap_or_else(|| String::from("<nil>")),
                    )
                })
                .unwrap_or_else(|| String::from("<no window>"));
            log(format!(
                "status serial {} fileURL {} displayName \"{}\" fileType {} edited {} unautosaved {} locked {} viewingMode {} draft {} modDate {} :: window {}",
                self.ivars().serial,
                describe_url(self.fileURL().as_deref()),
                self.displayName(),
                self.fileType().map(|name| name.to_string()).unwrap_or_else(|| String::from("<nil>")),
                self.isDocumentEdited(),
                self.hasUnautosavedChanges(),
                self.isLocked(),
                self.isInViewingMode(),
                self.isDraft(),
                self.fileModificationDate().map(|date| format!("{:.3}", date.timeIntervalSince1970())).unwrap_or_else(|| String::from("<nil>")),
                window_title,
            ));
        }
    }

    // ---------------------------------------------------------------------
    // The window (controller, delegate, toolbar)
    // ---------------------------------------------------------------------

    #[derive(Debug)]
    struct SpikeWindowControllerIvars {
        serial: u32,
    }

    const WC: &str = "DiogenesSpikeWindowController";

    define_class!(
        // SAFETY: NSWindowController is meant to be subclassed.
        #[unsafe(super(NSWindowController))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeWindowController"]
        #[ivars = SpikeWindowControllerIvars]
        #[derive(Debug)]
        struct SpikeWindowController;

        unsafe impl NSObjectProtocol for SpikeWindowController {}

        unsafe impl NSWindowDelegate for SpikeWindowController {
            #[unsafe(method(windowShouldClose:))]
            fn window_should_close(&self, _sender: &NSWindow) -> bool {
                let veto = VETO_CLOSE.load(Ordering::Relaxed);
                note_override(WC, "-windowShouldClose:", format!("serial {} -> {}", self.ivars().serial, !veto));
                !veto
            }

            #[unsafe(method(windowWillClose:))]
            fn window_will_close(&self, _notification: &NSNotification) {
                note_override(WC, "-windowWillClose:", format!("serial {}", self.ivars().serial));
            }
        }

        unsafe impl NSToolbarDelegate for SpikeWindowController {
            #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
            fn toolbar_item(&self, _toolbar: &NSToolbar, identifier: &NSToolbarItemIdentifier, _will_insert: bool) -> Option<Retained<NSToolbarItem>> {
                let mtm = self.mtm();
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(mtm), identifier);
                let (label, symbol) = if identifier.to_string() == "extract" {
                    ("Extract", "arrow.up.bin")
                } else {
                    ("Add", "plus")
                };
                item.setLabel(&NSString::from_str(label));
                item.setImage(NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), Some(&NSString::from_str(label))).as_deref());
                Some(item)
            }

            #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
            fn toolbar_default_items(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSToolbarItemIdentifier>> {
                toolbar_item_identifiers()
            }

            #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
            fn toolbar_allowed_items(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSToolbarItemIdentifier>> {
                toolbar_item_identifiers()
            }
        }
    );

    fn toolbar_item_identifiers() -> Retained<NSArray<NSToolbarItemIdentifier>> {
        NSArray::from_retained_slice(&[
            NSString::from_str("add"),
            unsafe { NSToolbarFlexibleSpaceItemIdentifier }.copy(),
            NSString::from_str("extract"),
        ])
    }

    impl SpikeWindowController {
        fn new_for_document(mtm: MainThreadMarker, serial: u32) -> Retained<Self> {
            let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable;
            let frame = NSRect::new(NSPoint::new(120.0, 220.0), NSSize::new(560.0, 320.0));
            let window = unsafe {
                NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false)
            };
            // A window made in code is released when closed unless told otherwise;
            // the window controller owns it.
            unsafe { window.setReleasedWhenClosed(false) };

            let label = NSTextField::wrappingLabelWithString(
                &NSString::from_str(&format!(
                    "Spike S1: a never-dirty NSDocument shell.\nBound to store document #{serial}.\nThis window read nothing from the file."
                )),
                mtm,
            );
            label.setFrame(NSRect::new(NSPoint::new(20.0, 20.0), NSSize::new(520.0, 260.0)));
            if let Some(content) = window.contentView() {
                content.addSubview(&label);
            }

            let this = Self::alloc(mtm).set_ivars(SpikeWindowControllerIvars { serial });
            let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };

            let toolbar = NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("DiogenesSpikeToolbar"));
            toolbar.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*this)));
            if environment_flag("S1_TOOLBAR", true) {
                window.setToolbar(Some(&toolbar));
            }
            window.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*this)));
            this
        }
    }

    // ---------------------------------------------------------------------
    // The document controller: the one funnel (D4.1)
    // ---------------------------------------------------------------------

    const DC: &str = "DiogenesSpikeDocumentController";

    define_class!(
        // SAFETY: NSDocumentController is meant to be subclassed; the first
        // instance created becomes the shared one.
        #[unsafe(super(NSDocumentController))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeDocumentController"]
        #[derive(Debug)]
        struct SpikeDocumentController;

        impl SpikeDocumentController {
            #[unsafe(method(openDocumentWithContentsOfURL:display:completionHandler:))]
            fn open_document(this: *const Self, url: &NSURL, display: bool, handler: &DynBlock<dyn Fn(*mut NSDocument, Bool, *mut NSError)>) {
                let path = describe_url(Some(url));
                note_override(DC, "-openDocumentWithContentsOfURL:display:completionHandler:", format!("{path} display {display}"));
                if path.contains("extract-me") {
                    // D4.1: the store chose an extract disposition. A job is
                    // running; no document, no window, and no error to show.
                    log(format!("funnel: \"{path}\" has an extract disposition; completing with NSUserCancelledError and no document"));
                    let error = user_cancelled_error();
                    handler.call((std::ptr::null_mut(), Bool::NO, Retained::as_ptr(&error) as *mut NSError));
                    return;
                }
                let logging_handler = {
                    let handler = handler.copy();
                    RcBlock::new(move |document: *mut NSDocument, was_already_open: Bool, error: *mut NSError| {
                        log(format!("open completion: document {} already open {} error {}", if document.is_null() { "<nil>" } else { "present" }, was_already_open.as_bool(), describe_error(error)));
                        handler.call((document, was_already_open, error));
                    })
                };
                unsafe { msg_send![super(&*this), openDocumentWithContentsOfURL: url, display: display, completionHandler: &*logging_handler] }
            }

            #[unsafe(method(reopenDocumentForURL:withContentsOfURL:display:completionHandler:))]
            fn reopen_document(this: *const Self, url: Option<&NSURL>, contents_url: &NSURL, display: bool, handler: &DynBlock<dyn Fn(*mut NSDocument, Bool, *mut NSError)>) {
                note_override(DC, "-reopenDocumentForURL:withContentsOfURL:display:completionHandler:", format!("url {} contents {} display {display}", describe_url(url), describe_url(Some(contents_url))));
                unsafe { msg_send![super(&*this), reopenDocumentForURL: url, withContentsOfURL: contents_url, display: display, completionHandler: handler] }
            }

            #[unsafe(method(noteNewRecentDocumentURL:))]
            fn note_new_recent_document_url(this: *const Self, url: &NSURL) {
                note_override(DC, "-noteNewRecentDocumentURL:", describe_url(Some(url)));
                unsafe { msg_send![super(&*this), noteNewRecentDocumentURL: url] }
            }

            #[unsafe(method(noteNewRecentDocument:))]
            fn note_new_recent_document(this: *const Self, document: &NSDocument) {
                note_override(DC, "-noteNewRecentDocument:", describe_url(document.fileURL().as_deref()));
                unsafe { msg_send![super(&*this), noteNewRecentDocument: document] }
            }

            #[unsafe(method_id(typeForContentsOfURL:error:))]
            fn type_for_contents(this: *const Self, url: &NSURL, error: *mut *mut NSError) -> Option<Retained<NSString>> {
                let answer: Option<Retained<NSString>> = unsafe { msg_send![super(&*this), typeForContentsOfURL: url, error: error] };
                note_override(DC, "-typeForContentsOfURL:error:", format!("{} -> {}", describe_url(Some(url)), answer.as_ref().map(|name| name.to_string()).unwrap_or_else(|| String::from("<nil>"))));
                answer
            }

            #[unsafe(method(documentClassForType:))]
            fn document_class_for_type(this: *const Self, type_name: &NSString) -> Option<&'static AnyClass> {
                let answer: Option<&'static AnyClass> = unsafe { msg_send![super(&*this), documentClassForType: type_name] };
                note_override(DC, "-documentClassForType:", format!("{type_name} -> {}", answer.map(|class| class.name().to_string_lossy().into_owned()).unwrap_or_else(|| String::from("<nil>"))));
                answer
            }

            #[unsafe(method_id(willPresentError:))]
            fn will_present_error(this: *const Self, error: &NSError) -> Retained<NSError> {
                note_override(DC, "-willPresentError:", format!("ERROR-PRESENTATION {}", describe_error(error as *const NSError as *mut NSError)));
                unsafe { msg_send![super(&*this), willPresentError: error] }
            }

            #[unsafe(method(presentError:))]
            fn present_error(this: *const Self, error: &NSError) -> bool {
                note_override(DC, "-presentError:", format!("ERROR-PRESENTATION {}", describe_error(error as *const NSError as *mut NSError)));
                unsafe { msg_send![super(&*this), presentError: error] }
            }

            #[unsafe(method(restoreWindowWithIdentifier:state:completionHandler:))]
            fn restore_window(identifier: Option<&NSUserInterfaceItemIdentifier>, state: &NSCoder, handler: &DynBlock<dyn Fn(*mut NSWindow, *mut NSError)>) {
                // The header (and so objc2-app-kit) says the identifier is
                // never nil. AppKit passes nil for a window without one, and
                // a plain reference here ended the process on relaunch.
                note_override(DC, "+restoreWindowWithIdentifier:state:completionHandler:", format!("identifier {:?}", identifier.map(|identifier| identifier.to_string())));
                unsafe { msg_send![super(Self::class(), NSDocumentController::class().metaclass()), restoreWindowWithIdentifier: identifier, state: state, completionHandler: handler] }
            }
        }

        unsafe impl NSObjectProtocol for SpikeDocumentController {}
    );

    impl SpikeDocumentController {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(());
            unsafe { msg_send![super(this), init] }
        }
    }

    // ---------------------------------------------------------------------
    // The application delegate and the menus (no nib)
    // ---------------------------------------------------------------------

    #[derive(Debug, Default)]
    struct SpikeAppDelegateIvars {
        /// Kept so the "Open Recent" submenu we may have made can be inspected.
        file_menu: RefCell<Option<Retained<NSMenu>>>,
        launched: Cell<bool>,
        termination_refused: Cell<bool>,
    }

    const AD: &str = "DiogenesSpikeAppDelegate";

    define_class!(
        // SAFETY: NSObject has no subclassing requirements.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeAppDelegate"]
        #[ivars = SpikeAppDelegateIvars]
        #[derive(Debug)]
        struct SpikeAppDelegate;

        unsafe impl NSObjectProtocol for SpikeAppDelegate {}

        unsafe impl NSApplicationDelegate for SpikeAppDelegate {
            #[unsafe(method(applicationWillFinishLaunching:))]
            fn will_finish_launching(&self, _notification: &NSNotification) {
                note_override(AD, "-applicationWillFinishLaunching:", "");
                let mtm = self.mtm();
                let shared = NSDocumentController::sharedDocumentController(mtm);
                log(format!("shared document controller is a {}", shared.class().name().to_string_lossy()));
            }

            #[unsafe(method(applicationDidFinishLaunching:))]
            fn did_finish_launching(&self, _notification: &NSNotification) {
                note_override(AD, "-applicationDidFinishLaunching:", "");
                self.ivars().launched.set(true);
                let mtm = self.mtm();
                let app = NSApplication::sharedApplication(mtm);
                #[allow(deprecated)]
                app.activateIgnoringOtherApps(true);
            }

            #[unsafe(method(applicationShouldOpenUntitledFile:))]
            fn should_open_untitled_file(&self, _sender: &NSApplication) -> bool {
                note_override(AD, "-applicationShouldOpenUntitledFile:", "-> false");
                false
            }

            #[unsafe(method(applicationSupportsSecureRestorableState:))]
            fn supports_secure_restorable_state(&self, _sender: &NSApplication) -> bool {
                note_override(AD, "-applicationSupportsSecureRestorableState:", "-> true");
                true
            }

            #[unsafe(method(applicationShouldTerminate:))]
            fn should_terminate(&self, _sender: &NSApplication) -> NSApplicationTerminateReply {
                if TERMINATE_LATER.load(Ordering::Relaxed) {
                    note_override(AD, "-applicationShouldTerminate:", "-> later");
                    self.answer_termination_later();
                    NSApplicationTerminateReply::TerminateLater
                } else {
                    note_override(AD, "-applicationShouldTerminate:", "-> now");
                    NSApplicationTerminateReply::TerminateNow
                }
            }

            #[unsafe(method(applicationWillTerminate:))]
            fn will_terminate(&self, _notification: &NSNotification) {
                note_override(AD, "-applicationWillTerminate:", "");
                dump_override_table();
            }
        }
    );

    impl SpikeAppDelegate {
        /// The store's decision, arriving after a while: no the first time it
        /// is asked, yes the second.
        fn answer_termination_later(&self) {
            let mtm = self.mtm();
            let answer = self.ivars().termination_refused.replace(true);
            let block = RcBlock::new(move |_timer: std::ptr::NonNull<NSTimer>| {
                log(format!("replyToApplicationShouldTerminate: {answer}"));
                NSApplication::sharedApplication(mtm).replyToApplicationShouldTerminate(answer);
            });
            let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(1.5, false, &block) };
            unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
        }

        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(SpikeAppDelegateIvars::default());
            unsafe { msg_send![super(this), init] }
        }
    }

    fn menu_item(mtm: MainThreadMarker, title: &str, action: Option<Sel>, key: &str) -> Retained<NSMenuItem> {
        unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(title), action, &NSString::from_str(key))
        }
    }

    fn submenu(mtm: MainThreadMarker, bar: &NSMenu, title: &str) -> Retained<NSMenu> {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        let holder = menu_item(mtm, title, None, "");
        holder.setSubmenu(Some(&menu));
        bar.addItem(&holder);
        menu
    }

    /// The whole menu bar, in code. Targets are nil throughout: the responder
    /// chain finds the document, the document controller or the application.
    fn build_main_menu(mtm: MainThreadMarker, variant: OpenRecentMenuVariant) -> Retained<NSMenu> {
        let bar = NSMenu::initWithTitle(NSMenu::alloc(mtm), ns_string!("Main Menu"));

        let app_menu = submenu(mtm, &bar, "S1 Document");
        app_menu.addItem(&menu_item(mtm, "Quit S1 Document", Some(sel!(terminate:)), "q"));

        let file_menu = submenu(mtm, &bar, "File");
        file_menu.addItem(&menu_item(mtm, "Open…", Some(sel!(openDocument:)), "o"));
        match variant {
            OpenRecentMenuVariant::LeftToAppKit => {}
            OpenRecentMenuVariant::SubmenuWithClearItem => {
                let holder = menu_item(mtm, "Open Recent", None, "");
                let recent = NSMenu::initWithTitle(NSMenu::alloc(mtm), ns_string!("Open Recent"));
                recent.addItem(&menu_item(mtm, "Clear Menu", Some(sel!(clearRecentDocuments:)), ""));
                holder.setSubmenu(Some(&recent));
                file_menu.addItem(&holder);
            }
        }
        file_menu.addItem(&NSMenuItem::separatorItem(mtm));
        file_menu.addItem(&menu_item(mtm, "Close", Some(sel!(performClose:)), "w"));
        // The next five are here to see what AppKit says about them for a
        // shell declared as in D2.2. D2.3 keeps Rename and Move To and drops
        // the rest from the real menus.
        file_menu.addItem(&menu_item(mtm, "Save…", Some(sel!(saveDocument:)), "s"));
        file_menu.addItem(&menu_item(mtm, "Duplicate", Some(sel!(duplicateDocument:)), "S"));
        file_menu.addItem(&menu_item(mtm, "Rename…", Some(sel!(renameDocument:)), ""));
        file_menu.addItem(&menu_item(mtm, "Move To…", Some(sel!(moveDocument:)), ""));
        file_menu.addItem(&menu_item(mtm, "Revert To Saved", Some(sel!(revertDocumentToSaved:)), ""));

        let window_menu = submenu(mtm, &bar, "Window");
        window_menu.addItem(&menu_item(mtm, "Minimize", Some(sel!(performMiniaturize:)), "m"));
        NSApplication::sharedApplication(mtm).setWindowsMenu(Some(&window_menu));

        bar
    }

    /// Logs a menu as AppKit currently has it, after asking it to validate.
    fn log_menu(menu: &NSMenu, depth: usize) {
        menu.update();
        for item in menu.itemArray().iter() {
            let action = item.action().map(|sel| sel.name().to_string_lossy().into_owned()).unwrap_or_else(|| String::from("-"));
            log(format!(
                "menu {}{} | action {} | enabled {} | hidden {} | separator {}",
                "    ".repeat(depth),
                if item.isSeparatorItem() { String::from("--------") } else { format!("\"{}\"", item.title()) },
                action,
                item.isEnabled(),
                item.isHidden(),
                item.isSeparatorItem(),
            ));
            if let Some(child) = item.submenu() {
                log_menu(&child, depth + 1);
            }
        }
    }

    // ---------------------------------------------------------------------
    // Commands from the driving script
    // ---------------------------------------------------------------------

    fn first_document(mtm: MainThreadMarker) -> Option<Retained<SpikeDocument>> {
        let documents = NSDocumentController::sharedDocumentController(mtm).documents();
        let document = documents.firstObject()?;
        document.downcast::<SpikeDocument>().ok()
    }

    fn run_command(mtm: MainThreadMarker, command: &str) {
        let (verb, argument) = match command.split_once(' ') {
            Some((verb, argument)) => (verb, argument.trim()),
            None => (command, ""),
        };
        let controller = NSDocumentController::sharedDocumentController(mtm);
        let app = NSApplication::sharedApplication(mtm);
        match verb {
            "status" => {
                let documents = controller.documents();
                log(format!("status: {} document(s), {} window(s), app active {}", documents.count(), app.windows().count(), app.isActive()));
                for document in documents.iter() {
                    match document.downcast::<SpikeDocument>() {
                        Ok(document) => document.log_status(),
                        Err(other) => log(format!("status: a document of an unexpected class: {other:?}")),
                    }
                }
                for window in app.windows().iter() {
                    log(format!(
                        "status window \"{}\" class {} visible {} sheet {} attachedSheet {}",
                        window.title(),
                        window.class().name().to_string_lossy(),
                        window.isVisible(),
                        window.isSheet(),
                        window.attachedSheet().map(|sheet| sheet.class().name().to_string_lossy().into_owned()).unwrap_or_else(|| String::from("<none>")),
                    ));
                }
                let recents = controller.recentDocumentURLs();
                log(format!("status recentDocumentURLs: [{}]", recents.iter().map(|url| describe_url(Some(&url))).collect::<Vec<_>>().join(", ")));
            }
            "menu-dump" => {
                if let Some(menu) = app.mainMenu() {
                    log("menu-dump begin");
                    log_menu(&menu, 0);
                    log("menu-dump end");
                }
            }
            "veto-close" => {
                VETO_CLOSE.store(argument == "on", Ordering::Relaxed);
                log(format!("windowShouldClose: will now answer {}", argument != "on"));
            }
            "perform" => {
                // What choosing the menu item does: an action sent down the responder chain.
                let selector = Sel::register(&std::ffi::CString::new(argument).unwrap_or_default());
                let handled = unsafe { app.sendAction_to_from(selector, None, None) };
                log(format!("perform {argument}: handled by the responder chain: {handled}"));
            }
            "open" => {
                // D4.1's last sentence: a document the store created reaches AppKit through the same funnel.
                let url = NSURL::fileURLWithPath(&NSString::from_str(argument));
                let handler = RcBlock::new(|document: *mut NSDocument, was_already_open: Bool, error: *mut NSError| {
                    log(format!("store-initiated open completed: document {} already open {} error {}", if document.is_null() { "<nil>" } else { "present" }, was_already_open.as_bool(), describe_error(error)));
                });
                controller.openDocumentWithContentsOfURL_display_completionHandler(&url, true, &handler);
            }
            "move-to" => match first_document(mtm) {
                Some(document) => {
                    let url = NSURL::fileURLWithPath(&NSString::from_str(argument));
                    let handler = RcBlock::new(|error: *mut NSError| {
                        log(format!("moveToURL completion handler: {}", describe_error(error)));
                    });
                    log("calling -moveToURL:completionHandler: (what File > Move To… calls once a destination is chosen)");
                    document.moveToURL_completionHandler(&url, Some(&handler));
                    log("-moveToURL:completionHandler: returned to the caller");
                }
                None => log("move-to: there is no document"),
            },
            "set-mod-date" => match (first_document(mtm), argument.parse::<f64>()) {
                (Some(document), Ok(seconds)) => {
                    // D2.4: the modification time carried in a job's commit report.
                    document.setFileModificationDate(Some(&NSDate::dateWithTimeIntervalSince1970(seconds)));
                }
                _ => log("set-mod-date: needs a document and seconds since 1970"),
            },
            "terminate-later" => TERMINATE_LATER.store(argument == "on", Ordering::Relaxed),
            "note-recent" => {
                // What the realiser could do after a commit has replaced the file.
                if let Some(url) = first_document(mtm).and_then(|document| document.fileURL()) {
                    controller.noteNewRecentDocumentURL(&url);
                }
            }
            "take-mod-date-from-file" => {
                // The date a perfect commit report would carry, with nothing
                // lost on the way: read by Foundation from the file itself.
                if let Some(document) = first_document(mtm)
                    && let Some(url) = document.fileURL()
                {
                    let fresh = NSURL::fileURLWithPath(&url.path().unwrap_or_default());
                    let attributes = objc2_foundation::NSFileManager::defaultManager().attributesOfItemAtPath_error(&fresh.path().unwrap_or_default());
                    let date = attributes.ok().and_then(|attributes| attributes.objectForKey(unsafe { objc2_foundation::NSFileModificationDate })).and_then(|date| date.downcast::<NSDate>().ok());
                    document.setFileModificationDate(date.as_deref());
                }
            }
            "close-named" => {
                for document in controller.documents().iter().filter(|document| describe_url(document.fileURL().as_deref()).contains(argument)) {
                    document.close();
                }
            }
            "close-documents" => {
                for document in controller.documents().iter() {
                    document.close();
                }
            }
            "dump-overrides" => dump_override_table(),
            "quit" => app.terminate(None),
            other => log(format!("unknown command \"{other}\"")),
        }
    }

    pub fn main() {
        let mtm = MainThreadMarker::new().expect("main() runs on the main thread");
        let variant = OpenRecentMenuVariant::from_environment();
        log(format!(
            "s1-document starting: pid {} variant {variant:?} autosavesInPlace {} noWritableTypes {} args {:?}",
            std::process::id(),
            environment_flag("S1_AUTOSAVES_IN_PLACE", true),
            environment_flag("S1_NO_WRITABLE_TYPES", true),
            std::env::args().collect::<Vec<_>>(),
        ));

        // define_class! registers lazily and AppKit finds the document class by
        // the name in Info.plist, so force registration before anything else.
        // In a debug build this is also where objc2 checks every override's
        // signature against the superclass and panics on a mismatch.
        for class in [SpikeDocument::class(), SpikeDocumentController::class(), SpikeWindowController::class(), SpikeAppDelegate::class()] {
            log(format!("registered class {}", class.name().to_string_lossy()));
        }

        // The first NSDocumentController created becomes the shared one. It has
        // to exist before NSApplication looks for one.
        let controller = SpikeDocumentController::new(mtm);
        log(format!("created document controller {:?}", Retained::as_ptr(&controller)));

        let app = NSApplication::sharedApplication(mtm);
        let delegate = SpikeAppDelegate::new(mtm);
        app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));

        // The menu bar exists before -finishLaunching, which is when AppKit is
        // said to look for (or add) the Open Recent menu.
        let menu = build_main_menu(mtm, variant);
        app.setMainMenu(Some(&menu));
        *delegate.ivars().file_menu.borrow_mut() = Some(menu);

        spike_support::install_main_pump(mtm, move |command| run_command(mtm, command));

        app.run();
    }
}
