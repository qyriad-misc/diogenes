//! The menu of what is selected in a list: its `GtkPopoverMenu` (0002 D4; `GnomeColumnViewPlan::context_menu`).

use std::rc::{Rc, Weak};

use diogenes_plan::gnome::{GnomeMenuPlan, GnomePlan};
use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::collection::GnomeCollectionAdapter;
use crate::header::menu_model;
use crate::wording::GnomeWording;

/// Its items are the window's actions, which are what they are for the selection, so the menu knows
/// nothing of entries. Dropped, it is taken from the list, which must be there until then.
#[derive(Debug)]
pub(crate) struct GnomeContextMenu {
    popover: gtk::PopoverMenu,
}

impl GnomeContextMenu {
    /// `around` holds the list, and the menu hangs on it and not on the list's own `GtkScrolledWindow`: the arrow keys in a menu are
    /// passed down from the window to whatever has the keyboard, and a scrolled window passes them to the list alone
    /// (`gtk_scrolled_window_focus`, GTK 4.24.1). They would move about in the list behind the menu.
    pub(crate) fn attach(list: &Rc<GnomeCollectionAdapter>, around: &adw::Bin, plan: &GnomePlan, menu: &GnomeMenuPlan, wording: GnomeWording) -> Self {
        let view = list.column_view();
        let popover = gtk::PopoverMenu::from_model(Some(&menu_model(plan, menu, wording)));
        popover.set_has_arrow(false);
        popover.set_halign(gtk::Align::Start);
        popover.set_position(gtk::PositionType::Bottom);
        popover.set_parent(around);

        // GTK gives the keyboard to what the menu hangs on and not to what had it, so the list takes it back, as Files' does
        // (`nautilus-files-view.c`, 50.5, "Let's force it"). Else no key would do anything after the menu, not even one that opens it again.
        let list_view = view.downgrade();
        popover.connect_closed(move |_| {
            if let Some(view) = list_view.upgrade() {
                view.grab_focus();
            }
        });

        // The secondary button, and whatever else the platform takes for it.
        let click = gtk::GestureClick::builder().button(0).build();
        let (weak, menu) = (Rc::downgrade(list), popover.downgrade());
        click.connect_pressed(move |gesture, _, x, y| {
            let asks_for_menu = gesture.current_event().is_some_and(|event| event.triggers_context_menu());
            if asks_for_menu && open(&weak, &menu, |list| list.row_at(x, y).map(|row| (row, gdk::Rectangle::new(x as i32, y as i32, 1, 1)))) {
                gesture.set_state(gtk::EventSequenceState::Claimed);
            }
        });
        view.add_controller(click);

        let (weak, menu) = (Rc::downgrade(list), popover.downgrade());
        let key = gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("Menu|<Shift>F10"),
            Some(gtk::CallbackAction::new(move |_, _| if open(&weak, &menu, GnomeCollectionAdapter::row_with_focus) { glib::Propagation::Stop } else { glib::Propagation::Proceed })),
        );
        let keys = gtk::ShortcutController::new();
        keys.add_shortcut(key);
        view.add_controller(keys);
        Self { popover }
    }
}

impl Drop for GnomeContextMenu {
    fn drop(&mut self) {
        self.popover.unparent();
    }
}

/// `at` says for which row, and where in the view to put it. Of a row that is not selected that
/// one is meant, and nothing else, as in Files; of one that is, all that are. `false`: there is no row,
/// and nothing that this menu could be about.
fn open(list: &Weak<GnomeCollectionAdapter>, menu: &glib::WeakRef<gtk::PopoverMenu>, at: impl Fn(&GnomeCollectionAdapter) -> Option<(u32, gdk::Rectangle)>) -> bool {
    let (Some(list), Some(menu)) = (list.upgrade(), menu.upgrade()) else { return false };
    let Some((row, place)) = at(&list) else { return false };
    if !list.model().is_selected(row) {
        list.model().select_item(row, true);
    }
    let corner = gtk::graphene::Point::new(place.x() as f32, place.y() as f32);
    let corner = menu.parent().and_then(|around| list.column_view().compute_point(&around, &corner)).unwrap_or(corner);
    menu.set_pointing_to(Some(&gdk::Rectangle::new(corner.x() as i32, corner.y() as i32, place.width(), place.height())));
    menu.popup();
    true
}
