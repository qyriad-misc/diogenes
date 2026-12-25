//! Starting WinUI on a thread whose message loop is ours (decision 0005 D2).
//!
//! The order is the one Microsoft's maintained islands sample uses
//! (WindowsAppSDK-Samples, `Samples/Islands/cs-winforms-unpackaged`, commit
//! a2ad205a): dispatcher queue, then an `Application` subclass that supplies
//! XAML metadata, then `WindowsXamlManager::InitializeForCurrentThread`.
//! `Application::Start` is never called.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW, SetDllDirectoryW};
use windows::Win32::UI::WindowsAndMessaging::MSG;
use windows::core::{BOOL, PCWSTR, s};
use windows_core::{HRESULT, HSTRING, Interface, Ref, implement_decl};

use crate::winui::{
    Application, DispatcherQueueController, IApplication, IApplication2, IApplicationOverrides, IApplicationOverrides_Impl, IClosable,
    IDispatcherQueueController2, IResourceDictionary, IResourceManager, IResourceManagerRequestedEventArgs, ResourceManager, ResourceManagerRequestedEventArgs, IXamlMetadataProvider, IXamlMetadataProvider_Impl, IXamlType, LaunchActivatedEventArgs, ResourceDictionary, TypeName,
    WindowsXamlManager, XamlControlsResources, XamlControlsXamlMetaDataProvider, XmlnsDefinition,
};
use crate::{say, wide};

/// Where the Windows App Runtime files are, relative to the exe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeLayout {
    /// In the exe's own directory. What windows-reactor-setup does.
    BesideExe,
    /// In `winappsdk\` under the exe's directory: the layout drawn in decision
    /// 0005 D8. The manifest then names `winappsdk\X.dll` and the directory is
    /// added to the DLL search path before anything is activated.
    Subdirectory,
}

/// How XAML finds `resources.pri` (its own theme resources live there).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriLookup {
    /// Whatever XAML does by itself: look beside the exe.
    Default,
    /// Answer `Application.ResourceManagerRequested` with a `ResourceManager`
    /// over `<runtime dir>\resources.pri`.
    PointedAtRuntimeDir,
}

/// The steps of D2 that can fail, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsRuntimeStep {
    Locate,
    DispatcherQueue,
    XamlApplication,
    XamlManager,
    PreTranslate,
}

#[derive(Debug, Clone)]
pub struct WindowsRuntimeProblem {
    pub step: WindowsRuntimeStep,
    pub hresult: Option<HRESULT>,
    pub detail: String,
}

impl std::fmt::Display for WindowsRuntimeProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WinUI could not start at step {:?}: {}", self.step, self.detail)?;
        if let Some(hresult) = self.hresult {
            write!(f, " (HRESULT {:#010x})", hresult.0)?;
        }
        Ok(())
    }
}

fn problem(step: WindowsRuntimeStep, error: windows_core::Error) -> WindowsRuntimeProblem {
    WindowsRuntimeProblem { step, hresult: Some(error.code()), detail: error.message() }
}

type ContentPreTranslateMessage = unsafe extern "system" fn(*const MSG) -> BOOL;

/// WinUI, initialised on this thread. Dropping it without `shut_down` leaks on purpose.
pub struct WinuiRuntime {
    controller: DispatcherQueueController,
    application: Application,
    manager: WindowsXamlManager,
    pretranslate: ContentPreTranslateMessage,
    pub runtime_dir: PathBuf,
}

impl std::fmt::Debug for WinuiRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WinuiRuntime").field("runtime_dir", &self.runtime_dir).finish_non_exhaustive()
    }
}

/// Whether `OnLaunched` ran. With no `Application::Start` nobody promises it does.
static ON_LAUNCHED_RAN: AtomicBool = AtomicBool::new(false);

implement_decl! {
    #[compose]
    impl SpikeXamlApp as pub SpikeXamlApp_Impl: [IApplicationOverrides, IXamlMetadataProvider]
}

/// The `Application` subclass every WinUI process needs when no XAML compiler
/// generated one: it answers XAML's type lookups by forwarding to the stock
/// controls' metadata provider.
#[derive(Debug, Default)]
pub struct SpikeXamlApp {
    controls_provider: OnceLock<XamlControlsXamlMetaDataProvider>,
}

impl SpikeXamlApp {
    fn provider(&self) -> windows_core::Result<XamlControlsXamlMetaDataProvider> {
        if let Some(provider) = self.controls_provider.get() {
            return Ok(provider.clone());
        }
        let provider = XamlControlsXamlMetaDataProvider::new()?;
        Ok(self.controls_provider.get_or_init(|| provider).clone())
    }
}

impl IApplicationOverrides_Impl for SpikeXamlApp_Impl {
    fn OnLaunched(&self, _args: Ref<LaunchActivatedEventArgs>) -> windows_core::Result<()> {
        ON_LAUNCHED_RAN.store(true, Ordering::Relaxed);
        say!("runtime: Application.OnLaunched was called");
        Ok(())
    }
}

impl IXamlMetadataProvider_Impl for SpikeXamlApp_Impl {
    fn GetXamlType(&self, r#type: &TypeName) -> windows_core::Result<IXamlType> {
        self.provider()?.cast::<IXamlMetadataProvider>()?.GetXamlType(r#type)
    }

    fn GetXamlTypeByFullName(&self, full_name: &HSTRING) -> windows_core::Result<IXamlType> {
        self.provider()?.cast::<IXamlMetadataProvider>()?.GetXamlTypeByFullName(&full_name.to_string_lossy())
    }

    fn GetXmlnsDefinitions(&self) -> windows_core::Result<windows_core::Array<XmlnsDefinition>> {
        self.provider()?.cast::<IXamlMetadataProvider>()?.GetXmlnsDefinitions()
    }
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_owned)).unwrap_or_default()
}

impl WinuiRuntime {
    /// Steps 3–5 of decision 0005 D2, each timed in the log.
    pub fn start(layout: RuntimeLayout, pri: PriLookup) -> Result<Self, WindowsRuntimeProblem> {
        // Step 3: locate. Nothing from the runtime is a load-time import, so a
        // missing directory is reported here instead of by the loader's dialog.
        let runtime_dir = match layout {
            RuntimeLayout::BesideExe => exe_dir(),
            RuntimeLayout::Subdirectory => exe_dir().join("winappsdk"),
        };
        for required in ["Microsoft.ui.xaml.dll", "Microsoft.WindowsAppRuntime.dll", "Microsoft.UI.Windowing.Core.dll", "resources.pri"] {
            if !runtime_dir.join(required).is_file() {
                return Err(WindowsRuntimeProblem {
                    step: WindowsRuntimeStep::Locate,
                    hresult: None,
                    detail: format!("{required} is not in {}. The Windows App Runtime must be staged there.", runtime_dir.display()),
                });
            }
        }
        if layout == RuntimeLayout::Subdirectory {
            let dir = wide(&runtime_dir.to_string_lossy());
            let result = unsafe { SetDllDirectoryW(PCWSTR(dir.as_ptr())) };
            say!("runtime: SetDllDirectoryW({}) -> {result:?}", runtime_dir.display());
        }
        say!("runtime: located in {}", runtime_dir.display());

        // Step 4.
        let controller = DispatcherQueueController::CreateOnCurrentThread().map_err(|e| problem(WindowsRuntimeStep::DispatcherQueue, e))?;
        say!("runtime: DispatcherQueueController created on this thread");

        let application = Application::compose(SpikeXamlApp::default()).map_err(|e| problem(WindowsRuntimeStep::XamlApplication, e))?;
        say!("runtime: Application subclass composed (no Application::Start)");

        if pri == PriLookup::PointedAtRuntimeDir {
            // XAML asks for its resource manager once, the first time it needs a
            // resource; this event is the documented way to hand it one that
            // reads a .pri from somewhere other than the exe's directory.
            let pri_path = runtime_dir.join("resources.pri").to_string_lossy().into_owned();
            let registered = application.cast::<IApplication2>().and_then(|app| {
                app.ResourceManagerRequested(crate::ui_thread::handler::<windows_core::IInspectable, ResourceManagerRequestedEventArgs, _>(move |_, args| {
                    let result = (|| -> windows_core::Result<()> {
                        let manager = ResourceManager::CreateInstance(&pri_path)?;
                        args.ok()?.cast::<IResourceManagerRequestedEventArgs>()?.SetCustomResourceManager(&manager.cast::<IResourceManager>()?)
                    })();
                    say!("runtime: ResourceManagerRequested; custom manager over {pri_path} -> {result:?}");
                }))
            });
            match registered {
                Ok(revoker) => std::mem::forget(revoker),
                Err(error) => say!("runtime: could not subscribe to ResourceManagerRequested: {error:?}"),
            }
        }

        let manager = WindowsXamlManager::InitializeForCurrentThread().map_err(|e| problem(WindowsRuntimeStep::XamlManager, e))?;
        say!("runtime: WindowsXamlManager initialised; OnLaunched ran so far: {}", ON_LAUNCHED_RAN.load(Ordering::Relaxed));

        // The Fluent control styles. Microsoft's sample merges these in
        // OnLaunched; doing it here does not depend on OnLaunched being called.
        (|| -> windows_core::Result<()> {
            let controls: ResourceDictionary = XamlControlsResources::new()?.cast()?;
            let resources = application.cast::<IApplication>()?.Resources()?;
            resources.cast::<IResourceDictionary>()?.MergedDictionaries()?.Append(&controls)
        })()
        .map_err(|e| problem(WindowsRuntimeStep::XamlApplication, e))?;
        say!("runtime: XamlControlsResources merged into Application.Resources");

        // Step 5. By name: with the manifest's <file> entries active this
        // resolves to the staged copy whichever layout is in use.
        let module: HMODULE = unsafe { LoadLibraryW(windows::core::w!("Microsoft.UI.Windowing.Core.dll")) }.map_err(|e| problem(WindowsRuntimeStep::PreTranslate, e))?;
        let pretranslate = unsafe { GetProcAddress(module, s!("ContentPreTranslateMessage")) }.ok_or_else(|| WindowsRuntimeProblem {
            step: WindowsRuntimeStep::PreTranslate,
            hresult: None,
            detail: "Microsoft.UI.Windowing.Core.dll does not export ContentPreTranslateMessage".to_owned(),
        })?;
        // SAFETY: the documented signature is BOOL ContentPreTranslateMessage(const MSG*).
        let pretranslate: ContentPreTranslateMessage = unsafe { std::mem::transmute(pretranslate) };
        say!("runtime: ContentPreTranslateMessage resolved");

        Ok(Self { controller, application, manager, pretranslate, runtime_dir })
    }

    /// Must see every message before `TranslateMessage`/`DispatchMessageW`
    /// (the islands documentation calls this required). True means consumed.
    pub fn pretranslate(&self, message: &MSG) -> bool {
        unsafe { (self.pretranslate)(message) }.as_bool()
    }

    pub fn application(&self) -> &Application {
        &self.application
    }

    pub fn on_launched_ran() -> bool {
        ON_LAUNCHED_RAN.load(Ordering::Relaxed)
    }

    /// Microsoft's stated order: islands first (the caller's job), then the
    /// XAML manager, then the dispatcher queue.
    pub fn shut_down(self) {
        let closed = self.manager.cast::<IClosable>().and_then(|closable| closable.Close());
        say!("runtime: WindowsXamlManager.Close -> {closed:?}");
        let shut = self.controller.cast::<IDispatcherQueueController2>().and_then(|controller| controller.ShutdownQueue());
        say!("runtime: DispatcherQueueController.ShutdownQueue -> {shut:?}");
        drop(self.application);
    }
}
