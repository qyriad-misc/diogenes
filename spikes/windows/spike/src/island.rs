//! One `DesktopWindowXamlSource` parented to a frame: the unit decision 0005
//! calls a `WindowsIsland`.

use windows::Win32::Foundation::HWND;
use windows_core::Interface;

use crate::say;
use crate::winui::{
    ContentSizePolicy, DesktopWindowXamlSource, IClosable, IDesktopChildSiteBridge, IDesktopSiteBridge, IDesktopWindowXamlSource, IFrameworkElement,
    IUIElement, MicaBackdrop, RectInt32, Size, SystemBackdrop, UIElement, WindowId, XamlSourceFocusNavigationReason, XamlSourceFocusNavigationRequest,
};

/// Posted to the island's parent frame when the content has loaded or changed
/// size, so the frame can lay its bands out again. XAML measures nothing
/// before the content is loaded: a band sized from `desired_height` at
/// creation is one pixel tall (run 51762847987).
pub const WM_APP_ISLAND_CONTENT_CHANGED: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 20;

/// What is behind an island's content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandBackdrop {
    /// Nothing of its own: the island is see-through to whatever its parent
    /// painted there (for the frame's Mica band, that is the system backdrop).
    ShowParent,
    /// `DesktopWindowXamlSource.SystemBackdrop = MicaBackdrop`, set after the content.
    OwnMica,
    /// The same, set before the content: null dereference inside
    /// Microsoft.UI.Xaml.dll 2.6.4 (run 51760874159). Kept to reproduce it.
    OwnMicaBeforeContent,
}

pub struct Island {
    pub source: DesktopWindowXamlSource,
    /// The `DesktopChildSiteBridge` child window that carries the content.
    pub bridge_hwnd: HWND,
    content: UIElement,
}

impl std::fmt::Debug for Island {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Island").field("bridge_hwnd", &self.bridge_hwnd).finish_non_exhaustive()
    }
}

impl Island {
    pub fn new(parent: HWND, content: &UIElement, backdrop: IslandBackdrop) -> windows_core::Result<Self> {
        say!("island: creating DesktopWindowXamlSource");
        let source = DesktopWindowXamlSource::new()?;
        let api: &IDesktopWindowXamlSource = &source;
        // A WindowId is the HWND value; Win32Interop.GetWindowIdFromWindow does this cast.
        say!("island: Initialize(WindowId {:#x})", parent.0 as usize);
        api.Initialize(WindowId { value: parent.0 as u64 })?;
        say!("island: initialised");
        let set_mica = || -> windows_core::Result<()> {
            let mica: SystemBackdrop = MicaBackdrop::new()?.cast()?;
            say!("island: setting SystemBackdrop = MicaBackdrop");
            api.SetSystemBackdrop(&mica)
        };
        if backdrop == IslandBackdrop::OwnMicaBeforeContent {
            say!("island: SystemBackdrop before content -> {:?}", set_mica());
        }
        api.SetContent(content)?;
        say!("island: content set");
        if backdrop == IslandBackdrop::OwnMica {
            say!("island: SystemBackdrop after content -> {:?}", set_mica());
        }
        let bridge = api.SiteBridge()?;
        // We place the island ourselves on WM_SIZE; the content fills the bridge.
        bridge.cast::<IDesktopChildSiteBridge>()?.SetResizePolicy(ContentSizePolicy::ResizeContentToParentWindow)?;
        let bridge_hwnd = HWND(bridge.cast::<IDesktopSiteBridge>()?.WindowId()?.value as usize as *mut _);
        say!("island: created; bridge HWND {bridge_hwnd:?} under {parent:?}");
        let parent_value = parent.0 as isize;
        let notify = move || {
            _ = unsafe { windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(HWND(parent_value as *mut _)), WM_APP_ISLAND_CONTENT_CHANGED, Default::default(), Default::default()) };
        };
        let framework = content.cast::<IFrameworkElement>()?;
        std::mem::forget(framework.Loaded(crate::ui_thread::routed(notify))?);
        std::mem::forget(framework.SizeChanged(crate::ui_thread::handler::<windows_core::IInspectable, crate::winui::SizeChangedEventArgs, _>(move |_, _| notify()))?);
        Ok(Self { source, bridge_hwnd, content: content.clone() })
    }

    /// Physical pixels, relative to the parent's client area.
    pub fn move_and_resize(&self, x: i32, y: i32, width: i32, height: i32) {
        let result = (|| -> windows_core::Result<()> {
            let api: &IDesktopWindowXamlSource = &self.source;
            api.SiteBridge()?.cast::<IDesktopSiteBridge>()?.MoveAndResize(RectInt32 { x, y, width, height })
        })();
        if let Err(error) = result {
            say!("island: MoveAndResize({x},{y},{width},{height}) failed: {error:?}");
        }
    }

    /// The height, in physical pixels, the content wants at this width.
    /// XAML measures in effective pixels, so the frame's DPI converts both ways.
    pub fn desired_height(&self, width_px: i32, dpi: u32) -> windows_core::Result<i32> {
        let scale = dpi as f32 / 96.0;
        let element = self.content.cast::<IUIElement>()?;
        element.Measure(Size { width: width_px as f32 / scale, height: f32::INFINITY })?;
        Ok((element.DesiredSize()?.height * scale).ceil() as i32)
    }

    /// Keyboard focus enters the island at its first or last tab stop.
    pub fn navigate_focus(&self, reason: XamlSourceFocusNavigationReason) -> windows_core::Result<bool> {
        let request = XamlSourceFocusNavigationRequest::CreateInstance(reason)?;
        let api: &IDesktopWindowXamlSource = &self.source;
        api.NavigateFocus(&request)?.WasFocusMoved()
    }

    pub fn has_focus(&self) -> bool {
        let api: &IDesktopWindowXamlSource = &self.source;
        api.HasFocus().unwrap_or(false)
    }

    pub fn content(&self) -> &UIElement {
        &self.content
    }

    pub fn actual_height(&self) -> f64 {
        self.content.cast::<IFrameworkElement>().and_then(|element| element.ActualHeight()).unwrap_or(0.0)
    }

    /// Islands are closed before the XAML manager (Microsoft's clean-up order).
    pub fn close(self) {
        let closed = self.source.cast::<IClosable>().and_then(|closable| closable.Close());
        say!("island: DesktopWindowXamlSource.Close -> {closed:?}");
    }
}
