//! Spike S2 of decision 0006: can Cocoa Scripting be driven from classes
//! declared in Rust with `define_class!`, plus an sdef?
//!
//! The shape is D5's: the scripting `document` is our own class (not
//! `NSDocument`), the application's `documents` come from the app delegate,
//! scripting objects are thin references that read through to a store, and
//! one `NSScriptCommand` subclass serves every verb.
//!
//! The "store" here is a fixed table: two documents, one with five entries
//! and one with a hundred thousand, so that a `whose` query can be timed.
//!
//! No nib, no Swift, no Objective-C. See `../README.md` and `../scripts/s2.sh`.

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("s2-scripting is a macOS spike; it does nothing on this platform.");
}

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::sync::OnceLock;

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObjectProtocol};
    use objc2::{AnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSApplicationTerminateReply};
    use objc2_foundation::{
        NSAppleEventDescriptor, NSAppleScript, NSArray, NSDictionary, NSNotification, NSNumber, NSObject, NSRunLoop, NSRunLoopCommonModes,
        NSScriptClassDescription, NSScriptCommand, NSScriptObjectSpecifier, NSString, NSTimer, NSUniqueIDSpecifier,
        ns_string,
    };
    use spike_support::{count_override, dump_override_table, log, note_override};

    // ---------------------------------------------------------------------
    // The stand-in store
    // ---------------------------------------------------------------------

    /// Stand-in for the store's `DocumentId`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct SpikeDocumentId(u32);

    /// Stand-in for the store's `EntryId`: an index into the document's entries.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct SpikeEntryId(u32);

    #[derive(Debug)]
    struct SpikeStoreEntry {
        name: String,
        size: i64,
    }

    #[derive(Debug)]
    struct SpikeStoreDocument {
        id: SpikeDocumentId,
        name: String,
        entries: Vec<SpikeStoreEntry>,
    }

    #[derive(Debug)]
    struct SpikeStore {
        documents: Vec<SpikeStoreDocument>,
    }

    impl SpikeStore {
        fn fixed() -> Self {
            let small = SpikeStoreDocument {
                id: SpikeDocumentId(1),
                name: String::from("photos.zip"),
                entries: [("readme.txt", 120), ("a.raw", 25_000_000), ("b.raw", 31_000_000), ("thumbs/a.jpg", 48_000), ("c.raw", 900)]
                    .into_iter()
                    .map(|(name, size)| SpikeStoreEntry { name: name.to_owned(), size })
                    .collect(),
            };
            let big = SpikeStoreDocument {
                id: SpikeDocumentId(2),
                name: String::from("big.zip"),
                entries: (0..100_000)
                    .map(|index| SpikeStoreEntry {
                        name: format!("dir{:03}/file{index:06}.{}", index % 500, if index % 10 == 0 { "raw" } else { "txt" }),
                        size: i64::from(index) * 7,
                    })
                    .collect(),
            };
            SpikeStore { documents: vec![small, big] }
        }

        fn document(&self, id: SpikeDocumentId) -> Option<&SpikeStoreDocument> {
            self.documents.iter().find(|document| document.id == id)
        }

        fn entry(&self, document: SpikeDocumentId, entry: SpikeEntryId) -> Option<&SpikeStoreEntry> {
            self.document(document)?.entries.get(entry.0 as usize)
        }
    }

    fn store() -> &'static SpikeStore {
        static STORE: OnceLock<SpikeStore> = OnceLock::new();
        STORE.get_or_init(SpikeStore::fixed)
    }

    // ---------------------------------------------------------------------
    // Scripting objects: thin references (D5.2)
    // ---------------------------------------------------------------------

    /// How `entries` is served, varied between launches with `S2_ENTRIES`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum EntriesVariant {
        /// Fresh wrappers on every call: no state in the scripting layer.
        MadePerCall,
        /// The array is made once and kept.
        Cached,
    }

    impl EntriesVariant {
        fn from_environment() -> Self {
            match std::env::var("S2_ENTRIES").as_deref() {
                Ok("cached") => EntriesVariant::Cached,
                _ => EntriesVariant::MadePerCall,
            }
        }
    }

    thread_local! {
        static ENTRY_WRAPPERS: RefCell<BTreeMap<u32, Retained<NSArray<SpikeScriptEntry>>>> = const { RefCell::new(BTreeMap::new()) };
    }

    #[derive(Debug)]
    struct SpikeScriptDocumentIvars {
        document: SpikeDocumentId,
    }

    const SD: &str = "DiogenesSpikeScriptDocument";

    define_class!(
        // SAFETY: NSObject has no subclassing requirements. Not main-thread-only
        // by type; Cocoa Scripting calls it on the main thread (logged).
        #[unsafe(super(NSObject))]
        #[name = "DiogenesSpikeScriptDocument"]
        #[ivars = SpikeScriptDocumentIvars]
        #[derive(Debug)]
        struct SpikeScriptDocument;

        unsafe impl NSObjectProtocol for SpikeScriptDocument {}

        // KVC accessors: Cocoa Scripting finds these by selector name, from
        // the keys the sdef states.
        impl SpikeScriptDocument {
            #[unsafe(method_id(name))]
            fn name(&self) -> Retained<NSString> {
                count_override(SD, "-name");
                NSString::from_str(&self.store_name())
            }

            #[unsafe(method_id(uniqueID))]
            fn unique_id(&self) -> Retained<NSString> {
                count_override(SD, "-uniqueID");
                NSString::from_str(&format!("doc-{}", self.ivars().document.0))
            }

            /// A scalar on purpose: does KVC box an `NSInteger` returned by a
            /// `define_class!` method the way it does for a compiled one?
            #[unsafe(method(entryCount))]
            fn entry_count(&self) -> isize {
                count_override(SD, "-entryCount");
                self.store_entry_count() as isize
            }

            #[unsafe(method_id(entries))]
            fn entries(&self) -> Retained<NSArray<SpikeScriptEntry>> {
                let document = self.ivars().document;
                let count = store().document(document).map(|document| document.entries.len()).unwrap_or(0);
                count_override(SD, "-entries");
                let make = || {
                    log(format!("-entries: document {} -> {count} wrappers made", document.0));
                    let wrappers: Vec<Retained<SpikeScriptEntry>> = (0..count as u32).map(|index| SpikeScriptEntry::new(document, SpikeEntryId(index))).collect();
                    NSArray::from_retained_slice(&wrappers)
                };
                match EntriesVariant::from_environment() {
                    EntriesVariant::MadePerCall => make(),
                    EntriesVariant::Cached => ENTRY_WRAPPERS.with_borrow_mut(|cache| cache.entry(document.0).or_insert_with(make).clone()),
                }
            }

            // The indexed accessors of key-value coding, and the scripting
            // one. In the first recorded run only `-entries` existed and
            // Cocoa Scripting called it once per element of a `whose`.
            #[unsafe(method(countOfEntries))]
            fn count_of_entries(&self) -> usize {
                count_override(SD, "-countOfEntries");
                self.store_entry_count()
            }

            #[unsafe(method_id(objectInEntriesAtIndex:))]
            fn object_in_entries_at_index(&self, index: usize) -> Retained<SpikeScriptEntry> {
                count_override(SD, "-objectInEntriesAtIndex:");
                SpikeScriptEntry::new(self.ivars().document, SpikeEntryId(index as u32))
            }

            #[unsafe(method_id(valueInEntriesAtIndex:))]
            fn value_in_entries_at_index(&self, index: usize) -> Option<Retained<SpikeScriptEntry>> {
                count_override(SD, "-valueInEntriesAtIndex:");
                (index < self.store_entry_count()).then(|| SpikeScriptEntry::new(self.ivars().document, SpikeEntryId(index as u32)))
            }

            /// Where every `responds-to` of the sdef points: the one door
            /// for a verb aimed at a document.
            #[unsafe(method_id(handleSpikeScriptCommand:))]
            fn handle_script_command(&self, command: &SpikeScriptCommand) -> Option<Retained<AnyObject>> {
                note_override(SD, "-handleSpikeScriptCommand:", "");
                command.dispatch("responds-to method on the document")
            }

            /// Cocoa Scripting's optional fast path for `entry id "…"`.
            #[unsafe(method_id(valueInEntriesWithUniqueID:))]
            fn value_in_entries_with_unique_id(&self, unique_id: &NSString) -> Option<Retained<SpikeScriptEntry>> {
                note_override(SD, "-valueInEntriesWithUniqueID:", unique_id.to_string());
                self.entry_with_unique_id(&unique_id.to_string())
            }

            #[unsafe(method_id(objectSpecifier))]
            fn object_specifier(&self) -> Option<Retained<NSScriptObjectSpecifier>> {
                count_override(SD, "-objectSpecifier");
                document_specifier(self.ivars().document)
            }
        }
    );

    // A `define_class!` method body is rewritten by the macro: it cannot use
    // `?` or `return None`, and it cannot be called as a Rust method. So the
    // logic lives here and the Objective-C methods above only forward.
    impl SpikeScriptDocument {
        fn store_name(&self) -> String {
            store().document(self.ivars().document).map(|document| document.name.clone()).unwrap_or_else(|| String::from("<gone>"))
        }

        fn store_entry_count(&self) -> usize {
            store().document(self.ivars().document).map(|document| document.entries.len()).unwrap_or(0)
        }

        fn entry_with_unique_id(&self, unique_id: &str) -> Option<Retained<SpikeScriptEntry>> {
            let document = self.ivars().document;
            let index: u32 = unique_id.strip_prefix("e-")?.parse().ok()?;
            store().entry(document, SpikeEntryId(index))?;
            Some(SpikeScriptEntry::new(document, SpikeEntryId(index)))
        }

        fn new(document: SpikeDocumentId) -> Retained<Self> {
            let this = Self::alloc().set_ivars(SpikeScriptDocumentIvars { document });
            unsafe { msg_send![super(this), init] }
        }
    }

    fn document_specifier(document: SpikeDocumentId) -> Option<Retained<NSScriptObjectSpecifier>> {
        // The container is the application: a nil container specifier, and the
        // application's class description.
        let Some(application_description) = (unsafe { NSScriptClassDescription::classDescriptionForClass(NSApplication::class()) }) else {
            log("DIAGNOSTIC no script class description for NSApplication: is the sdef loaded?");
            return None;
        };
        let unique_id = NSString::from_str(&format!("doc-{}", document.0));
        let specifier = unsafe {
            NSUniqueIDSpecifier::initWithContainerClassDescription_containerSpecifier_key_uniqueID(
                NSUniqueIDSpecifier::alloc(),
                &application_description,
                None,
                ns_string!("scriptDocuments"),
                &unique_id,
            )
        };
        Some(Retained::into_super(specifier))
    }

    #[derive(Debug)]
    struct SpikeScriptEntryIvars {
        document: SpikeDocumentId,
        entry: SpikeEntryId,
    }

    const SE: &str = "DiogenesSpikeScriptEntry";

    define_class!(
        // SAFETY: NSObject has no subclassing requirements.
        #[unsafe(super(NSObject))]
        #[name = "DiogenesSpikeScriptEntry"]
        #[ivars = SpikeScriptEntryIvars]
        #[derive(Debug)]
        struct SpikeScriptEntry;

        unsafe impl NSObjectProtocol for SpikeScriptEntry {}

        impl SpikeScriptEntry {
            #[unsafe(method_id(name))]
            fn name(&self) -> Retained<NSString> {
                count_override(SE, "-name");
                let ivars = self.ivars();
                NSString::from_str(store().entry(ivars.document, ivars.entry).map(|entry| entry.name.as_str()).unwrap_or("<gone>"))
            }

            #[unsafe(method_id(uniqueID))]
            fn unique_id(&self) -> Retained<NSString> {
                count_override(SE, "-uniqueID");
                NSString::from_str(&format!("e-{}", self.ivars().entry.0))
            }

            /// A scalar on purpose, as `entryCount` above.
            #[unsafe(method(size))]
            fn size(&self) -> i64 {
                count_override(SE, "-size");
                let ivars = self.ivars();
                store().entry(ivars.document, ivars.entry).map(|entry| entry.size).unwrap_or(0)
            }

            #[unsafe(method_id(objectSpecifier))]
            fn object_specifier(&self) -> Option<Retained<NSScriptObjectSpecifier>> {
                count_override(SE, "-objectSpecifier");
                self.specifier()
            }
        }
    );

    impl SpikeScriptEntry {
        fn specifier(&self) -> Option<Retained<NSScriptObjectSpecifier>> {
            let ivars = self.ivars();
            let container = document_specifier(ivars.document)?;
            let Some(document_description) = (unsafe { NSScriptClassDescription::classDescriptionForClass(SpikeScriptDocument::class()) }) else {
                log("DIAGNOSTIC no script class description for DiogenesSpikeScriptDocument: does the sdef name it?");
                return None;
            };
            let unique_id = NSString::from_str(&format!("e-{}", ivars.entry.0));
            let specifier = unsafe {
                NSUniqueIDSpecifier::initWithContainerClassDescription_containerSpecifier_key_uniqueID(
                    NSUniqueIDSpecifier::alloc(),
                    &document_description,
                    Some(&container),
                    ns_string!("entries"),
                    &unique_id,
                )
            };
            Some(Retained::into_super(specifier))
        }

        fn new(document: SpikeDocumentId, entry: SpikeEntryId) -> Retained<Self> {
            let this = Self::alloc().set_ivars(SpikeScriptEntryIvars { document, entry });
            unsafe { msg_send![super(this), init] }
        }
    }

    // ---------------------------------------------------------------------
    // One command class for every verb (D5.3)
    // ---------------------------------------------------------------------

    const SC: &str = "DiogenesSpikeScriptCommand";

    define_class!(
        // SAFETY: NSScriptCommand is meant to be subclassed; only
        // performDefaultImplementation is overridden.
        #[unsafe(super(NSScriptCommand))]
        #[name = "DiogenesSpikeScriptCommand"]
        #[derive(Debug)]
        struct SpikeScriptCommand;

        unsafe impl NSObjectProtocol for SpikeScriptCommand {}

        impl SpikeScriptCommand {
            #[unsafe(method_id(performDefaultImplementation))]
            fn perform_default_implementation(&self) -> Option<Retained<AnyObject>> {
                note_override(SC, "-performDefaultImplementation", "");
                self.dispatch("performDefaultImplementation")
            }

            /// The timer of `test archive` lands here, standing in for a `JobEnd`.
            #[unsafe(method(spikeJobEnded:))]
            fn spike_job_ended(&self, result: &NSString) {
                log(format!("job ended; resuming the suspended command with \"{result}\""));
                unsafe { self.resumeExecutionWithResult(Some(result)) };
            }
        }
    );

    impl SpikeScriptCommand {
        /// Every verb, however Cocoa Scripting delivered it.
        fn dispatch(&self, route: &str) -> Option<Retained<AnyObject>> {
            let verb = self.commandDescription().commandName().to_string();
            log(format!(
                "verb \"{verb}\" through {route}: directParameter {:?} receiversSpecifier {:?} evaluatedReceivers {:?} evaluatedArguments {:?}",
                self.directParameter(),
                self.receiversSpecifier(),
                self.evaluatedReceivers(),
                self.evaluatedArguments(),
            ));
            match verb.as_str() {
                "test archive" => self.test_archive(),
                "count matching" => self.count_matching(),
                "fail deliberately" => {
                    // What a refused store request looks like to a script.
                    self.setScriptErrorNumber(-10_000);
                    self.setScriptErrorString(Some(ns_string!("The archive could not be tested because this verb fails on purpose. Nothing was changed.")));
                    None
                }
                probe if probe.starts_with("probe ") => {
                    let target = self.target_document().map(|document| document.store_name());
                    Some(Retained::into_super(Retained::into_super(NSString::from_str(&format!("reached through {route}, target {target:?}")))))
                }
                other => {
                    self.setScriptErrorNumber(-1708);
                    self.setScriptErrorString(Some(&NSString::from_str(&format!("The spike has no implementation for the verb \"{other}\"."))));
                    None
                }
            }
        }

        /// The document a verb was aimed at, however Cocoa Scripting chose to hand it over.
        fn target_document(&self) -> Option<Retained<SpikeScriptDocument>> {
            let candidates = [
                self.evaluatedReceivers(),
                self.evaluatedArguments().and_then(|arguments| arguments.objectForKey(ns_string!(""))),
                self.evaluatedArguments().and_then(|arguments| arguments.objectForKey(ns_string!("document"))),
            ];
            for candidate in candidates.into_iter().flatten() {
                if let Ok(document) = candidate.downcast::<SpikeScriptDocument>() {
                    return Some(document);
                }
            }
            None
        }

        /// A verb that starts a job and answers when it ends (D5.3, 0003 D8.3).
        fn test_archive(&self) -> Option<Retained<AnyObject>> {
            let Some(document) = self.target_document() else {
                self.setScriptErrorNumber(-1728);
                self.setScriptErrorString(Some(ns_string!("\"test archive\" needs a document, and the object it was given is not one.")));
                return None;
            };
            let name = document.store_name();
            let count = document.store_entry_count();
            self.suspendExecution();
            log("command suspended; a job would now be running");
            let result = NSString::from_str(&format!("{name}: {count} entries tested, 0 damaged"));
            let command: Retained<Self> = unsafe { Retained::retain(self as *const Self as *mut Self) }.expect("self is not null");
            let block = RcBlock::new(move |_timer: std::ptr::NonNull<NSTimer>| {
                let _: () = unsafe { msg_send![&*command, spikeJobEnded: &*result] };
            });
            let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(0.4, false, &block) };
            unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
            None
        }

        /// A verb with a named parameter, answered at once with a number.
        fn count_matching(&self) -> Option<Retained<AnyObject>> {
            let Some(document) = self.target_document() else {
                self.setScriptErrorNumber(-1728);
                self.setScriptErrorString(Some(ns_string!("\"count matching\" needs a document, and the object it was given is not one.")));
                return None;
            };
            let suffix = self
                .evaluatedArguments()
                .and_then(|arguments| arguments.objectForKey(ns_string!("suffix")))
                .and_then(|value| value.downcast::<NSString>().ok())
                .map(|suffix| suffix.to_string());
            let Some(suffix) = suffix else {
                self.setScriptErrorNumber(-1701);
                self.setScriptErrorString(Some(ns_string!("\"count matching\" needs a \"suffix\" text parameter.")));
                return None;
            };
            let count = store()
                .document(document.ivars().document)
                .map(|document| document.entries.iter().filter(|entry| entry.name.ends_with(&suffix)).count())
                .unwrap_or(0);
            Some(Retained::into_super(Retained::into_super(Retained::into_super(NSNumber::new_isize(count as isize)))))
        }
    }

    // ---------------------------------------------------------------------
    // The application delegate serves `documents` from the store (D5.2)
    // ---------------------------------------------------------------------

    const AD: &str = "DiogenesSpikeScriptAppDelegate";

    define_class!(
        // SAFETY: NSObject has no subclassing requirements.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeScriptAppDelegate"]
        #[derive(Debug)]
        struct SpikeScriptAppDelegate;

        unsafe impl NSObjectProtocol for SpikeScriptAppDelegate {}

        unsafe impl NSApplicationDelegate for SpikeScriptAppDelegate {
            #[unsafe(method(applicationDidFinishLaunching:))]
            fn did_finish_launching(&self, _notification: &NSNotification) {
                note_override(AD, "-applicationDidFinishLaunching:", "");
            }

            #[unsafe(method(application:delegateHandlesKey:))]
            fn delegate_handles_key(&self, _sender: &NSApplication, key: &NSString) -> bool {
                let handles = key.to_string() == "scriptDocuments";
                note_override(AD, "-application:delegateHandlesKey:", format!("{key} -> {handles}"));
                handles
            }

            #[unsafe(method(applicationShouldTerminate:))]
            fn should_terminate(&self, _sender: &NSApplication) -> NSApplicationTerminateReply {
                note_override(AD, "-applicationShouldTerminate:", "-> now");
                NSApplicationTerminateReply::TerminateNow
            }

            #[unsafe(method(applicationWillTerminate:))]
            fn will_terminate(&self, _notification: &NSNotification) {
                dump_override_table();
            }
        }

        impl SpikeScriptAppDelegate {
            #[unsafe(method_id(scriptDocuments))]
            fn script_documents(&self) -> Retained<NSArray<SpikeScriptDocument>> {
                note_override(AD, "-scriptDocuments", "");
                let wrappers: Vec<Retained<SpikeScriptDocument>> = store().documents.iter().map(|document| SpikeScriptDocument::new(document.id)).collect();
                NSArray::from_retained_slice(&wrappers)
            }
        }
    );

    impl SpikeScriptAppDelegate {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(());
            unsafe { msg_send![super(this), init] }
        }
    }

    // ---------------------------------------------------------------------
    // Commands from the driving script
    // ---------------------------------------------------------------------

    /// Runs an AppleScript inside this process. Events an app sends to itself
    /// need no Automation consent, which is one of the ways the ruling
    /// proposes to test scripting where consent cannot be given.
    fn run_script_in_process(path: &str) {
        let source = match std::fs::read_to_string(path) {
            Ok(source) => source,
            Err(error) => {
                log(format!("in-process script: cannot read \"{path}\": {error}"));
                return;
            }
        };
        let Some(script) = NSAppleScript::initWithSource(NSAppleScript::alloc(), &NSString::from_str(&source)) else {
            log("in-process script: NSAppleScript refused the source");
            return;
        };
        let mut error_info: Option<Retained<NSDictionary<NSString, AnyObject>>> = None;
        let started = std::time::Instant::now();
        // Not `NSAppleScript::executeAndReturnError`: Apple's header, and so
        // objc2-foundation 0.3.2, calls the result nonnull, but it is nil
        // when the script fails and the generated method then panics.
        let result: Option<Retained<NSAppleEventDescriptor>> = unsafe { msg_send![&*script, executeAndReturnError: &mut error_info] };
        let elapsed = started.elapsed();
        let output = match &error_info {
            Some(info) => format!("ERROR {info:?}"),
            None => format!("OK {}", result.as_ref().and_then(|result| result.stringValue()).map(|text| text.to_string()).unwrap_or_else(|| format!("{result:?}"))),
        };
        log(format!("in-process script \"{path}\" took {} ms: {output}", elapsed.as_millis()));
        let _ = std::fs::write(format!("{path}.result"), format!("{output}\n"));
    }

    fn run_command(mtm: MainThreadMarker, command: &str) {
        let (verb, argument) = match command.split_once(' ') {
            Some((verb, argument)) => (verb, argument.trim()),
            None => (command, ""),
        };
        match verb {
            "run-script" => run_script_in_process(argument),
            "dump-overrides" => dump_override_table(),
            "quit" => NSApplication::sharedApplication(mtm).terminate(None),
            other => log(format!("unknown command \"{other}\"")),
        }
    }

    pub fn main() {
        let mtm = MainThreadMarker::new().expect("main() runs on the main thread");
        log(format!("s2-scripting starting: pid {}", std::process::id()));

        // The sdef names these classes; Cocoa Scripting looks them up by name
        // when the first event arrives, so they must be registered by then.
        for class in [SpikeScriptDocument::class(), SpikeScriptEntry::class(), SpikeScriptCommand::class(), SpikeScriptAppDelegate::class()] {
            log(format!("registered class {}", class.name().to_string_lossy()));
        }
        log(format!("store has {} documents", store().documents.len()));

        let app = NSApplication::sharedApplication(mtm);
        let delegate = SpikeScriptAppDelegate::new(mtm);
        app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));

        spike_support::install_main_pump(mtm, move |command| run_command(mtm, command));

        app.run();
    }
}
