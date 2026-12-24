//! UI Automation as a client: a text dump of the tree under a window, and
//! finding and invoking elements by `AutomationId`.
//!
//! The walk is bounded on purpose. A virtual list-view with a million rows has
//! a million UIA children; asking for all of them is how a test hangs.

use std::fmt::Write as _;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern, IUIAutomationTreeWalker, UIA_DockPatternId, UIA_ExpandCollapsePatternId,
    UIA_GridItemPatternId, UIA_GridPatternId, UIA_InvokePatternId, UIA_LegacyIAccessiblePatternId, UIA_MultipleViewPatternId, UIA_PATTERN_ID,
    UIA_RangeValuePatternId, UIA_ScrollItemPatternId, UIA_ScrollPatternId, UIA_SelectionItemPatternId, UIA_SelectionPatternId, UIA_TableItemPatternId,
    UIA_TablePatternId, UIA_TextPatternId, UIA_TogglePatternId, UIA_TransformPatternId, UIA_ValuePatternId, UIA_VirtualizedItemPatternId, UIA_WindowPatternId,
};

const PATTERNS: &[(UIA_PATTERN_ID, &str)] = &[
    (UIA_InvokePatternId, "Invoke"),
    (UIA_SelectionPatternId, "Selection"),
    (UIA_SelectionItemPatternId, "SelectionItem"),
    (UIA_GridPatternId, "Grid"),
    (UIA_GridItemPatternId, "GridItem"),
    (UIA_TablePatternId, "Table"),
    (UIA_TableItemPatternId, "TableItem"),
    (UIA_ScrollPatternId, "Scroll"),
    (UIA_ScrollItemPatternId, "ScrollItem"),
    (UIA_MultipleViewPatternId, "MultipleView"),
    (UIA_VirtualizedItemPatternId, "VirtualizedItem"),
    (UIA_ValuePatternId, "Value"),
    (UIA_RangeValuePatternId, "RangeValue"),
    (UIA_TextPatternId, "Text"),
    (UIA_TogglePatternId, "Toggle"),
    (UIA_ExpandCollapsePatternId, "ExpandCollapse"),
    (UIA_TransformPatternId, "Transform"),
    (UIA_WindowPatternId, "Window"),
    (UIA_DockPatternId, "Dock"),
    (UIA_LegacyIAccessiblePatternId, "LegacyIAccessible"),
];

#[derive(Debug, Clone, Copy)]
pub struct WalkLimits {
    pub max_depth: usize,
    /// Children visited per element; further siblings are counted as "not visited".
    pub max_children: usize,
}

impl Default for WalkLimits {
    fn default() -> Self {
        Self { max_depth: 14, max_children: 12 }
    }
}

pub struct Uia {
    automation: IUIAutomation,
    /// `None` where the platform has no tree walker (Wine 11's UIA): dumps then hold only the root.
    walker: Option<IUIAutomationTreeWalker>,
}

impl std::fmt::Debug for Uia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Uia").finish_non_exhaustive()
    }
}

impl Uia {
    pub fn new() -> Result<Self, String> {
        // The client must not be on the UI thread of the app it inspects; the
        // driver is a separate process, and uses the MTA as UIA clients should.
        _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let automation: IUIAutomation =
            unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) }.map_err(|error| format!("CoCreateInstance(CUIAutomation8): {error}"))?;
        let walker = unsafe { automation.ControlViewWalker() };
        if let Err(error) = &walker {
            eprintln!("uia: no ControlViewWalker ({error}); tree dumps will hold only their root element");
        }
        Ok(Self { automation, walker: walker.ok() })
    }

    pub fn element_from_window(&self, hwnd: HWND) -> Result<IUIAutomationElement, String> {
        unsafe { self.automation.ElementFromHandle(hwnd) }.map_err(|error| format!("ElementFromHandle({hwnd:?}): {error}"))
    }

    pub fn focused(&self) -> Option<IUIAutomationElement> {
        unsafe { self.automation.GetFocusedElement() }.ok()
    }

    fn children(&self, element: &IUIAutomationElement, limit: usize) -> (Vec<IUIAutomationElement>, bool) {
        let mut children = Vec::new();
        let Some(walker) = &self.walker else {
            return (children, false);
        };
        let mut next = unsafe { walker.GetFirstChildElement(element) }.ok();
        while let Some(child) = next {
            if children.len() == limit {
                return (children, true);
            }
            next = unsafe { walker.GetNextSiblingElement(&child) }.ok();
            children.push(child);
        }
        (children, false)
    }

    /// The control-view tree under `root`, one element per line, indented.
    pub fn dump(&self, root: &IUIAutomationElement, limits: WalkLimits) -> String {
        let mut out = String::new();
        self.dump_into(root, 0, limits, &mut out);
        out
    }

    fn dump_into(&self, element: &IUIAutomationElement, depth: usize, limits: WalkLimits, out: &mut String) {
        _ = writeln!(out, "{:indent$}{}", "", describe(element), indent = depth * 2);
        if depth >= limits.max_depth {
            return;
        }
        let (children, truncated) = self.children(element, limits.max_children);
        for child in &children {
            self.dump_into(child, depth + 1, limits, out);
        }
        if truncated {
            _ = writeln!(out, "{:indent$}... more siblings not visited (limit {})", "", limits.max_children, indent = (depth + 1) * 2);
        }
    }

    /// Depth-first search for an element by `AutomationId`, under the same limits as `dump`.
    pub fn find_by_automation_id(&self, root: &IUIAutomationElement, id: &str, limits: WalkLimits) -> Option<IUIAutomationElement> {
        self.find(root, 0, limits, &|element| string(unsafe { element.CurrentAutomationId() }) == id)
    }

    pub fn find_by_name(&self, root: &IUIAutomationElement, name: &str, limits: WalkLimits) -> Option<IUIAutomationElement> {
        self.find(root, 0, limits, &|element| string(unsafe { element.CurrentName() }) == name)
    }

    fn find(&self, element: &IUIAutomationElement, depth: usize, limits: WalkLimits, matches: &dyn Fn(&IUIAutomationElement) -> bool) -> Option<IUIAutomationElement> {
        if matches(element) {
            return Some(element.clone());
        }
        if depth >= limits.max_depth {
            return None;
        }
        let (children, _) = self.children(element, limits.max_children);
        children.iter().find_map(|child| self.find(child, depth + 1, limits, matches))
    }
}

fn string(value: windows::core::Result<windows::core::BSTR>) -> String {
    value.map(|text| String::from_utf16_lossy(&text)).unwrap_or_default()
}

/// One line: control type, name, ids, bounds, focus state, patterns.
pub fn describe(element: &IUIAutomationElement) -> String {
    unsafe {
        let mut line = String::new();
        _ = write!(line, "{}", string(element.CurrentLocalizedControlType()));
        _ = write!(line, " (type {})", element.CurrentControlType().map(|id| id.0).unwrap_or(0));
        _ = write!(line, " name={:?}", string(element.CurrentName()));
        let id = string(element.CurrentAutomationId());
        if !id.is_empty() {
            _ = write!(line, " id={id:?}");
        }
        _ = write!(line, " class={:?} fw={:?}", string(element.CurrentClassName()), string(element.CurrentFrameworkId()));
        if let Ok(rect) = element.CurrentBoundingRectangle() {
            _ = write!(line, " rect=[{},{} {}x{}]", rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top);
        }
        if element.CurrentIsKeyboardFocusable().is_ok_and(|value| value.as_bool()) {
            line.push_str(" focusable");
        }
        if element.CurrentHasKeyboardFocus().is_ok_and(|value| value.as_bool()) {
            line.push_str(" FOCUSED");
        }
        let access_key = string(element.CurrentAccessKey());
        if !access_key.is_empty() {
            _ = write!(line, " accesskey={access_key:?}");
        }
        let accelerator = string(element.CurrentAcceleratorKey());
        if !accelerator.is_empty() {
            _ = write!(line, " accelerator={accelerator:?}");
        }
        let patterns: Vec<&str> = PATTERNS.iter().filter(|(id, _)| element.GetCurrentPattern(*id).is_ok()).map(|(_, name)| *name).collect();
        _ = write!(line, " patterns=[{}]", patterns.join(","));
        line
    }
}

/// Centre of the element's bounding rectangle, in screen pixels.
pub fn centre(element: &IUIAutomationElement) -> Option<(i32, i32)> {
    let rect = unsafe { element.CurrentBoundingRectangle() }.ok()?;
    (rect.right > rect.left && rect.bottom > rect.top).then(|| ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2))
}

pub fn invoke(element: &IUIAutomationElement) -> Result<(), String> {
    let pattern: IUIAutomationInvokePattern =
        unsafe { element.GetCurrentPatternAs(UIA_InvokePatternId) }.map_err(|error| format!("the element has no Invoke pattern: {error}"))?;
    unsafe { pattern.Invoke() }.map_err(|error| format!("Invoke failed: {error}"))
}
