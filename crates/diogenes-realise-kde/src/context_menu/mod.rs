//! The menu of a right click in a document's list, and of the Menu key: a `<Menu>` of the `.rc`
//! file that KXmlGui has built (`KdeTreeViewPlan::context_menu`).

use diogenes_kde_toolkit::{KdeHamburgerMenuMethods, KdeMenuMethods, KdeQtObjectGone, KdeScreenPlace, KdeTreeViewMethods, KdeUiThread, KdeWindowMenuMethods};
use diogenes_plan::kde::KdeMenuPlan;
use diogenes_store::DocumentId;

use crate::collection::KdeCollectionAdapter;
use crate::shell::KdeShell;
use crate::window::KdeSceneWindow;
use crate::wording::report;

/// The document may be in another window by the time the menu is asked for, so the window is
/// looked up then.
pub(crate) fn offer_context_menu(ui: KdeUiThread, shell: &KdeShell, list: &KdeCollectionAdapter, document: DocumentId, plan: &'static KdeMenuPlan) -> Result<(), KdeQtObjectGone> {
    let shell = shell.weak();
    list.view().on_menu_asked(ui, move |ui, place| {
        if let Some(window) = shell.upgrade().and_then(|shell| shell.window_of(document)) {
            let _ = window.show_context_menu(ui, plan, place); // Gone: it is closing.
        }
    })
}

impl KdeSceneWindow {
    /// Its actions are the window's own, of which the store has said already whether they can be
    /// used.
    fn show_context_menu(&self, ui: KdeUiThread, plan: &KdeMenuPlan, place: KdeScreenPlace) -> Result<(), KdeQtObjectGone> {
        let Some(menu) = self.widget.menu_named(ui, &plan.name)? else {
            report(format_args!("a list is to have the menu `{}`, and the window has none of that name. Is its `.rc` file installed?", plan.name));
            return Ok(());
        };
        // Once for each menu: KXmlGui makes them anew when the user has edited a toolbar.
        let is_led = self.led_menu.borrow().as_ref().is_some_and(|led| led.is_same_object(&menu));
        if let Some(hamburger_menu) = self.hamburger_menu.as_ref().filter(|_| !is_led) {
            hamburger_menu.lead_menu(ui, &menu)?;
            *self.led_menu.borrow_mut() = Some(menu.clone());
        }
        menu.popup(ui, place)
    }
}
