//! Building XAML trees from code. With minimal-style bindings every instance
//! member lives on the interface that declares it, so these helpers mostly
//! hide `cast` calls; they add no behaviour of their own.

use windows_collections::IVector;
use windows_core::{EventRevoker, IInspectable, Interface};

use crate::ui_thread;
use crate::winui::{
    AppBarButton, AutomationProperties, CommandBar, CommandBarDefaultLabelPosition, DependencyObject, ElementTheme, FocusManager, IAppBarButton, IButtonBase,
    HorizontalAlignment, ICommandBar, ICommandBarElement, IFrameworkElement, IPanel, ITextBlock, IUIElement, IconElement, Symbol, SymbolIcon, TextBlock, UIElement, XamlRoot,
};

/// WinRT event registrations are revoked when their `EventRevoker` drops. The
/// spikes' handlers live as long as the process, so they are leaked on purpose.
pub fn keep(revoker: windows_core::Result<EventRevoker>) -> windows_core::Result<()> {
    std::mem::forget(revoker?);
    Ok(())
}

pub fn set_automation_id(element: &impl Interface, id: &str) -> windows_core::Result<()> {
    AutomationProperties::SetAutomationId(&element.cast::<DependencyObject>()?, id)
}

pub fn automation_id_of(element: &impl Interface) -> String {
    element
        .cast::<DependencyObject>()
        .and_then(|object| AutomationProperties::GetAutomationId(&object))
                .unwrap_or_default()
}

/// A command-bar button whose UI Automation id is `id` (decision 0005 D5.2:
/// the id is the action's wire id).
pub fn app_bar_button(label: &str, symbol: Symbol, id: &str, access_key: Option<&str>, on_click: impl Fn() + 'static) -> windows_core::Result<AppBarButton> {
    let button = AppBarButton::new()?;
    let api = button.cast::<IAppBarButton>()?;
    api.SetLabel(label)?;
    crate::say!("xaml: AppBarButton {id}: created and labelled");
    api.SetIcon(&SymbolIcon::CreateInstanceWithSymbol(symbol)?.cast::<IconElement>()?)?;
    crate::say!("xaml: AppBarButton {id}: icon set");
    set_automation_id(&button, id)?;
    crate::say!("xaml: AppBarButton {id}: automation id set");
    if let Some(key) = access_key {
        button.cast::<IUIElement>()?.SetAccessKey(key)?;
    }
    keep(button.cast::<IButtonBase>()?.Click(ui_thread::routed(on_click)))?;
    crate::say!("xaml: AppBarButton {id}: Click handler attached");
    Ok(button)
}

pub fn command_bar(buttons: &[AppBarButton]) -> windows_core::Result<CommandBar> {
    let bar = CommandBar::new()?;
    let api = bar.cast::<ICommandBar>()?;
    api.SetDefaultLabelPosition(CommandBarDefaultLabelPosition::Right)?;
    // A CommandBar puts its primary commands at the right edge unless told
    // otherwise; Explorer's and Photos' start at the left.
    bar.cast::<IFrameworkElement>()?.SetHorizontalAlignment(HorizontalAlignment::Left)?;
    let primary = api.PrimaryCommands()?;
    for button in buttons {
        primary.Append(&button.cast::<ICommandBarElement>()?)?;
    }
    set_automation_id(&bar, "commands")?;
    Ok(bar)
}

pub fn text_block(text: &str) -> windows_core::Result<TextBlock> {
    let block = TextBlock::new()?;
    block.cast::<ITextBlock>()?.SetText(text)?;
    Ok(block)
}

pub fn add_child(panel: &impl Interface, child: &impl Interface) -> windows_core::Result<()> {
    let children: IVector<UIElement> = panel.cast::<IPanel>()?.Children()?.cast()?;
    children.Append(&child.cast::<UIElement>()?)
}

/// The automation id (or, failing that, the runtime class name) of the element
/// that has keyboard focus within `root`'s island; empty if none.
pub fn focused_element_name(root: &XamlRoot) -> String {
    let Ok(focused) = FocusManager::GetFocusedElementWithRoot(root) else {
        return String::new();
    };
    describe(&focused)
}

pub fn describe(object: &IInspectable) -> String {
    let id = automation_id_of(object);
    if !id.is_empty() {
        return id;
    }
    object.GetRuntimeClassName().map(|name| name.to_string_lossy()).unwrap_or_else(|_| "?".to_owned())
}

pub fn theme_name(element: &impl Interface) -> &'static str {
    match element.cast::<IFrameworkElement>().and_then(|element| element.ActualTheme()) {
        Ok(ElementTheme::Dark) => "Dark",
        Ok(ElementTheme::Light) => "Light",
        Ok(_) => "Default",
        Err(_) => "?",
    }
}
