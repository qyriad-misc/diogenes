//! Spike S3 of decision 0006: is an App Intents action discoverable when it
//! lives in a Swift static library, built outside Xcode's build system, that
//! is linked into a Rust executable?
//!
//! This is the Rust half: a minimal AppKit app that exports the C entry point
//! the Swift runtime calls. The Swift half is in `../swift/`. How the two are
//! built and joined is in `../../scripts/build-s3.sh`.

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("s3-intents is a macOS spike; it does nothing on this platform.");
}

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;

    use objc2::rc::Retained;
    use objc2::runtime::NSObjectProtocol;
    use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSBackingStoreType, NSTextField, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSNotification, NSObject, NSPoint, NSRect, NSSize, NSString};
    use spike_support::{log, note_override};

    /// Whether this build carries the Shortcuts capability (D6.4: absent is
    /// allowed, and loud).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ShortcutsSupport {
        Built,
        NotBuilt { reason: &'static str },
    }

    const SHORTCUTS_SUPPORT: ShortcutsSupport = if cfg!(spike_intents_linked) {
        ShortcutsSupport::Built
    } else {
        ShortcutsSupport::NotBuilt { reason: "S3_SWIFT_LIB_DIR was not set when this binary was built, so no Swift App Intents library was linked" }
    };

    // ---------------------------------------------------------------------
    // The C ABI the Swift runtime calls (a reduced D6.3)
    // ---------------------------------------------------------------------

    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct DiogenesSpikeBytes {
        pub ptr: *const u8,
        pub len: usize,
    }

    impl DiogenesSpikeBytes {
        fn of(bytes: &[u8]) -> Self {
            DiogenesSpikeBytes { ptr: bytes.as_ptr(), len: bytes.len() }
        }

        /// # Safety
        /// `ptr` must point to `len` readable bytes, or `len` must be zero.
        unsafe fn to_vec(self) -> Vec<u8> {
            if self.ptr.is_null() || self.len == 0 {
                Vec::new()
            } else {
                unsafe { std::slice::from_raw_parts(self.ptr, self.len) }.to_vec()
            }
        }
    }

    #[repr(u32)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DiogenesSpikeIntentStatus {
        Completed = 0,
        #[allow(dead_code)]
        Failed = 1,
        #[allow(dead_code)]
        Cancelled = 2,
        UnknownVerb = 3,
        #[allow(dead_code)]
        BadArguments = 4,
    }

    pub type DiogenesSpikeIntentCompleted =
        unsafe extern "C" fn(context: *mut c_void, status: DiogenesSpikeIntentStatus, result: DiogenesSpikeBytes, message: DiogenesSpikeBytes);

    /// The context pointer belongs to the Swift caller and is only ever handed back.
    #[derive(Debug)]
    struct CallerContext(*mut c_void);
    // SAFETY: the pointer is opaque to Rust and the ABI lets `completed` be
    // called from any thread.
    unsafe impl Send for CallerContext {}

    /// Callable from any thread. Returns without blocking. Calls `completed`
    /// exactly once, from another thread.
    ///
    /// # Safety
    /// `verb` and `argument` must each point to `len` readable bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn diogenes_spike_intents_invoke(
        verb: DiogenesSpikeBytes,
        argument: DiogenesSpikeBytes,
        context: *mut c_void,
        completed: DiogenesSpikeIntentCompleted,
    ) {
        let verb = String::from_utf8_lossy(&unsafe { verb.to_vec() }).into_owned();
        let argument = unsafe { argument.to_vec() };
        log(format!("INTENT-INVOKED verb \"{verb}\" argument {:?}", String::from_utf8_lossy(&argument)));
        let context = CallerContext(context);
        std::thread::spawn(move || {
            let context = context;
            // Stands in for a job: the answer arrives later, from elsewhere.
            std::thread::sleep(std::time::Duration::from_millis(200));
            let (status, result, message) = match verb.as_str() {
                "ping" => (DiogenesSpikeIntentStatus::Completed, format!("pong from Rust, pid {}", std::process::id()), String::new()),
                "count-entries" => {
                    let path = String::from_utf8_lossy(&argument).into_owned();
                    let size = std::fs::metadata(&path).map(|metadata| metadata.len().to_string()).unwrap_or_else(|error| format!("unreadable ({error})"));
                    (DiogenesSpikeIntentStatus::Completed, format!("Rust was handed \"{path}\", size {size} bytes"), String::new())
                }
                other => (DiogenesSpikeIntentStatus::UnknownVerb, String::new(), format!("This build of the Diogenes spike does not know the action \"{other}\". The Shortcuts metadata is probably older than the app.")),
            };
            log(format!("INTENT-COMPLETING status {status:?} result \"{result}\" message \"{message}\""));
            // SAFETY: the caller promised `completed` may be called once from any thread.
            unsafe { completed(context.0, status, DiogenesSpikeBytes::of(result.as_bytes()), DiogenesSpikeBytes::of(message.as_bytes())) };
        });
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn diogenes_spike_intents_abi_version() -> u32 {
        1
    }

    // ---------------------------------------------------------------------
    // The app
    // ---------------------------------------------------------------------

    const AD: &str = "DiogenesSpikeIntentsAppDelegate";

    define_class!(
        // SAFETY: NSObject has no subclassing requirements.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "DiogenesSpikeIntentsAppDelegate"]
        #[derive(Debug)]
        struct SpikeIntentsAppDelegate;

        unsafe impl NSObjectProtocol for SpikeIntentsAppDelegate {}

        unsafe impl NSApplicationDelegate for SpikeIntentsAppDelegate {
            #[unsafe(method(applicationDidFinishLaunching:))]
            fn did_finish_launching(&self, _notification: &NSNotification) {
                note_override(AD, "-applicationDidFinishLaunching:", "");
                let mtm = self.mtm();
                let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
                let frame = NSRect::new(NSPoint::new(160.0, 260.0), NSSize::new(520.0, 160.0));
                let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, style, NSBackingStoreType::Buffered, false) };
                unsafe { window.setReleasedWhenClosed(false) };
                window.setTitle(&NSString::from_str("Diogenes Spike S3"));
                let label = NSTextField::wrappingLabelWithString(&NSString::from_str(&format!("Spike S3: App Intents from a Swift static library in a Rust executable.\nShortcuts support in this build: {SHORTCUTS_SUPPORT:?}")), mtm);
                label.setFrame(NSRect::new(NSPoint::new(20.0, 20.0), NSSize::new(480.0, 120.0)));
                if let Some(content) = window.contentView() {
                    content.addSubview(&label);
                }
                window.makeKeyAndOrderFront(None);
                // The window is owned by nothing else in this spike.
                std::mem::forget(window);
            }
        }
    );

    impl SpikeIntentsAppDelegate {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(());
            unsafe { msg_send![super(this), init] }
        }
    }

    pub fn main() {
        let mtm = MainThreadMarker::new().expect("main() runs on the main thread");
        log(format!("s3-intents starting: pid {} args {:?}", std::process::id(), std::env::args().collect::<Vec<_>>()));
        match SHORTCUTS_SUPPORT {
            ShortcutsSupport::Built => log("Shortcuts support: Built (the Swift App Intents library is linked into this executable)"),
            ShortcutsSupport::NotBuilt { reason } => log(format!("Shortcuts support: NOT BUILT. {reason}. Shortcuts will list no actions for this app.")),
        }

        let app = NSApplication::sharedApplication(mtm);
        let delegate = SpikeIntentsAppDelegate::new(mtm);
        app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));
        spike_support::install_main_pump(mtm, move |command| match command {
            "quit" => NSApplication::sharedApplication(mtm).terminate(None),
            other => log(format!("unknown command \"{other}\"")),
        });
        app.run();
    }
}
