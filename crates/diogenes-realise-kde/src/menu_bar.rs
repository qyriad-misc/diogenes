//! The menu bar, whether it is seen, and the button that stands in for it.

use diogenes_kde_toolkit::{
    KdeActionCollectionMethods, KdeActionMethods, KdeHamburgerMenuMethods, KdeMenuMethods, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods,
    KdeWindowMenuMethods, KdeXmlGuiWindowMethods, new_menu, qt,
};
use diogenes_plan::kde::{KdeHamburgerMenuItem, KdeHamburgerMenuPlan, KdeXmlGuiPlan};

use crate::actions::KdeMenuBarActions;
use crate::wording::report;

// Where the app notes that a window of it has been set up before, beside what KDE
// remembers of the window. KDE's own `MenuBar` entry does not say: it is removed while the
// menu bar is visible (docs/research/kde-idiom-rules.md, "For the realiser").
const NOTES: &str = "First Start";
const MENU_BAR_WAS_SET_UP: &str = "MenuBarWasSetUp";

/// To be called after `setupGUI`, which with `Save` shows a hidden menu bar again.
pub(crate) fn join(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, plan: &'static KdeXmlGuiPlan, actions: KdeMenuBarActions) -> Result<(), KdeQtObjectGone> {
    let menu_bar = window.menu_bar(ui)?;
    if window.note(ui, NOTES, MENU_BAR_WAS_SET_UP)?.is_none() {
        menu_bar.set_visible(ui, plan.menu_bar_initially_visible)?;
        if window.set_note(ui, NOTES, MENU_BAR_WAS_SET_UP, "true")? {
            // At once: a second window made before this one closes reads it.
            window.save_settings(ui)?;
        } else {
            report("the app's settings cannot be written, so it will not know next time that it has run before, and shows its menu bar as if it had not");
        }
    }

    if let Some(show_menu_bar) = &actions.show_menu_bar {
        // It has a check mark and nothing behind it (KDE bug 171080, in Dolphin's code).
        show_menu_bar.set_checked(ui, menu_bar.is_wanted_visible(ui)?)?;
        let (window, menu_bar, itself) = (window.clone(), menu_bar.clone(), show_menu_bar.clone());
        show_menu_bar.on_triggered(ui, move |ui| {
            let switched = itself.is_checked(ui).and_then(|shown| menu_bar.set_visible(ui, shown)).and_then(|()| window.settings_changed(ui));
            // Gone: triggered while the window is being deleted, and nobody sees it.
            let _ = switched;
        })?;
    }

    if let Some(hamburger_menu) = actions.hamburger_menu {
        hamburger_menu.stand_in_for(ui, &menu_bar)?;
        if let Some(show_menu_bar) = &actions.show_menu_bar {
            hamburger_menu.set_show_menu_bar_action(ui, show_menu_bar)?;
        }
        let menu = new_menu(ui, window)?;
        hamburger_menu.set_menu(ui, &menu)?;
        // Each time, as Dolphin does: KXmlGui makes the menus of the menu bar anew when
        // the user has edited a toolbar.
        let window = window.clone();
        hamburger_menu.on_about_to_show_menu(ui, move |ui| {
            let _ = fill(ui, &window, &menu, &plan.hamburger_menu); // Gone: as above.
        })?;
    }
    Ok(())
}

fn fill(ui: KdeUiThread, window: &KdeQtParented<qt::KXmlGuiWindow>, menu: &KdeQtParented<qt::QMenu>, plan: &KdeHamburgerMenuPlan) -> Result<(), KdeQtObjectGone> {
    menu.clear(ui)?;
    let collection = window.action_collection(ui)?;
    for item in &*plan.items {
        match item {
            KdeHamburgerMenuItem::Action(name) => match collection.action(ui, &name.0)? {
                Some(action) => menu.add_action(ui, &action)?,
                None => report(format_args!("the hamburger menu is to have `{}`, and the window has no such action", name.0)),
            },
            KdeHamburgerMenuItem::Separator => menu.add_separator(ui)?,
            KdeHamburgerMenuItem::MenuOfMenuBar(name) => match window.menu_named(ui, name)? {
                Some(of_menu_bar) => menu.add_submenu(ui, &of_menu_bar)?,
                None => report(format_args!("the hamburger menu is to have the menu `{name}`, and the menu bar has none of that name")),
            },
        }
    }
    Ok(())
}
